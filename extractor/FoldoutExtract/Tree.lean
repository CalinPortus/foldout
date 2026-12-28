import FoldoutExtract.Shown

/-! Statement tree: the logical skeleton of a kernel type.

- No definition is unfolded.
- A shape that is not one of the known connectives becomes an atom.
- Every binder gets its final name before anything under it is printed, so the names in the atoms
  are the names of the binders.
- A name is changed only when it would hide a name visible at that point. -/

open Lean Meta

namespace FoldoutExtract

/-- Filter of `∀ᶠ` or `∃ᶠ`. Every text is printed outside the scope of the variable. -/
structure Along where
  /-- See `filterKind`. -/
  kind  : String
  text  : String
  /-- What the reader gets in place of `text`: key of the JSON object, text. -/
  parts : Array (String × String) := #[]
  /-- See `isUnshown`, about the variable of the quantifier. -/
  unshown : Bool := false

mutual
inductive Node where
  | atom (s : String)
  | conn (t : String) (args : Array Node)
  | quant (t : String) (binders : Array Binder) (body : Node)
  | along (t : String) (filter : Along) (binder : Binder) (body : Node)
  deriving Inhabited

/-- - `made`: the source has no name for this binder, `name` was made here. The number is the rank
  of the binder among those.
- `num`: see `numberOf`. -/
inductive Binder where
  | mk (name : Option String) (made : Option Nat) (ty bi cls : String) (num : Option String)
      (p : Option Node)
  deriving Inhabited
end

/-- What follows the binders. One key of the JSON object, or none. -/
inductive Content where
  | empty
  | concl (n : Node)
  | body (n : Node)
  | set (b : Binder) (pred : Node)
  | value (s : String)

/-- Implicit argument that the printed text hides. -/
structure Hidden where
  /-- Constant, as printed. -/
  f : String
  /-- Name of the argument. -/
  n : String
  /-- Its value, printed. -/
  v : String
  deriving BEq

structure Tree where
  binders : Array Binder
  content : Content := .empty
  /-- Result type of a definition, see `numberOf`. -/
  num     : Option String := none
  /-- See `TreeState.alike`. -/
  alike   : Array String := #[]
  /-- See `note`. -/
  hidden  : Array Hidden := #[]
  ops     : Array String := #[]
  /-- Pieces of every text of the tree. -/
  pieces  : Pieces := {}

/-! ### JSON -/

def quote (s : String) : String := Json.renderString s

def field (key value : String) : String := s!",\"{key}\":{value}"

def strings (a : Array String) : String :=
  s!"[{",".intercalate (a.map quote).toList}]"

def numJson (num : Option String) : String :=
  (num.map fun n => field "num" (quote n)).getD ""

mutual
partial def Node.json : Node → String
  | .atom s => s!"\{\"t\":\"atom\",\"s\":{quote s}}"
  | .conn t args => s!"\{\"t\":\"{t}\",\"a\":[{",".intercalate (args.map Node.json).toList}]}"
  | .quant t bs body => s!"\{\"t\":\"{t}\",\"b\":[{bindersJson bs}],\"a\":[{body.json}]}"
  | .along t f b body =>
    let parts := String.join (f.parts.map fun (key, s) => field key (quote s)).toList
    let unshown := if f.unshown then field "unshown" "true" else ""
    s!"\{\"t\":\"{t}\",\"at\":\"{f.kind}\",\"s\":{quote f.text}{parts}{unshown}" ++
      s!",\"b\":[{b.json}],\"a\":[{body.json}]}"

partial def Binder.json : Binder → String
  | .mk name _ ty bi cls num p =>
    let n := match name with | some n => s!"\"n\":{quote n}," | none => ""
    let p := match p with | some p => s!",\"p\":{p.json}" | none => ""
    s!"\{{n}\"ty\":{quote ty},\"bi\":\"{bi}\",\"cls\":\"{cls}\"{numJson num}{p}}"

partial def bindersJson (bs : Array Binder) : String :=
  ",".intercalate (bs.map Binder.json).toList
end

def Content.json : Content → String
  | .empty => ""
  | .concl n => s!",\"concl\":{n.json}"
  | .body n => s!",\"body\":{n.json}"
  | .set b n => s!",\"set\":\{\"b\":{b.json},\"a\":{n.json}}"
  | .value s => s!",\"value\":{quote s}"

/-- The text `s` shows the constant of the entry. -/
def Hidden.isIn (h : Hidden) (s : String) : Bool :=
  s.contains ((h.f.splitOn ".").getLastD h.f)

def signsJson (signs : Array (String × Option Name)) : String :=
  let entry := fun (s, c?) => s!"{quote s}:{(c?.map fun c => quote (Name.toString c)).getD "null"}"
  if signs.isEmpty then "" else field "signs" s!"\{{",".intercalate (signs.map entry).toList}}"

def Hidden.json (h : Hidden) : String :=
  s!"\{\"f\":{quote h.f},\"n\":{quote h.n},\"v\":{quote h.v}}"

/-- `more`: pieces of the other texts of the declaration. -/
def Tree.json (t : Tree) (more : Pieces := {}) : String :=
  let list (key : String) (a : Array String) :=
    if a.isEmpty then "" else field key s!"[{",".intercalate a.toList}]"
  s!"\{\"binders\":[{bindersJson t.binders}]{t.content.json}{numJson t.num}" ++
    list "alike" (t.alike.map quote) ++ list "hidden" (t.hidden.map Hidden.json) ++
    list "ops" (t.ops.map quote) ++ signsJson (signsOf (t.pieces.union more)) ++ "}"

/-! ### Names -/

/-- No name in the source, or a name the source cannot refer to. -/
def isMadeUp (n : Name) : Bool :=
  n.isAnonymous || n.hasMacroScopes || n.toString.contains '✝'

/-- Printable stem of a binder name. -/
def stem (n : Name) : String :=
  let last := match n.eraseMacroScopes with
    | .str _ s => s
    | _ => ""
  let s := (last.takeWhile (· != '✝')).toString
  if s.isEmpty || s == "_" then "x" else s

/-- Names written by the author anywhere in `e`. -/
partial def writtenNames (e : Expr) : MetaM NameSet := do
  let ref ← IO.mkRef ({} : NameSet)
  let add (n : Name) : MetaM Unit := unless isMadeUp n do ref.modify (·.insert n)
  e.forEach fun
    | .forallE n .. | .lam n .. | .letE n .. => add n
    | _ => pure ()
  ref.get

/-- Formula, type or filter that the tree holds, with the variables visible there. -/
structure Shown where
  text : String
  term : Expr
  lctx : LocalContext

structure TreeState where
  /-- Binders without a name in the source, so far. -/
  made : Nat := 0
  /-- Ranks of those that stay without a name. -/
  bare : Std.HashSet Nat := {}
  /-- Texts that the printer could not produce. -/
  raw : Nat := 0
  cut : Bool := false
  /-- Atoms so far, by text, with the variables visible there. -/
  atoms : Std.HashMap String (Array (Expr × LocalContext)) := {}
  /-- Every printed text so far. -/
  shown : Array Shown := #[]
  /-- Texts that stand for different terms, in order of appearance. The printer hides what tells them
  apart: implicit arguments, instances, types of coercions. -/
  alike : Array String := #[]
  /-- Comparisons that failed, most often because they are too long. -/
  unsure : Nat := 0
  /-- See `note`. In order of appearance, each entry once. -/
  hidden : Array Hidden := #[]
  ops : Array String := #[]
  /-- Terms that `note` could not read. -/
  unread : Nat := 0
  /-- Pieces of every text so far. -/
  pieces : Pieces := {}

abbrev TreeM := StateRefT TreeState MetaM

/-- Name of a binder at the current point. The local context holds the names visible there.
- A name from the source: the choice of the printer with `treeOptions`, `x` then `x_1`, `x_2`…
- A made-up name also avoids `inside`, the names written in its scope: they stay as they are. -/
partial def pickName (n : Name) (inside : NameSet) : MetaM Name := do
  let lctx ← getLCtx
  let base := Name.mkSimple (stem n)
  if !isMadeUp n then return lctx.getUnusedName base
  let free (c : Name) := !lctx.usesUserName c && !inside.contains c
  let rec go (i : Nat) : Name :=
    let c := base.appendIndexAfter i
    if free c then c else go (i + 1)
  return if free base then base else go 1

/-- Made-up binder names of `e` step aside for the names written in their scope, as in `pickName`.
The printer does not show all of these binders: `ι → (a : α) → β a`, `{(x, y) | p x y}`. The written
name must not change because of a binder that the reader cannot see. -/
def yieldNames (e : Expr) : MetaM Expr := do
  let written ← writtenNames e
  let clash (n : Name) (names : NameSet) := isMadeUp n && names.contains (.mkSimple (stem n))
  let candidate := e.find? fun
    | .forallE n .. | .lam n .. | .letE n .. => clash n written
    | _ => false
  if candidate.isNone then return e
  let rename (n : Name) (b : Expr) : MetaM Name := do
    unless isMadeUp n do return n
    let inside ← writtenNames b
    if clash n inside then mkFreshUserName (← pickName n inside) else return n
  Core.transform e (pre := fun
    | .forallE n d b bi => return .continue (some (.forallE (← rename n b) d b bi))
    | .lam n d b bi => return .continue (some (.lam (← rename n b) d b bi))
    | .letE n t v b nondep => return .continue (some (.letE (← rename n b) t v b nondep))
    | _ => return .continue)

/-- `ℕ`, `ℕ → ℕ`: no other type. -/
def onlyNat (ty : Expr) : Bool :=
  (ty.find? fun t => t.isSort || t.isFVar || t.isConst && !t.isConstOf ``Nat).isNone

/-- Type of the numeral `e`. -/
def numeralType? (e : Expr) : Option Expr :=
  if e.isAppOfArity ``OfNat.ofNat 3 then some (plain e.appFn!.appFn!.appArg!) else none

/-- Numerals to print with their type. -/
inductive Typed where
  | none | notNat | all

/-- A numeral prints without its type, and a reader takes it for a natural number. The type is needed
when `e` has a numeral of another type, and what is printed around it does not help:
- no variable and no named value: `IsUnit 1` in a monoid `M`, `1 ≤ 2` in `ℝ≥0∞`. The numerals of `ℕ`
  need it too: `↑(1 : ℕ) = (1 : R)`;
- or only natural numbers, and no function whose type names the type of the numeral:
  `0 < (1 / 2) ^ n` in `ℚ`, not `0 < f n` when `f : ℕ → ℚ`.
`shown`: a type that the reader sees next to the text. It settles the numerals that it names. -/
def typedNumerals (e : Expr) (shown : Option Expr := none) : MetaM Typed := do
  let found ← IO.mkRef #[]
  e.forEach fun t => do
    if let some ty := numeralType? t then
      unless ty.isConstOf ``Nat do found.modify (·.push ty)
  let names (ty numeral : Expr) := (ty.find? (· == numeral)).isSome
  let numerals := (← found.get).filter fun n => !shown.any (names · n)
  if numerals.isEmpty then return .none
  -- Bound variables print with their type.
  let binder (t : Expr) : Bool := match t with
    | .lam _ d .. | .forallE _ d .. | .letE _ d .. => !onlyNat d
    | _ => false
  if (e.find? binder).isSome then return .none
  -- Neither a type, nor a proof, nor an instance: the printer hides the last two.
  let isData (ty : Expr) : MetaM Bool := do
    return !ty.isSort && !(← isProp ty) && (← isClass? ty).isNone
  let mut naturals := false
  let mut functions := #[]
  for x in (collectFVars {} e).fvarIds do
    let ty ← x.getType
    if ← isData ty then
      unless onlyNat ty do return .none
      naturals := true
  for c in e.getUsedConstants do
    let ty := (← getConstInfo c).type
    if ← isData ty then
      if ty.isForall then functions := functions.push ty
      else if onlyNat ty then naturals := true
      else return .none
  if !naturals then return .all
  return if numerals.all fun n => functions.any (names · n) then .none else .notNat

/-- Natural numbers as raw literals: `pp.numericTypes` leaves those without a type. -/
def rawNaturals (e : Expr) : Expr :=
  e.replace fun t => do
    guard ((← numeralType? t).isConstOf ``Nat && t.appFn!.appArg!.isRawNatLit)
    return t.appFn!.appArg!

/-- By default the printer reuses the name of a visible variable when the text under the binder does
not need that variable: `∃ n, p n` where another `n` is declared. -/
def treeOptions (o : Options) : Options :=
  pp.safeShadowing.set o false

/-- `e` on one line. `shown`: see `typedNumerals`. `full`: see `renderLine`. -/
def treeLine (e : Expr) (shown : Option Expr := none) (full : Bool := false) : MetaM Out := do
  let e ← yieldNames e
  let types (o : Options) := pp.natLit.set (pp.numericTypes.set o true) false
  match ← typedNumerals e shown with
  | .none => withOptions treeOptions (renderLine e full)
  | .notNat => withOptions (types ∘ treeOptions) (renderLine (rawNaturals e) full)
  | .all => withOptions (types ∘ treeOptions) (renderLine e full)

/-- One line of printed Lean, in the current local context. `shown`, `full`: see `treeLine`. -/
def text (e : Expr) (shown : Option Expr := none) (full : Bool := false) : TreeM String := do
  let print : TreeM String := do
    let out ← treeLine e shown full
    modify fun s => { s with cut := s.cut || out.cut, pieces := s.pieces.union out.pieces }
    return out.text
  -- `try` lets the errors about recursion depth through.
  tryCatchRuntimeEx print fun _ => do
    modify fun s => { s with raw := s.raw + 1 }
    return oneLine (← rawText e)

/-! ### Nodes -/

def isPropSort (e : Expr) : Bool :=
  match e.consumeMData with
  | .sort l => l.isEquiv .zero
  | _ => false

def binderKind : BinderInfo → String
  | .default => "explicit" | .implicit => "implicit"
  | .strictImplicit => "strict" | .instImplicit => "inst"

/-- `x ∉ s` is `¬ (x ∈ s)` in the kernel and stays one atom. -/
def isMem (e : Expr) : Bool :=
  e.consumeMData.isAppOfArity ``Membership.mem 5

/-- Operands of nested `c`, left and right. `And` and `Or` are associative. -/
partial def flatten (c : Name) (e : Expr) : Array Expr :=
  let e := e.consumeMData
  if e.isAppOfArity c 2 then flatten c e.appFn!.appArg! ++ flatten c e.appArg! else #[e]

/-- In the local context, a binder that has no name in the tree. -/
def unnamed : Name := `_unnamed

/-- Name to give to a binder, `none` when nothing refers to it and the source has no name. -/
structure NameChoice where
  name : Option Name
  made : Option Nat

/-- `inside`: names written in the scope of the binder. `used`: something refers to it. -/
def chooseName (n : Name) (inside : NameSet) (used : Bool) : TreeM NameChoice := do
  unless isMadeUp n do return { name := some (← pickName n inside), made := none }
  let i ← modifyGet fun s => (s.made, { s with made := s.made + 1 })
  if !used || (← get).bare.contains i then return { name := none, made := some i }
  return { name := some (← pickName n inside), made := some i }

/-- Binder inside a statement. -/
def chooseInner (n : Name) (body : Expr) : TreeM NameChoice := do
  chooseName n (← writtenNames body) (body.hasLooseBVar 0)

/-- Name, type and body of the predicate `p` on `dom`. A `p` that is not a `fun` gets a variable
without a name: `Exists p` is `∃ x, p x`. -/
def openPredicate (dom p : Expr) : Name × Expr × Expr :=
  match p.consumeMData with
  | .lam n d b _ => (n, d, b)
  | p => (.anonymous, dom, .app (p.liftLooseBVars 0 1) (.bvar 0))

/-- Element type and predicate of a set that Lean prints as `{x : T | p x}`. `setOf` is the name
before Mathlib of July 2026. -/
def setBuilder? (e : Expr) : Option (Expr × Expr) :=
  let e := e.consumeMData
  if e.isAppOfArity `Set.ofPred 2 || e.isAppOfArity `setOf 2 then
    some (e.appFn!.appArg!, e.appArg!)
  else none

/-- `e` without metadata, at any depth. -/
partial def noMData (e : Expr) : Expr :=
  e.replace fun
    | .mdata _ e => some (noMData e)
    | _ => none

/-- `T₁ × (T₂ × (… × Tₙ))` as `n` types, `n ≥ 1`. -/
def components? (ty : Expr) : Nat → Option (List Expr)
  | 0 => none
  | 1 => some [ty]
  | n + 1 => do
    guard (ty.isAppOfArity ``Prod 2)
    return ty.appFn!.appArg! :: (← components? ty.appArg! n)

/-- `ty`: type of the tuple, see `components?`. -/
def tuple (ty : Expr) : List Expr → Expr
  | [] => ty
  | [x] => x
  | x :: xs =>
    let (a, b) := (ty.appFn!.appArg!, ty.appArg!)
    mkApp4 (.const ``Prod.mk ty.getAppFn.constLevels!) a b x (tuple b xs)

/-- Opens `fun | (a, b, …) => q`, a predicate on `dom`, as `fun a b … => q`.
- `none`: `p` is not a `match` on its variable.
- `some none`: it is, and not of this shape. A pattern inside another, several cases, the whole tuple
  still used in `q`. -/
def openTuple? (dom p : Expr) : MetaM (Option (Option Expr)) := do
  let .lam n d b bi := p.consumeMData | return none
  withLocalDecl n bi d fun x => do
    let b := (b.instantiate1 x).consumeMData
    let some m ← matchMatcherApp? b | return none
    unless m.discrs.contains x do return none
    let (#[_], #[alt], #[size], #[]) := (m.discrs, m.alts, m.altNumParams, m.remaining)
      | return some none
    let dom := noMData dom
    let some types := components? dom size | return some none
    if size < 2 || alt.containsFVar x.fvarId! then return some none
    let same ← lambdaBoundedTelescope alt size fun xs q => do
      if xs.size != size then return false
      if (← xs.mapM fun x => noMData <$> x.fvarId!.getType).toList != types then return false
      isDefEq (b.replaceFVar x (tuple dom xs.toList)) q
    return some (if same then some alt else none)

/-! ### Formulas that look alike -/

/-- `name` occurs in `s` as an identifier or as the head of `name.field`. The dots of an interval and the
`!` of a negation come before a name, the dot of `h.name` and the `!` of `get!` belong to another. -/
def mentions (s name : String) : Bool :=
  let parts := s.splitOn name
  let rec go : List String → Bool
    | a :: b :: rest =>
      let before := match a.toList.reverse with
        | '.' :: '.' :: _ => true
        | '!' :: c :: _ => !isIdRest c
        | c :: _ => !(isIdRest c || c == '.')
        | [] => true
      let after := match b.toList.head? with
        | some c => !isIdRest c
        | none => true
      (before && after) || go (b :: rest)
    | _ => false
  go parts

/-- Heartbeats for one comparison, in thousands. -/
def maxCompare : Nat := 20000

/-- Atoms kept for one text. -/
def maxAtoms : Nat := 16

/-- Runs `x` within the limits of one comparison, `onError` when it goes beyond or fails. -/
def limited {α} (x onError : TreeM α) : TreeM α := do
  let limits (c : Core.Context) :=
    { c with maxHeartbeats := maxCompare * 1000, maxRecDepth := 5000 }
  tryCatchRuntimeEx (withCurrHeartbeats <| withTheReader Core.Context limits x) fun _ => onError

/-- Equal by unfolding instances and reducible definitions. `false` when the comparison fails: the
reader is told what a term is only when it is certain. -/
def surelySame (a b : Expr) : TreeM Bool :=
  limited (withNewMCtxDepth <| withReducibleAndInstances <| isDefEq a b) (return false)

/-- Same relation. `true` when the comparison is too long: a difference is reported only when it is
certain. -/
def sameTerm (a b : Expr) : TreeM Bool := do
  if a == b then return true
  limited (withReducibleAndInstances <| isDefEq a b) do
    modify fun s => { s with unsure := s.unsure + 1 }
    return true

/-- Is `e`, written where `old` was visible, the same term as `e'`, written here with the same text
`s`? For the variables of `e` that are bound in another place:
- one that `s` shows is the variable of the same name and type here: `(∀ n, P n) → ∃ n, P n`. When
  there is none, the binders show the difference and the answer is `none`;
- one that `s` hides can be any variable bound here. -/
def sameHere (s : String) (old : LocalContext) (e e' : Expr) : TreeM (Option Bool) := do
  let here ← getLCtx
  let mut used := (collectFVars {} e).fvarSet
  for d in old.foldr (fun d ds => ds.push d) (#[] : Array LocalDecl) do
    if used.contains d.fvarId then used := (collectFVars {} d.type).fvarIds.foldl (·.insert ·) used
  let mut (xs, ys, hidden) := (#[], #[], #[])
  let boundHere (hidden : Array Expr) : TreeM Bool := hidden.allM fun m => do
    let v ← instantiateMVars m
    return v.isMVar || (v.isFVar && !old.contains v.fvarId!) || (← isProof v)
  for d in old do
    if here.contains d.fvarId || !used.contains d.fvarId then continue
    let ty := d.type.replaceFVars xs ys
    xs := xs.push d.toExpr
    if let some d' := here.findFromUserName? d.userName then
      if d.userName != unnamed && !old.contains d'.fvarId then
        if (← sameTerm ty d'.type) && (← boundHere hidden) then
          ys := ys.push d'.toExpr
          continue
    if mentions s d.userName.toString then return none
    let m ← mkFreshExprMVar ty
    ys := ys.push m
    hidden := hidden.push m
  return some ((← sameTerm (e.replaceFVars xs ys) e') && (← boundHere hidden))

def reportAlike (s : String) : TreeM Unit :=
  modify fun st => if st.alike.contains s then st else { st with alike := st.alike.push s }

/-- `s`: text of the atom `e`. `entry`: what to report. -/
def compareAtoms (s : String) (e : Expr) (entry : String := s) : TreeM Unit := do
  let known := (← get).atoms.getD s #[]
  for (e', old) in known do
    if let some same ← sameHere s old e' e then
      unless same do reportAlike entry
      return
  if known.size < maxAtoms then
    let here ← getLCtx
    modify fun st => { st with atoms := st.atoms.insert s (known.push (e, here)) }

/-- Sides of a relation: the explicit arguments, when there are two. -/
def sides? (e : Expr) : MetaM (Option (Expr × Expr)) := do
  let f := e.getAppFn
  unless f.isConst || f.isFVar do return none
  let args := e.getAppArgs
  let info ← getFunInfoNArgs f args.size
  match (args.zip info.paramInfo).filter (·.2.isExplicit) with
  | #[(a, _), (b, _)] => return some (a, b)
  | _ => return none

/-- `s`: text of the atom `e`. -/
def compareSides (s : String) (e : Expr) : TreeM Unit := do
  let some (a, b) ← sides? e | return
  if a == b then return
  -- Every proof is printed as `⋯`.
  if ← isProof a then return
  let side ← text a
  if (s.splitOn side).length > 2 && side == (← text b) then
    unless ← sameTerm a b do reportAlike side

/-- An error in a comparison must not cost the tree. -/
def orUnsure (compare : TreeM Unit) : TreeM Unit :=
  tryCatchRuntimeEx compare fun _ => modify fun st => { st with unsure := st.unsure + 1 }

/-- Both comparisons. -/
def checkAlike (s : String) (e : Expr) : TreeM Unit :=
  orUnsure do compareSides s e; compareAtoms s e

/-- `s`: text of the filter `f`. `ty`: text of the type of its elements, which the binder shows:
`atTop` on `ℕ` and `atTop` on `ℝ` do not look alike. -/
def checkFilter (s ty : String) (f : Expr) : TreeM Unit :=
  orUnsure <| compareAtoms s!"{s} : {ty}" f (entry := s)

/-! ### Filters

The words for a number suppose the usual order and the usual distance. The printer shows neither. An
instance found by Lean would not do as a model: the proof can declare one. -/

/-- Standard order of the number types that have no largest element. -/
def standardOrders : List (String × Name) := [
  ("nat", ``instLENat), ("int", ``Int.instLEInt), ("rat", ``Rat.instLE), ("real", `Real.instLE)]

/-- `order`: a `Preorder` on the number type `ty`, called `num`. -/
def isUsualOrder (num : String) (ty order : Expr) : TreeM Bool := do
  let some std := standardOrders.lookup num | return false
  surelySame (mkApp2 (.const `Preorder.toLE [.zero]) ty order) (.const std [])

/-- Standard topology of the number types. -/
def standardTopologies : List (String × Expr) :=
  let metric (ty : Name) (distance : Expr) :=
    let ty := .const ty []
    mkApp2 (.const `UniformSpace.toTopologicalSpace [.zero]) ty <|
      mkApp2 (.const `PseudoMetricSpace.toUniformSpace [.zero]) ty <|
      mkApp2 (.const `MetricSpace.toPseudoMetricSpace [.zero]) ty distance
  [("nat", .const `instTopologicalSpaceNat []), ("int", .const `instTopologicalSpaceInt []),
    ("rat", metric ``Rat (.const `Rat.instMetricSpace [])),
    ("real", metric `Real (.const `Real.metricSpace [])),
    ("complex", metric `Complex <| mkApp2 (.const `NormedField.toMetricSpace [.zero])
      (.const `Complex []) (.const `Complex.instNormedField []))]

/-- `topology`: a `TopologicalSpace` on the number type called `num`. -/
def isUsualTopology (num : String) (topology : Expr) : TreeM Bool := do
  let some std := standardTopologies.lookup num | return false
  surelySame topology std

/-- `full`: the text must show the order or the topology, see `renderLine`. -/
structure FilterKind where
  name  : String
  full  : Bool := false
  /-- Terms of `Along.parts`: key, term, `full` for this term. -/
  parts : Array (String × Expr × Bool) := #[]

/-- Sets that an order defines, with their number of bounds. -/
def intervals : List (Name × Nat) := [
  (`Set.Ioi, 1), (`Set.Iio, 1), (`Set.Ici, 1), (`Set.Iic, 1),
  (`Set.Ioo, 2), (`Set.Ioc, 2), (`Set.Ico, 2), (`Set.Icc, 2)]

/-- What "for `f`-almost every" means:
- `top`: for every number that is large enough;
- `cofinite`: for all elements but finitely many;
- `near`: for every one that is close enough to `pt`;
- `within`: same, among the elements of `set`. `pt` is one of them or not, as in Mathlib:
  `𝓝[s] a = 𝓝 a ⊓ 𝓟 s`;
- `above`, `below`: same, among those strictly greater, strictly less than `pt`;
- `except`: same, among those different from `pt`;
- `measure`: for almost every one, for the measure `mu`;
- `other`: anything else. -/
def filterKind (f : Expr) : TreeM FilterKind := do
  let f := plain f
  let .const c us := f.getAppFn | return { name := "other" }
  match c, f.getAppArgs with
  | `Filter.cofinite, #[_] => return { name := "cofinite" }
  | `Filter.atTop, #[ty, order] =>
    let some num ← numberOf ty | return { name := "other" }
    if ← isUsualOrder num ty order then return { name := "top" }
    return { name := "other", full := true }
  | `MeasureTheory.ae, #[_, ty, _, _, mu] =>
    -- `ae` also takes an outer measure.
    if (plain ty).isAppOf `MeasureTheory.Measure then
      return { name := "measure", parts := #[("mu", mu, false)] }
    return { name := "other" }
  | `nhds, #[ty, topology, pt] =>
    if let some num ← numberOf ty then
      unless ← isUsualTopology num topology do return { name := "other", full := true }
    return { name := "near", parts := #[("pt", pt, false)] }
  | `nhdsWithin, #[ty, topology, pt, set] =>
    let num ← numberOf ty
    if let some num := num then
      unless ← isUsualTopology num topology do return { name := "other", full := true }
    let one (name : String) : FilterKind := { name, parts := #[("pt", pt, false)] }
    let set := plain set
    let unusual (order : Expr) : TreeM Bool := do
      let some num := num | return false
      return !(← isUsualOrder num ty order)
    match set.getAppFn.constName?, set.getAppArgs with
    | some `Compl.compl, #[sets, _, _] =>
      let single := mkApp4 (.const `Singleton.singleton (us ++ us)) ty sets
        (.app (.const `Set.instSingletonSet us) ty) pt
      let others := mkApp3 (.const `Compl.compl us) sets (.app (.const `Set.instCompl us) ty) single
      if ← surelySame set others then return one "except"
    | some side, #[_, order, bound] =>
      let sides := [(`Set.Ioi, "above"), (`Set.Iio, "below")]
      if let some side := sides.lookup side then
        if ← notM (unusual order) <&&> surelySame bound pt then return one side
    | _, _ => pure ()
    let full ← match intervals.lookup (set.getAppFn.constName?.getD .anonymous), set.getAppArgs with
      | some bounds, args =>
        if args.size == bounds + 2 then unusual args[1]! else pure false
      | none, _ => pure false
    return { name := "within", parts := #[("pt", pt, false), ("set", set, full)] }
  | _, _ => return { name := "other" }

/-! ### Variables that disappear -/

/-- `s`: text of `e`. -/
def record (s : String) (e : Expr) : TreeM Unit := do
  let lctx ← getLCtx
  modify fun st => { st with shown := st.shown.push { text := s, term := e, lctx } }

/-- `e` uses `x` outside its proofs. Two proofs of one fact are the same in Lean. -/
def dependsOn (e x : Expr) : MetaM Bool := do
  let e ← Meta.transform e (pre := fun t => do
    if ← isProof t then return .done (.const ``True.intro []) else return .continue)
  return e.containsFVar x.fvarId!

/-- The type of `y` depends on `x`, or the type of a variable of this type does, and so on. -/
partial def typeDependsOn (y x : FVarId) : MetaM Bool := do
  let used := (collectFVars {} (← y.getType)).fvarIds
  return used.contains x || (← used.anyM (typeDependsOn · x))

/-- A text of the scope of `x` depends on `x`, and nothing tells it: `↑a = 0` for `(a : ZMod x)`.
`name`: the printed name. `first`: rank of the first text of the scope. Told by:
- the text itself;
- an entry of `hidden` about a constant of the text: `Ready c` for `@Ready x c`;
- a variable of the text: `‖v‖ ≤ 1` for `v : Fin x → ℝ`. The reader sees `x` where `v` is declared.
  When the type of `v` does not show `x`, that type is the text that counts. -/
def isUnshown (x : Expr) (name : String) (first : Nat) : TreeM Bool := do
  let x := x.fvarId!
  let entries := (← get).hidden.filter (mentions ·.v name)
  let silent (s : Shown) : MetaM Bool := do
    if mentions s.text name || entries.any (·.isIn s.text) then return false
    unless ← dependsOn s.term (.fvar x) do return false
    notM <| (collectFVars {} s.term).fvarIds.anyM fun y => do
      if y == x || !mentions s.text (← y.getUserName).toString then return false
      typeDependsOn y x
  let uses := ((← get).shown.extract first).filter (·.term.containsFVar x)
  limited (uses.anyM fun s => withLCtx' s.lctx (silent s)) do
    modify fun st => { st with unread := st.unread + 1 }
    return false

/-! ### What the text does not tell -/

/-- Collects `hidden` and `ops` in `e`, a term printed at the current point. `ty`: its type, when the
text gives it. -/
partial def note (e : Expr) (ty : Option Expr := none) : TreeM Unit := do
  let e ← yieldNames e
  let outer ← getLCtx
  -- What the entry names must be in the text: the constant, which a notation can replace, `⋯ ▸ h`,
  -- and the variables bound inside `e`.
  let matchesText (entry : Hidden) (v : Expr) : MetaM Bool := do
    let text := (← withLCtx' outer (treeLine e)).text
    let inner := (collectFVars {} v).fvarIds.filter (!outer.contains ·)
    return entry.isIn text &&
      (← inner.allM fun x => return mentions text (← x.getUserName).toString)
  let read : TreeM Unit := do
    let candidates ← IO.mkRef false
    let ops ← IO.mkRef (← get).ops
    forEachShown (e := e) fun t => do
      if let some op ← operation? t then ops.modify fun a => if a.contains op then a else a.push op
      unless ← candidates.get do
        candidates.set <| ← (← hiddenArgs t).anyM fun (_, h) => notM (isOnlyChoice h.value)
    let found ← ops.get
    modify fun st => { st with ops := found }
    unless ← candidates.get do return
    let hidden ← IO.mkRef (← get).hidden
    let pieces ← IO.mkRef (← get).pieces
    let told ← IO.mkRef #[]
    forEachUnsettled e ty fun h => do
      let f := (← render h.app.getAppFn PrettyPrinter.Delaborator.delabConst 1000000).text
      let v ← treeLine h.value
      let entry := { f, n := stem h.name, v := v.text }
      unless ← matchesText entry h.value do return false
      pieces.modify (·.union v.pieces)
      hidden.modify fun a => if a.contains entry then a else a.push entry
      told.modify (·.push h)
      return true
    let (found, printed) := (← hidden.get, ← pieces.get)
    modify fun st => { st with hidden := found, pieces := printed }
    -- A value can hide something too.
    for h in ← told.get do withLCtx h.lctx h.insts do note h.value
  limited read <| modify fun st => { st with unread := st.unread + 1 }

mutual
/-- Declares the variable, then passes it to `k` with its description. -/
partial def withBinder {α} (c : NameChoice) (bi : BinderInfo) (ty : Expr)
    (k : Expr → Binder → TreeM α) : TreeM α := do
  let ty := plain ty
  let (cls, p) ← classify bi ty
  let tyText ← text ty
  -- The atoms of a proposition are read one by one.
  if p.isNone then
    note ty
    record tyText ty
  let num ← numberOf ty
  withLocalDecl (c.name.getD unnamed) bi ty fun x => do
    -- Printed, not converted: the printer quotes a name that is also a token.
    let name ← if c.name.isSome then some <$> text x else pure none
    k x (.mk name c.made tyText (binderKind bi) cls num p)

partial def classify (bi : BinderInfo) (ty : Expr) : TreeM (String × Option Node) := do
  if ← isProp ty then return ("prop", some (← node ty))
  if bi.isInstImplicit || (← isClass? ty).isSome then return ("inst", none)
  match ty with
  | .sort _ => return (if isPropSort ty then "obj" else "sort", none)
  | .forallE .. => return ("fn", none)
  | _ => return ("obj", none)

/-- `e` must be a proposition. -/
partial def node (e : Expr) : TreeM Node := do
  let e := plain e
  match e with
  | .forallE .. => if ← isProp e then forallNode e #[] else atom e
  | _ =>
    if e.isAppOfArity ``And 2 then return .conn "and" (← (flatten ``And e).mapM node)
    if e.isAppOfArity ``Or 2 then return .conn "or" (← (flatten ``Or e).mapM node)
    if e.isAppOfArity ``Iff 2 then
      return .conn "iff" #[← node e.appFn!.appArg!, ← node e.appArg!]
    if e.isAppOfArity ``Not 1 then
      if isMem e.appArg! then return ← atom e
      return .conn "not" #[← node e.appArg!]
    if e.isAppOfArity ``Exists 2 then return ← existsNode "ex" e #[]
    if e.isAppOfArity `ExistsUnique 2 then return ← existsNode "exu" e #[]
    if e.isAppOfArity `Set.Finite 2 then return ← sizeNode "fin" e
    if e.isAppOfArity `Set.Infinite 2 then return ← sizeNode "inf" e
    if e.isAppOfArity `Filter.Eventually 3 then return ← filterNode "evt" e
    if e.isAppOfArity `Filter.Frequently 3 then return ← filterNode "frq" e
    atom e

partial def atom (e : Expr) : TreeM Node := do
  let s ← text e
  record s e
  checkAlike s e
  note e
  return .atom s

/-- `bs`: binders already read, outermost first. -/
partial def forallNode (e : Expr) (bs : Array Binder) : TreeM Node := do
  let e := plain e
  let close (n : TreeM Node) : TreeM Node := do
    if bs.isEmpty then n else return .quant "all" bs (← n)
  let .forallE n d b bi := e | close (node e)
  if !b.hasLooseBVar 0 && (← isProp d) then
    close do return .conn "imp" #[← node d, ← node (b.lowerLooseBVars 1 1)]
  else
    withBinder (← chooseInner n b) bi d fun x binder =>
      forallNode (b.instantiate1 x) (bs.push binder)

/-- `∃! x, ∃! y, p` is not `∃! (x, y), p`: only `∃` is merged. -/
partial def existsNode (t : String) (e : Expr) (bs : Array Binder) : TreeM Node := do
  let (n, d, b) := openPredicate e.appFn!.appArg! e.appArg!
  withBinder (← chooseInner n b) .default d fun x binder => do
    let b := plain (b.instantiate1 x)
    let bs := bs.push binder
    if t == "ex" && b.isAppOfArity ``Exists 2 then existsNode t b bs
    else return .quant t bs (← node b)

/-- `e`: a set is finite, or infinite. An atom unless the set is written `{x | p x}` or
`{(a, b, …) | p a b …}`. -/
partial def sizeNode (t : String) (e : Expr) : TreeM Node := do
  let some (dom, p) := setBuilder? e.appArg! | atom e
  let opened ← limited (openTuple? dom p) (return some none)
  match opened with
  | none =>
    let (n, d, b) := openPredicate dom p
    withBinder (← chooseInner n b) .default d fun x binder =>
      return .quant t #[binder] (← node (b.instantiate1 x))
  | some none => atom e
  | some (some q) => components q #[]
where
  components (q : Expr) (bs : Array Binder) : TreeM Node := do
    let .lam n d b _ := q.consumeMData | return .quant t bs (← node q)
    withBinder (← chooseInner n b) .default d fun x binder =>
      components (b.instantiate1 x) (bs.push binder)

/-- `∀ᶠ x in f, p x` or `∃ᶠ x in f, p x`. `∃ᶠ` has a plain meaning for `top` and `cofinite` only: an
atom for the others. -/
partial def filterNode (t : String) (e : Expr) : TreeM Node := do
  let #[dom, p, f] := e.getAppArgs | atom e
  let kind ← filterKind f
  if t == "frq" && kind.name != "top" && kind.name != "cofinite" then return ← atom e
  let (n, d, b) := openPredicate dom p
  let s ← text f (shown := d) (full := kind.full)
  checkFilter s (← text (plain d)) f
  note f (← inferType f)
  record s f
  let parts ← kind.parts.mapM fun (key, e, full) => do
    let s ← text e (shown := d) (full := full)
    record s e
    return (key, s)
  withBinder (← chooseInner n b) .default d fun x binder => do
    let first := (← get).shown.size
    let body ← node (b.instantiate1 x)
    let unshown ← isUnshown x (← text x) first
    return .along t { kind := kind.name, text := s, parts, unshown } binder body
end

/-! ### Declarations -/

/-- Binder names along the spine of the type. A name missing there is taken from the `fun` of the
value: `def f : ℕ → Prop := fun n => …`. -/
partial def spineNames (ty : Expr) (value? : Option Expr) : List Name :=
  match ty.consumeMData with
  | .forallE n _ b _ =>
    let (n, rest) := match value?.map Expr.consumeMData with
      | some (.lam m _ v _) => (if isMadeUp n && !isMadeUp m then m else n, some v)
      | _ => (n, none)
    n :: spineNames b rest
  | _ => []

/-- `inner` receives the variables and what is left of the type.
- `keepAll`: every variable gets a name, the value may refer to it.
- `inValue`: names written in the value of a definition. -/
partial def leading {α} (names : List Name) (keepAll : Bool) (inValue : NameSet) (e : Expr)
    (inner : Array Expr → Array Binder → Expr → TreeM α) : TreeM α :=
  go names e #[] #[]
where
  go (names : List Name) (e : Expr) (xs : Array Expr) (bs : Array Binder) : TreeM α := do
    match names, e.consumeMData with
    | n :: names, .forallE _ d b bi =>
      let c ← chooseName n (inValue ++ (← writtenNames b)) (keepAll || b.hasLooseBVar 0)
      withBinder c bi d fun x binder => go names (b.instantiate1 x) (xs.push x) (bs.push binder)
    | _, _ => inner xs bs e

mutual
partial def Node.texts : Node → List String
  | .atom s => [s]
  | .conn _ args => args.toList.flatMap Node.texts
  | .quant _ bs b => bs.toList.flatMap Binder.texts ++ b.texts
  | .along _ f b body => f.text :: b.texts ++ body.texts
partial def Binder.texts : Binder → List String
  -- `p` covers `ty`, without the names that `ty` binds itself.
  | .mk _ _ ty _ _ _ p => (p.map Node.texts).getD [ty]
end

/-- Two filters with the text of `f` differ. The words would show that text nowhere, and the reader
would not know. The words of `top` and `cofinite` say it all: they stay. -/
def Along.withText (f : Along) (alike : Array String) : Along :=
  if f.parts.isEmpty || !alike.contains f.text then f
  else { f with kind := "other", parts := #[] }

/-- What `Node.prune` needs of the whole tree. -/
structure Pruning where
  /-- Values of `hidden`, texts too. -/
  more  : List String
  alike : Array String

mutual
/-- - Removes made-up names that no printed text in their scope refers to: the only uses are inside
  instance arguments and proofs, which the printer hides. A name that a note tells stays.
- See `Along.withText`. -/
partial def Node.prune (p : Pruning) : Node → Node
  | .atom s => .atom s
  | .conn t args => .conn t (args.map (Node.prune p))
  | .quant t bs b => .quant t (pruneBinders p bs b.texts) (b.prune p)
  | .along t f b body =>
    let b' := if f.unshown then b else (pruneBinders p #[b] body.texts)[0]?.getD b
    .along t (f.withText p.alike) b' (body.prune p)
/-- `scope`: texts that follow the binders. -/
partial def pruneBinders (p : Pruning) (bs : Array Binder) (scope : List String) :
    Array Binder :=
  let step := fun (b : Binder) (done, scope) =>
    let .mk name made ty bi cls num prop := b
    let name := if made.isSome then name.filter fun n => scope.any (mentions · n) else name
    (Binder.mk name made ty bi cls num (prop.map (Node.prune p)) :: done, b.texts ++ scope)
  (bs.foldr step ([], p.more ++ scope)).1.toArray
end

def Content.texts : Content → List String
  | .empty => []
  | .concl n | .body n => n.texts
  | .set b n => b.texts ++ n.texts
  | .value s => [s]

def Content.prune (p : Pruning) : Content → Content
  | .concl n => .concl (n.prune p)
  | .body n => .body (n.prune p)
  | .set b n => .set ((pruneBinders p #[b] n.texts)[0]?.getD b) (n.prune p)
  | c => c

def Tree.hiddenTexts (t : Tree) : List String :=
  t.hidden.toList.map (·.v)

def Tree.prune (t : Tree) : Tree :=
  let p := { more := t.hiddenTexts, alike := t.alike }
  { t with binders := pruneBinders p t.binders t.content.texts, content := t.content.prune p }

mutual
partial def Node.binders : Node → List Binder
  | .atom _ => []
  | .conn _ args => args.toList.flatMap Node.binders
  | .quant _ bs b => bs.toList.flatMap Binder.all ++ b.binders
  | .along _ _ b body => b.all ++ body.binders
partial def Binder.all : Binder → List Binder
  | b@(.mk _ _ _ _ _ _ p) => b :: (p.map Node.binders).getD []
end

/-- Every binder, at any depth. -/
def Tree.allBinders (t : Tree) : List Binder :=
  t.binders.toList.flatMap Binder.all ++ match t.content with
    | .empty | .value _ => []
    | .concl n | .body n => n.binders
    | .set b n => b.all ++ n.binders

/-- Made-up names: rank of the binder, name. -/
def Tree.madeNames (t : Tree) : List (Nat × String) :=
  t.allBinders.filterMap fun (.mk name made ..) => return (← made, ← name)

/-- Ranks of the names that `prune` removed from `t`, when one of them left a trace: `x_1` in a text
or a name although no `x` is left. -/
def lostNames (t pruned : Tree) : Std.HashSet Nat :=
  let kept := pruned.madeNames.map (·.1)
  let lost := t.madeNames.filter (!kept.contains ·.1)
  let texts := pruned.binders.toList.flatMap Binder.texts ++ pruned.content.texts ++
    pruned.hiddenTexts ++
    pruned.allBinders.filterMap fun (.mk name ..) => name
  let trace := lost.any fun (_, n) =>
    let base := (n.splitOn "_").headD n
    texts.any fun s => (s.splitOn (base ++ "_")).length > 1
  if trace then .ofList (lost.map (·.1)) else {}

/-- Body of a definition as its author wrote it. The kernel only has the translation of a recursive
definition to recursors. Lean keeps the original for the equation lemma `f.eq_def`. -/
def sourceValue (env : Environment) (d : DefinitionVal) : Expr :=
  let form (params : List Name) (v : Expr) :=
    v.instantiateLevelParams params (d.levelParams.map .param)
  if let some i := Elab.Structural.eqnInfoExt.find? env d.name then form i.levelParams i.value
  else if let some i := Elab.WF.eqnInfoExt.find? env d.name then form i.levelParams i.value
  else if let some i := Elab.PartialFixpoint.eqnInfoExt.find? env d.name then
    form i.levelParams i.value
  else d.value

/-- Same as `setBuilder?`, also for the elements of a finite type as a `Finset`. -/
def comprehension? (e : Expr) : Option (Expr × Expr) :=
  let e := e.consumeMData
  setBuilder? e <|> match e.isAppOfArity `Finset.filter 4, e.getAppArgs with
    | true, #[dom, p, _, s] =>
      if s.consumeMData.isAppOfArity `Finset.univ 2 then some (dom, p) else none
    | _, _ => none

/-- `ty`: type of `e`. `none`: too long, incomplete, or the printer failed. A proof printed as `⋯` is
not a gap. -/
def shortValue (ty e : Expr) : MetaM (Option Out) := do
  let print := do
    let out ← withOptions (pp.maxSteps.set · maxShortSteps) (treeLine e ty)
    return if out.cut || out.text.length > maxShortChars then none else some out
  tryCatchRuntimeEx print fun _ => return none

/-- `v`: body of a definition, arguments introduced. `ty`: its type. `printed`: see `treeOf`. -/
def definitionContent (ty v : Expr) (printed : Bool) : TreeM Content := do
  if isPropSort ty then return .body (← node v)
  -- The value is a proof.
  if ← isProp ty then return .empty
  let v := plain v
  if let some (dom, p) := comprehension? v then
    let (n, d, b) := openPredicate dom p
    return ← withBinder (← chooseInner n b) .default d fun x binder =>
      return .set binder (← node (b.instantiate1 x))
  let short ← shortValue ty v
  if short.isSome || printed then note v ty
  let some out := short | return .empty
  modify fun s => { s with pieces := s.pieces.union out.pieces }
  return .value out.text

/-- - The type is a proposition: `concl`.
- Definition: see `definitionContent`.
- The type is data (constructor, inductive type…): binders only. `concl` holds a proposition, never
  a type. -/
def fullTree (ci : ConstantInfo) (printed : Bool) : TreeM Tree := do
  let env ← getEnv
  let value? := match ci with | .defnInfo d => some (sourceValue env d) | _ => none
  let statement ← pure value?.isNone <&&> isProp ci.type
  let inValue ← match value? with
    | some v => writtenNames v
    | none => pure {}
  leading (spineNames ci.type value?) value?.isSome inValue ci.type fun xs binders ty => do
    let content ← match value? with
      | some v => definitionContent ty (v.beta xs) printed
      | none => if statement then .concl <$> node ty else pure .empty
    -- The type of the result is in the signature.
    if !statement then note ty
    let num ← if value?.isSome then numberOf ty else pure none
    let st ← get
    return {
      binders, content, num, alike := st.alike, hidden := st.hidden, ops := st.ops
      pieces := st.pieces }

/-- Names are chosen before the printer decides what to hide. When a hidden variable took a name that
another binder could have, the tree is built again without that name.
`printed`: the declaration has a `value`, which shows a body too long for the tree. -/
def treeOf (ci : ConstantInfo) (printed : Bool := true) : TreeM Tree := do
  let start ← get
  let tree ← fullTree ci printed
  let pruned := tree.prune
  let bare := lostNames tree pruned
  if bare.isEmpty then return pruned
  set { start with bare }
  return (← fullTree ci printed).prune

end FoldoutExtract
