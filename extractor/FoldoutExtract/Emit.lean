import FoldoutExtract.Graph
import FoldoutExtract.Tree

/-! One JSON line per declaration, as described in `docs/format.md`. -/

open Lean Meta PrettyPrinter Delaborator

namespace FoldoutExtract

structure Stats where
  /-- Declarations with a text that the printer could not produce. -/
  raw     : Array Name := #[]
  /-- Declarations with an incomplete text. -/
  cut     : Array Name := #[]
  /-- Declarations with formulas that could not be compared, for `alike`. -/
  unsure  : Array Name := #[]
  /-- Declarations with a text that was not read for `hidden` and `ops`. -/
  unread  : Array Name := #[]
  /-- Definitions printed without their body, because it is too long. -/
  noValue : Array Name := #[]
  /-- Declarations without a tree, with the error. -/
  noTree  : Array (Name × String) := #[]

structure Emitter where
  project : Project
  /-- Environments with scoped notations on. Key: namespace of the declaration, `namesPi`. -/
  spaces  : IO.Ref (Std.HashMap (Name × Bool) Environment)
  stats   : IO.Ref Stats

def Emitter.new (project : Project) : IO Emitter := do
  return { project, spaces := (← IO.mkRef {}), stats := (← IO.mkRef {}) }

def runCore {α} (env : Environment) (ns : Name) (x : CoreM α) : IO α := do
  let ctx : Core.Context := {
    fileName := "<foldout-extract>", fileMap := default, options := printOptions
    currNamespace := ns, openDecls := [], maxRecDepth := 100000, maxHeartbeats := 0 }
  let (a, _) ← x.toIO ctx { env }
  return a

/-- A variable is named `π`. With the notation for `Real.pi` on, it would print as `«π»`. -/
def namesPi (ci : ConstantInfo) : Bool :=
  let inTerm (e : Expr) := (e.find? fun
    | .forallE n .. | .lam n .. => n.eraseMacroScopes == `π
    | _ => false).isSome
  inTerm ci.type || (ci.value?.map inTerm).getD false

/-- Runs `x` as if at the place where the declaration was written. -/
def Emitter.at {α} (e : Emitter) (ci : ConstantInfo) (x : MetaM α) : IO α := do
  let ns := namespaceOf ci.name
  let key := (ns, namesPi ci)
  let env ← match (← e.spaces.get)[key]? with
    | some env => pure env
    | none =>
      let scopes := if key.2 then notationScopes.erase `Real else notationScopes
      let env ← runCore e.project.env .anonymous do
        for s in scopes ++ withParents ns do activateScoped s
        getEnv
      e.spaces.modify (·.insert key env)
      pure env
  -- Private names print bare only inside their own module.
  runCore (env.setMainModule (e.project.moduleOf ci.name)) ns x.run'

def tagOf (n : Name) (ci : ConstantInfo) : MetaM (Option String) := do
  let env ← getEnv
  -- `class inductive` can have several constructors, only one of them visible in the graph.
  if isStructure env n then return some (if isClass env n then "class" else "structure")
  if ← isInstance n then return some "instance"
  if ci matches .defnInfo _ then
    if (← isReducible n) && !(← isProjectionFn n) then return some "abbrev"
  return none

/-- Printed signature, about 90 columns. `none`: the printer failed. -/
def signatureOf (ci : ConstantInfo) : MetaM (Option Out) :=
  tryCatchRuntimeEx
    (some <$> render (.const ci.name (ci.levelParams.map .param)) (delabConstWithSignature false) 90)
    fun _ => return none

/-- Printed body of a definition. The arguments shown before the colon of the signature are not
repeated: same stopping rule as `delabConstWithSignature`. `none`: too long. -/
partial def valueOf (d : DefinitionVal) : MetaM (Option Out) := do
  let value := sourceValue (← getEnv) d
  let rec go (ty : Expr) (seen : NameSet) (xs : Array Expr) : MetaM (Option Out) := do
    match ty with
    | .forallE n t b bi =>
      let shown := (bi.isInstImplicit && n.hasMacroScopes) || b.hasLooseBVar 0 ||
        !(n.hasMacroScopes || seen.contains n)
      if shown then
        return ← withLocalDecl n bi t fun x => go (b.instantiate1 x) (seen.insert n) (xs.push x)
    | _ => pure ()
    let body := value.beta xs
    let out ← withOptions (pp.maxSteps.set · maxValueSteps) <| render body delab 90
    return if out.cut || out.text.length > maxValueChars then none else some out
  go d.type {} #[]

/-- One entry per declaration, whatever the number of its texts concerned. -/
def pushOnce (a : Array Name) (n : Name) : Array Name :=
  if a.back? == some n then a else a.push n

/-- Everything that `aux` declarations do not carry. -/
def Emitter.details (e : Emitter) (v : Vertex) (hash : UInt64) (twin : Option Twin) :
    IO String := do
  let n := v.name
  let note (f : Stats → Stats) : MetaM Unit := e.stats.modify f
  let (texts, tree) ← e.at v.ci do
    let mut s := ""
    let mut pieces : Pieces := {}
    if let some t ← tagOf n v.ci then s := s ++ field "tag" (quote t)
    match ← signatureOf v.ci with
    | some sig =>
      if sig.cut then note fun t => { t with cut := pushOnce t.cut n }
      s := s ++ field "stmt" (quote sig.text)
      pieces := sig.pieces
    | none =>
      note fun t => { t with raw := pushOnce t.raw n }
      s := s ++ field "stmt" (quote s!"{privateToUserName n} : {← rawText v.ci.type}")
    if let .defnInfo d := v.ci then
      unless v.ext do
        match ← tryCatchRuntimeEx (valueOf d) (fun _ => return none) with
        | some out =>
          s := s ++ field "value" (quote out.text)
          pieces := pieces.union out.pieces
        | none => note fun t => { t with noValue := t.noValue.push n }
    if let some doc ← findDocString? (← getEnv) n then
      let doc := doc.trimAscii.toString
      unless doc.isEmpty do s := s ++ field "doc" (quote doc)
    let more := pieces
    let printTree : MetaM String := do
      let (t, st) ← (treeOf v.ci !v.ext).run {}
      if st.raw > 0 then note fun t => { t with raw := pushOnce t.raw n }
      if st.cut then note fun t => { t with cut := pushOnce t.cut n }
      if st.unsure > 0 then note fun t => { t with unsure := t.unsure.push n }
      if st.unread > 0 then note fun t => { t with unread := t.unread.push n }
      return field "tree" (t.json more)
    let tree ← tryCatchRuntimeEx printTree fun ex => do
      let error ← ex.toMessageData.toString
      note fun t => { t with noTree := t.noTree.push (n, error) }
      return ""
    return (s, tree)
  let twin := match twin with | some t => field "twin" (quote t.text) | none => ""
  return texts ++ field "hash" (quote (toHex hash)) ++ twin ++ tree

def Emitter.line (e : Emitter) (v : Vertex) (hash : Option UInt64) (twin : Option Twin) :
    IO String := do
  let n := v.name
  let (line, endLine) ← runCore e.project.env .anonymous do
    match ← findDeclarationRanges? n with
    | some r => return (r.range.pos.line, r.range.endPos.line)
    | none => return (0, 0)
  let mut s := s!"\{\"n\":{quote n.toString},\"m\":{quote (e.project.moduleOf n).toString}"
  s := s ++ field "k" (quote (kindOf v.ci))
  if v.ext then s := s ++ field "ext" "true"
  s := s ++ field "line" (toString line) ++ field "end_line" (toString endLine)
  s := s ++ field "aux" (toString (isAux n))
  unless v.ext do
    s := s ++ field "refs" (strings v.refs)
    unless v.srefs.isEmpty do s := s ++ field "srefs" (strings v.srefs)
  if let some h := hash then s := s ++ (← e.details v h twin)
  return s ++ "}"

end FoldoutExtract
