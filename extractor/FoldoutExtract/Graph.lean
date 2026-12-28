import FoldoutExtract.Hash

/-! Dependency graph of the roots, owners of the helpers, and the search for library twins.

`refsOf` and `kindOf` come from the extractor of the Riemann Proof Atlas
(Copyright (c) 2026 Ahmad Hassanat, MIT, see `LICENSE-ATLAS`). -/

open Lean

namespace FoldoutExtract

def kindOf : ConstantInfo → String
  | .axiomInfo _ => "axiom" | .defnInfo _ => "def" | .thmInfo _ => "theorem"
  | .opaqueInfo _ => "opaque" | .quotInfo _ => "quot" | .inductInfo _ => "inductive"
  | .ctorInfo _ => "ctor" | .recInfo _ => "recursor"

def refsOf (ci : ConstantInfo) : NameSet :=
  let s := ci.type.getUsedConstantsAsSet
  let s := match ci.value? (allowOpaque := true) with
    | some v => v.getUsedConstants.foldl (·.insert ·) s
    | none => s
  match ci with
  | .inductInfo i => i.ctors.foldl (·.insert ·) s
  | .ctorInfo c => s.insert c.induct
  | .recInfo r => r.all.foldl (·.insert ·) s
  | _ => s

/-- Compiler-generated. `Name.isInternalDetail` alone answers `true` for every private
declaration, because of the `0` in `_private.M.0.foo`. -/
def isAux (n : Name) : Bool :=
  (privateToUserName n).isInternalDetail

/-- Component made by the compiler, whatever follows it: `_proof_1`, `match_1_4`, `eq_2`. -/
def isHelperPart (s : String) : Bool :=
  isHelperSuffix s ||
    ["match_", "eq_", "omega_"].any (numbered s · fun c => c.isDigit || c == '_')
where
  numbered (s pre : String) (p : Char → Bool) : Bool :=
    (s.dropPrefix? pre).any fun rest => !rest.isEmpty && rest.all p
  /-- Also stripped from the end of what is left. -/
  isHelperSuffix (s : String) : Bool :=
    s.startsWith "_" || ["match_", "proof_", "eq_"].any (numbered s · Char.isDigit) ||
      ["eq_def", "eq_unfold", "congr_simp"].contains s

/-- `aux` name without its internal suffixes, private prefix kept. The first component stays.
Same rule as `strip_internal` of `foldout import`: a helper is folded into the name found here. -/
def stripHelper (n : Name) : Name := Id.run do
  let parts := (privateToUserName n).components.map fun
    | .str _ s => s
    | _ => ""
  let mut keep := match (parts.drop 1).findIdx? isHelperPart with
    | some i => i + 1
    | none => parts.length
  while keep > 1 && isHelperPart.isHelperSuffix parts[keep - 1]! do keep := keep - 1
  return (parts.length - keep).fold (init := n) fun _ _ n => n.getPrefix

/-- Folded by the importer although it is not `aux`: `f.congr_simp`. -/
def isOrdinaryHelper : Name → Bool
  | .str _ s => ["eq_def", "eq_unfold", "congr_simp"].contains s
  | _ => false

/-- Declaration that owns the helper `n`. Order: `docs/format.md`, "Folding". -/
def ownerOf (known : Name → Bool) (n : Name) : Option Name :=
  if !isAux n && !isOrdinaryHelper n then none else
  let stripped := stripHelper n
  if stripped == n then none
  else if known stripped then some stripped
  else
    let plain := privateToUserName stripped
    if known plain then some plain else none

structure Project where
  env      : Environment
  prefixes : List Name

def Project.moduleOf (p : Project) (n : Name) : Name :=
  match p.env.getModuleIdxFor? n with
  | some i => p.env.header.moduleNames[i.toNat]!
  | none => p.env.mainModule

/-- Component-wise: `OAI` matches `OAI.Geometry`, not `OAIfoo`. -/
def Project.owns (p : Project) (n : Name) : Bool :=
  let m := p.moduleOf n
  p.prefixes.any (·.isPrefixOf m)

structure Vertex where
  name  : Name
  ci    : ConstantInfo
  ext   : Bool
  /-- Sorted by text, itself excluded. Empty on external leaves. -/
  refs  : Array String := #[]
  /-- Same order as `refs`. -/
  srefs : Array String := #[]

def sortedNames (s : NameSet) (self : Name) : Array Name × Array String :=
  let a := s.toArray.filterMap fun n => if n == self then none else some (n, n.toString)
  let a := a.qsort fun a b => a.2 < b.2
  (a.map (·.1), a.map (·.2))

/-- Breadth first from the roots. External declarations are not expanded.
A proof can use the helpers of a declaration without the declaration: Lean unfolds a definition,
`simp` uses `foo._simp_1`. The owner of each helper is visited too, in a library as well. -/
partial def walk (p : Project) (roots : List Name) : Except String (Array Vertex) := do
  let mut seen : NameHashSet := {}
  let mut queue : Array Name := #[]
  for r in roots do
    unless seen.contains r do
      seen := seen.insert r
      queue := queue.push r
  let mut out : Array Vertex := #[]
  let mut i := 0
  while h : i < queue.size do
    let n := queue[i]
    i := i + 1
    let some ci := p.env.find? n | throw s!"constant '{n}' is used but not in the environment"
    let mut next := (ownerOf p.env.contains n).toArray
    if p.owns n then
      let (names, refs) := sortedNames (refsOf ci) n
      let (_, srefs) := sortedNames ci.type.getUsedConstantsAsSet n
      out := out.push { name := n, ci, ext := false, refs, srefs }
      next := names ++ next
    else
      out := out.push { name := n, ci, ext := true }
    for r in next do
      unless seen.contains r do
        seen := seen.insert r
        queue := queue.push r
  return out

/-- No source range: made by the compiler or by a command such as `structure`.
Covers `Prod.mk.injEq` and `f.eq_def`, which have ordinary names. -/
def isGenerated (env : Environment) (n : Name) : Bool :=
  isAux n || (declRangeExt.find? (level := .server) env n).isNone

/-- Library theorem with the statement of a project theorem. -/
structure Twin where
  name   : Name
  /-- Tells apart two libraries that use one name. -/
  module : Name
  /-- Deprecated. Known for the loaded modules only. -/
  old    : Bool := false

/-- In Lean, Batteries or Mathlib, not in another library. -/
def Twin.isMain (t : Twin) : Bool :=
  [`Init, `Std, `Lean, `Batteries, `Mathlib].contains t.module.getRoot

/-- Value of the key `twin`: the name, after the library when `isMain` is false.
The private prefix holds the module: it is left out after the library. -/
def Twin.text (t : Twin) : String :=
  if t.isMain then t.name.toString else s!"{t.module.getRoot}: {privateToUserName t.name}"

/-- Order of preference between library theorems that state the same thing. -/
def Twin.better (a b : Twin) : Bool :=
  let rank (t : Twin) : Nat :=
    (if isPrivateName t.name then 4 else 0) + (if t.isMain then 0 else 2) + (if t.old then 1 else 0)
  let (ra, rb) := (rank a, rank b)
  if ra != rb then ra < rb else
  let (sa, sb) := (a.name.toString, b.name.toString)
  if sa.length != sb.length then sa.length < sb.length else
  if sa != sb then sa < sb else a.module.toString < b.module.toString

/-- Function and argument count of an application, metadata skipped. -/
partial def appHead (e : Expr) (args : Nat := 0) : UInt64 :=
  match e with
  | .mdata _ e => appHead e args
  | .app f _   => appHead f (args + 1)
  | .const n _ => mixHash n.hash (hash args)
  | .bvar i    => mixHash (hash i) (hash args)
  | _          => 7

/-- Cheap value shared by any two statements that `sameType` accepts: number of leading binders,
head of the conclusion and of each of its arguments. Spares the hash of most library theorems. -/
partial def fingerprint (e : Expr) (binders : UInt64 := 0) : UInt64 :=
  match e with
  | .mdata _ e => fingerprint e binders
  | .forallE _ _ b _ => fingerprint b (binders + 1)
  | e => go e (mixHash binders (appHead e))
where
  go (e : Expr) (acc : UInt64) : UInt64 :=
    match e with
    | .mdata _ e => go e acc
    | .app f a   => go f (mixHash acc (appHead a))
    | _          => acc

/-- Statements to look for in the libraries: the theorems of the project. -/
structure Wanted where
  byHash : Std.HashMap UInt64 (Array ConstantInfo) := {}
  prints : Std.HashSet UInt64 := {}

/-- Cheap filter: `false` when no wanted statement can be the one of `ci`. -/
def Wanted.mayHold (w : Wanted) (ci : ConstantInfo) : Bool :=
  (ci matches .thmInfo _) && w.prints.contains (fingerprint ci.type)

abbrev Found := HashState × Std.HashMap Name Twin

/-- Notes `t`, the theorem `ci`, as the twin of each wanted theorem that it states.
A twin is confirmed by `sameType`: an equal hash is only a filter. -/
def Wanted.offer (w : Wanted) (found : Found) (ci : ConstantInfo) (t : Twin) : Found := Id.run do
  let (st, twins) := found
  let (h, st) := (hashType ci).run st
  let mut twins := twins
  for v in w.byHash.getD h #[] do
    let better := match twins[v.name]? with
      | some known => t.better known
      | none => true
    if better && sameType v ci then twins := twins.insert v.name t
  return (st, twins)

/-- Statement hashes of `vs`, the statements to look for, and their twins in the loaded modules. -/
def hashesAndTwins (p : Project) (vs : Array Vertex) :
    Std.HashMap Name UInt64 × Wanted × Std.HashMap Name Twin := Id.run do
  let mut st : HashState := {}
  let mut hashes : Std.HashMap Name UInt64 := {}
  let mut byHash : Std.HashMap UInt64 (Array ConstantInfo) := {}
  let mut prints : Std.HashSet UInt64 := {}
  for v in vs do
    if isAux v.name then continue
    let (h, st') := (hashType v.ci).run st
    st := st'
    hashes := hashes.insert v.name h
    if !v.ext && v.ci matches .thmInfo _ then
      byHash := byHash.alter h fun a? => some ((a?.getD #[]).push v.ci)
      prints := prints.insert (fingerprint v.ci.type)
  let wanted : Wanted := { byHash, prints }
  let step := fun (found : Found) (n : Name) (ci : ConstantInfo) =>
    if !wanted.mayHold ci || p.owns n || isGenerated p.env n then found
    else wanted.offer found ci
      { name := n, module := p.moduleOf n, old := Linter.isDeprecated p.env n }
  let (_, twins) := p.env.constants.fold step (st, {})
  return (hashes, wanted, twins)

/-! ### Libraries that the proof does not load

Lean refuses to load two libraries that give one name to different things. Their compiled modules are
read one by one instead, and each twin keeps the name of its library. -/

/-- Compiled modules of the workspace that are neither loaded nor part of the project. -/
def otherModules (p : Project) : IO (Array (Name × System.FilePath)) := do
  let mut found := #[]
  for dir in (← addSearchPathFromEnv {}) do
    unless ← dir.isDir do continue
    let depth := dir.components.length
    for file in (← dir.walkDir) do
      unless file.extension == some "olean" do continue
      let m := ((file.withExtension "").components.drop depth).foldl Name.str .anonymous
      unless (p.env.getModuleIdx? m).isSome || p.prefixes.any (·.isPrefixOf m) do
        found := found.push (m, file)
  return found

/-- Content of a compiled module, private part included. Stays in memory: the names found point to it. -/
def readModule (file : System.FilePath) : IO ModuleData := do
  let server := OLeanLevel.server.adjustFileName file
  let priv := OLeanLevel.private.adjustFileName file
  let files := if ← priv.pathExists then #[file, server, priv] else #[file]
  let parts ← readModuleDataParts files
  let some (data, _) := parts.back? | throw <| IO.userError s!"'{file}' is empty"
  return data

/-- The entries of an extension have no type in `ModuleData`. Those of `declRangeExt` are pairs. -/
private unsafe def hasRangeUnsafe (data : ModuleData) (n : Name) : Bool :=
  data.entries.any fun (ext, entries) => ext == declRangeExt.name &&
    entries.any fun e => (unsafeCast e : Name × DeclarationRanges).1 == n

/-- Same test as in `isGenerated`, for a module that is not loaded. -/
@[implemented_by hasRangeUnsafe]
private opaque hasRange (data : ModuleData) (n : Name) : Bool

/-- `twins`, completed with the modules of `files`, then the modules that could not be read.
A statement that names something of the project is skipped: in a library, that name is another thing. -/
def twinsInFiles (p : Project) (w : Wanted) (twins : Std.HashMap Name Twin)
    (files : Array (Name × System.FilePath)) :
    IO (Std.HashMap Name Twin × Array (Name × String)) := do
  let mut found : Found := ({}, twins)
  let mut failed : Array (Name × String) := #[]
  for (m, file) in files do
    match ← (readModule file).toBaseIO with
    | .error e => failed := failed.push (m, e.toString)
    | .ok data =>
      for ci in data.constants do
        if w.mayHold ci && !isAux ci.name && hasRange data ci.name &&
            !ci.type.getUsedConstants.any p.owns then
          found := w.offer found ci { name := ci.name, module := m }
  return (found.2, failed)

end FoldoutExtract
