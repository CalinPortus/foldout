import FoldoutExtract.Print

/-! What the printed text shows of a term, and two things it does not tell:
- the operations whose result is not the one of school arithmetic: `ops`;
- the implicit arguments that nothing in the text settles: `hidden`. -/

open Lean Meta PrettyPrinter Delaborator

namespace FoldoutExtract

/-- `optParam`, `autoParam`, `outParam` and metadata tell the elaborator what to do.
They do not change the meaning. -/
partial def plain (e : Expr) : Expr :=
  let e' := e.consumeMData.consumeTypeAnnotations
  if e' == e then e else plain e'

/-! ### Number types -/

/-- Library that declares each number type. The name alone is not enough: a proof without Mathlib
can have its own `Real`. -/
def numberTypes : List (Name × String × Name) := [
  (`Nat, "nat", `Init), (`Int, "int", `Init), (`Rat, "rat", `Init), (`Real, "real", `Mathlib),
  (`Complex, "complex", `Mathlib)]

/-- Standard number type that `ty` is, without unfolding anything. The printed type cannot tell: a
namespace can have its own `Real`, a notation `ℝ` can stand for another type. -/
def numberOf (ty : Expr) : MetaM (Option String) := do
  let .const n _ := plain ty | return none
  let some (word, library) := numberTypes.lookup n | return none
  let env ← getEnv
  let some i := env.getModuleIdxFor? n | return none
  return if library.isPrefixOf env.header.moduleNames[i]! then some word else none

/-! ### Walk -/

/-- Name that the printer gives to a binder at the current point, when `pp.safeShadowing` is off. -/
def printedName (n : Name) : MetaM Name := do
  let lctx ← getLCtx
  let base := if n.isAnonymous then `a else n.eraseMacroScopes
  return if lctx.usesUserName base then lctx.getUnusedName base else base

/-- A proof printed as `⋯`. The printer shows the name of a variable or of a theorem. -/
def isElided (e : Expr) : MetaM Bool :=
  pure !e.isAtomic <&&> isProof e

/-- The reader can look up the type of `e`: it is not elided, and not a proof under a name that Lean
made. -/
def isReadable (e : Expr) : MetaM Bool := do
  if let .const n _ := e.consumeMData then return !(privateToUserName n).isInternalDetail
  return !(← isElided e)

/-- Binder kind of each argument: the printer writes the explicit ones only. -/
def binderInfos (f : Expr) (args : Array Expr) : MetaM (Array BinderInfo) := do
  let info ← getFunInfoNArgs f args.size
  return args.mapIdx fun i _ => (info.paramInfo[i]?.map (·.binderInfo)).getD .default

/-- Runs `f` on `e` and on the subterms that the printed text shows, under real variables.
Left out: proofs, implicit arguments, instances, the result type of a `match`. -/
partial def forEachShown (f : Expr → MetaM Unit) (e : Expr) : MetaM Unit := do
  if ← isElided e then return
  let go := forEachShown f
  let under (n : Name) (d b : Expr) (bi : BinderInfo) : MetaM Unit := do
    go d
    withLocalDecl (← printedName n) bi d fun x => go (b.instantiate1 x)
  match e with
  | .mdata _ e => go e
  | .lam n d b bi | .forallE n d b bi => under n d b bi
  | .letE n t v b _ =>
    go t
    go v
    withLetDecl (← printedName n) t v fun x => go (b.instantiate1 x)
  | .proj _ _ s => go s
  | .const .. => f e
  | .app .. =>
    f e
    let fn := e.getAppFn
    let args := e.getAppArgs
    unless fn.isConst do go fn
    let motive := (← matchMatcherApp? e).map (·.getMotivePos)
    for h : i in [0:args.size], bi in ← binderInfos fn args do
      if bi.isExplicit && motive != some i then go args[i]
  | _ => return

/-! ### Operations -/

/-- Both operands are numerals and the result is the one of school arithmetic: `5 - 3`, `6 / 3`. -/
def isExact (op : String) (a b : Expr) : MetaM Bool := do
  if op == "int_div" then
    let (some a, some b) := (← getIntValue? a, ← getIntValue? b) | return false
    return b != 0 && a % b == 0
  let (some a, some b) := (← getNatValue? a, ← getNatValue? b) | return false
  return if op == "nat_sub" then b ≤ a else b != 0 && a % b == 0

/-- Operation at the head of `e`, when its result can differ from the one of school arithmetic. The
kernel term decides: the type of the operands and the instance do not print. -/
def operation? (e : Expr) : MetaM (Option String) := do
  let .const c _ := e.getAppFn | return none
  let args := e.getAppArgs
  let found (op : String) (first : Nat) : MetaM (Option String) := do
    if let (some a, some b) := (args[first]?, args[first + 1]?) then
      if ← isExact op a b then return none
    return some op
  -- `inst`: position of the instance. `std`: the usual one for each type.
  let usual (inst : Nat) (std : List (String × String × Expr)) : MetaM (Option String) := do
    let some i := args[inst]? | return none
    let some num ← numberOf (← whnfR args[0]!) | return none
    let some (op, std) := std.lookup num | return none
    unless ← withNewMCtxDepth (withReducibleAndInstances (isDefEq i std)) do return none
    found op (inst + 1)
  let hetero (cls : Name) (t inst : Name) : Expr :=
    mkApp2 (.const cls [.zero]) (.const t []) (.const inst [])
  match c with
  | ``Nat.sub => found "nat_sub" 0
  | ``Nat.div => found "nat_div" 0
  | ``Int.ediv | ``Int.tdiv | ``Int.fdiv => found "int_div" 0
  | ``Sub.sub => usual 1 [("nat", "nat_sub", .const ``instSubNat [])]
  | ``HSub.hSub => usual 3 [("nat", "nat_sub", hetero ``instHSub ``Nat ``instSubNat)]
  | ``Div.div => usual 1 [("nat", "nat_div", .const ``Nat.instDiv []),
      ("int", "int_div", .const ``Int.instDiv [])]
  | ``HDiv.hDiv => usual 3 [("nat", "nat_div", hetero ``instHDiv ``Nat ``Nat.instDiv),
      ("int", "int_div", hetero ``instHDiv ``Int ``Int.instDiv)]
  | _ => return none

/-! ### Hidden arguments -/

/-- A variable of type `ty` is a value: neither a proof, nor an instance, nor a type, nor a family of
one of them. A predicate is a value. -/
def isValueType (ty : Expr) : MetaM Bool := do
  if ← isProp ty then return false
  if (← isClass? ty).isSome then return false
  forallTelescopeReducing ty fun _ r => do
    let .sort l := (← whnfR r) | return true
    return l.isEquiv .zero

/-- Parameters of `f` whose value the text gives, when it is applied to `args`:
- those that it writes: explicit, and not a proof printed as `⋯`;
- those in the type of a parameter that is given, instances excepted. -/
def settled (f : Expr) (args : Array Expr) : MetaM (Array Bool) := do
  forallBoundedTelescope (← inferType f) args.size fun xs _ => do
    let mut given := Array.replicate xs.size false
    -- A type mentions earlier parameters only: one pass from the last to the first is enough.
    for i in (Array.range xs.size).reverse do
      let d ← xs[i]!.fvarId!.getDecl
      if d.binderInfo.isInstImplicit then continue
      if ← pure d.binderInfo.isExplicit <&&> isReadable args[i]! then given := given.set! i true
      if given[i]! then
        let uses := (collectFVars {} d.type).fvarSet
        for j in [0:i] do if uses.contains xs[j]!.fvarId! then given := given.set! j true
    return given

/-- Implicit argument of the application of a constant. -/
structure HiddenArg where
  app   : Expr
  /-- Name of the parameter. -/
  name  : Name
  value : Expr
  /-- Place of the application. -/
  lctx  : LocalContext
  insts : LocalInstances

/-- Made by Lean for each inductive type: `T.rec`, `T.casesOn`, `T.noConfusion`. Their arguments
follow from the type of the others: they say nothing about the statement. -/
def isRecursorLike (env : Environment) (n : Name) : Bool :=
  isRecCore env n || isAuxRecursor env n || isNoConfusion env n

/-- Values that the application `e` hides and does not settle by itself, with their position. -/
def hiddenArgs (e : Expr) : MetaM (Array (Nat × HiddenArg)) := do
  let f := e.getAppFn
  let .const c _ := f | return #[]
  if isRecursorLike (← getEnv) c then return #[]
  let args := e.getAppArgs
  let infos ← binderInfos f args
  let mut found := #[]
  for i in [0:args.size] do
    if infos[i]! matches .implicit | .strictImplicit then
      if ← isValueType (← inferType args[i]!) then found := found.push i
  if found.isEmpty then return #[]
  let given ← settled f args
  found := found.filter fun i => !given.getD i true
  if found.isEmpty then return #[]
  let names ← forallBoundedTelescope (← inferType f) args.size fun xs _ =>
    xs.mapM (·.fvarId!.getUserName)
  let (lctx, insts) := (← getLCtx, ← getLocalInstances)
  return found.map fun i => (i, { app := e, name := names[i]!, value := args[i]!, lctx, insts })

/-! ### What the rest of the text settles

`Fin.castLE ⋯ i = j` hides a bound, and `j` gives it. The types are computed again with a hole for
each argument that the text hides. Unification fills those that the text settles. -/

structure Holes where
  /-- Filled holes are settled. -/
  args  : Array (Expr × HiddenArg) := #[]
  /-- Holes of instances, with the instance. -/
  insts : Array (Expr × Expr) := #[]

abbrev HoleM := StateRefT Holes MetaM

/-- Finds each instance whose class has an output, once the inputs are known. Lean does the same. -/
partial def fillInstances : HoleM Unit := do
  let mut waiting := #[]
  let mut nested := #[]
  for (hole, inst) in (← get).insts do
    let ty ← instantiateMVars (← inferType hole)
    let .const c _ := ty.getAppFn | continue
    let outs := (getOutParamPositions? (← getEnv) c).getD #[]
    let args := ty.getAppArgs
    let inputs := (Array.range args.size).filter (!outs.contains ·)
    if outs.isEmpty || inputs.isEmpty then continue
    if inputs.any (args[·]!.getAppFn.isMVar) then
      waiting := waiting.push (hole, inst)
    else
      let f := inst.getAppFn
      let (holes, infos, _) ← forallMetaBoundedTelescope (← inferType f) inst.getAppNumArgs
      if ← isDefEq (← inferType (mkAppN f holes)) ty then
        let parts := (holes.zip inst.getAppArgs).zip infos
        nested := nested ++ (parts.filter (·.2.isInstImplicit)).map (·.1)
  modify fun st => { st with insts := waiting ++ nested }
  unless nested.isEmpty do fillInstances

/-- Type of `e`, with holes. `expected`: what the text around `e` tells about it. -/
partial def readType (e : Expr) (expected : Option Expr := none) : HoleM Expr := do
  let agree (ty : Expr) : HoleM Unit := do
    if let some expected := expected then discard <| isDefEq ty expected
  match e with
  | .mdata _ e => readType e expected
  | .lam n d b bi =>
    discard <| readType d
    let expected ← expected.mapM fun ty => do whnf (← instantiateMVars ty)
    let ty ← withLocalDecl (← printedName n) bi d fun x => do
      let result := match expected with
        | some (.forallE _ _ r _) => some (r.instantiate1 x)
        | _ => none
      mkForallFVars #[x] (← readType (b.instantiate1 x) result)
    agree ty
    return ty
  | .forallE n d b bi =>
    discard <| readType d
    withLocalDecl (← printedName n) bi d fun x => discard <| readType (b.instantiate1 x)
    inferType e
  | .letE n t v b _ =>
    discard <| readType v
    withLetDecl (← printedName n) t v fun x => do
      mkLetFVars #[x] (← readType (b.instantiate1 x) expected)
  | .proj _ _ s =>
    discard <| readType s
    let ty ← inferType e
    agree ty
    return ty
  | .app .. =>
    if ← isElided e then return ← inferType e
    let fn := e.getAppFn
    let args := e.getAppArgs
    let mut ty ← if fn.isConst then inferType fn else readType fn
    let infos ← binderInfos fn args
    let hidden ← hiddenArgs e
    let motive := (← matchMatcherApp? e).map (·.getMotivePos)
    let mut shown := #[]
    for i in [0:args.size] do
      let arg := args[i]!
      let .forallE _ d b _ ← whnf ty | ty ← inferType (mkAppN fn (args.extract 0 (i + 1)))
      let mut value := arg
      if motive == some i then
        -- `fun _ => T`: the text does not give `T`.
        let sort? ← lambdaTelescope arg fun xs r => do
          if xs.any fun x => r.containsFVar x.fvarId! then return none else some <$> inferType r
        if let some sort := sort? then
          let hole ← mkFreshExprMVar sort
          value ← lambdaTelescope arg fun xs _ => mkLambdaFVars xs hole
      else if infos[i]!.isExplicit then
        if ← isReadable arg then shown := shown.push (arg, d)
      else
        value ← mkFreshExprMVar d
        if infos[i]!.isInstImplicit then
          modify fun st => { st with insts := st.insts.push (value, arg) }
        if let some (_, h) := hidden.find? (·.1 == i) then
          modify fun st => { st with args := st.args.push (value, h) }
      ty := b.instantiate1 value
    agree ty
    for (arg, d) in shown do discard <| readType arg (some d)
    fillInstances
    ty ← instantiateMVars ty
    agree ty
    return ty
  | _ =>
    let ty ← inferType e
    agree ty
    return ty

/-- `e` is a variable, and no other variable of its type is visible: the reader has no choice. -/
def isOnlyChoice (e : Expr) : MetaM Bool := do
  let .fvar id := e.consumeMData | return false
  let ty := plain (← instantiateMVars (← id.getType))
  for d in ← getLCtx do
    if d.isImplementationDetail || d.fvarId == id then continue
    if plain (← instantiateMVars d.type) == ty then return false
  return true

/-- Runs `tell` on the values that the printed form of `e` hides and that nothing in it settles, in
order. Its answer is `true` when the reader knows the value from then on: one value can settle the
next ones. `ty`: type of `e`, when the text gives it. -/
def forEachUnsettled (e : Expr) (ty : Option Expr) (tell : HiddenArg → MetaM Bool) :
    MetaM Unit := do
  let (_, holes) ← (do discard <| readType e ty; fillInstances : HoleM Unit).run {}
  let fill (hole value : Expr) : MetaM Bool := withReducibleAndInstances <| isDefEq hole value
  for (hole, h) in holes.args do
    withLCtx h.lctx h.insts do if ← isOnlyChoice h.value then discard <| fill hole h.value
  for (hole, h) in holes.args do
    withLCtx h.lctx h.insts do
      -- The text can also lead to another value.
      let filled ← instantiateMVars hole
      if filled.hasExprMVar then
        if ← tell h then discard <| fill filled h.value
      else unless ← fill filled h.value do discard <| tell h

end FoldoutExtract
