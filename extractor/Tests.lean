import FoldoutExtract.Main
import Tests.Fixture

/-! Checks on `Tests/Fixture.lean`. They run when this file is compiled: `lake test`. -/

open Lean Meta FoldoutExtract

namespace Tests

def check (what : String) (ok : Bool) : MetaM Unit :=
  unless ok do throwError "{what}"

def project : MetaM Project := return { env := (← getEnv), prefixes := [`Tests] }

def fixture (n : Name) : MetaM ConstantInfo := getConstInfo (`Fixture ++ n)

/-! ### Hash and comparison -/

def hash (ci : ConstantInfo) : UInt64 := (hashType ci).run' {} |>.run
def hashOf (n : Name) : MetaM UInt64 := return hash (← fixture n)

def same (a b : Name) : MetaM Unit := do
  check s!"{a} and {b}: hashes differ" ((← hashOf a) == (← hashOf b))
  check s!"{a} and {b}: not equal" (sameType (← fixture a) (← fixture b))
  check s!"{a} and {b}: fingerprints differ" <|
    fingerprint (← fixture a).type == fingerprint (← fixture b).type

def different (a b : Name) : MetaM Unit := do
  check s!"{a} and {b}: same hash" ((← hashOf a) != (← hashOf b))
  check s!"{a} and {b}: equal" (!sameType (← fixture a) (← fixture b))

run_meta do
  same `hash_base `hash_renamed
  same `hash_base `hash_kinds
  different `hash_base `hash_universes
  different `hash_constant `hash_constant'
  different `hash_literal `hash_literal'
  different `hash_nat `hash_int
  different `hash_order `hash_order'

-- Metadata is ignored, wherever it is.
run_meta do
  let ci ← fixture `hash_base
  let wrapped := ci.type.replace fun
    | .bvar i => some (.mdata (KVMap.empty.setBool `x true) (.bvar i))
    | _ => none
  let ci' : ConstantInfo := .axiomInfo { ci.toConstantVal with type := wrapped, isUnsafe := false }
  check "metadata not inserted" (wrapped != ci.type)
  check "metadata changes the hash" (hash ci == hash ci')
  check "metadata changes the comparison" (sameType ci ci')
  check "metadata changes the fingerprint" (fingerprint ci.type == fingerprint wrapped)

-- Fixed values: a change here breaks the comparison with files written earlier.
#guard toHex (hashString "") == "f52a15e9a9b5e89b"
#guard toHex (hashNat (2^64)) != toHex (hashNat 0)
#guard toHex 1 == "0000000000000001"
run_meta do
  let h := toHex (← hashOf `hash_literal)
  check s!"hash algorithm changed: {h}" (h == "8f458722c913253f")

/-! ### Walk -/

def vertices (roots : List Name) : MetaM (Array Vertex) := do
  ofExcept (walk (← project) (roots.map (`Fixture ++ ·)))

run_meta do
  let vs ← vertices [`uses_hidden]
  let some root := vs[0]? | throwError "no root"
  let hidden := "_private.Tests.Fixture.0.Fixture.hidden"
  check "lemma used by the proof only: missing from refs" (root.refs.contains hidden)
  check "lemma used by the proof only: present in srefs" (!root.srefs.contains hidden)
  check "srefs not a subset of refs" (root.srefs.all root.refs.contains)
  let some v := vs.find? (·.name.toString == hidden) | throwError "private lemma not reached"
  check "private lemma taken for a generated one" (!isAux v.name)
  check "library lemma expanded" (vs.any fun v => v.name == ``Nat.le_succ && v.ext && v.refs.isEmpty)

#guard isAux `Foo.bar._proof_1
#guard isAux `Foo.bar.match_1
#guard !isAux `Foo.bar

run_meta do
  let p ← project
  check "own module" (p.owns `Fixture.main)
  check "prefix is not by component" (!{ p with prefixes := [`Test] }.owns `Fixture.main)
  check "core module" (!p.owns `Nat.add_comm)

/-! ### Owners

Same cases as `suffixes` and `resolution_order` in `crates/foldout-core/src/names.rs`: the importer
folds a helper into the name found here. -/

def helper (s : String) : Name := parseName s

#guard [("f._proof_1", "f"), ("f._proof_1_4", "f"), ("f._simp_1_2", "f"), ("f.eq_1", "f"),
  ("f.match_1.eq_2", "f"), ("f.match_1_4", "f"), ("f.match_1_1.splitter", "f"),
  ("f._sparseCasesOn_1.else_eq", "f"), ("f._unary.induct_unfolding", "f"),
  ("_private.M.0.f._proof_1", "_private.M.0.f"), ("_private.M.0.N.f", "_private.M.0.N.f"),
  ("_private.M.0._auto_50", "_private.M.0._auto_50"), ("f.eq_of_lt", "f.eq_of_lt"),
  ("f.proof_idea", "f.proof_idea"), ("eq_1", "eq_1")].all fun (n, owner) =>
    stripHelper (helper n) == helper owner

def owner (n : String) (known : List String) : Option Name :=
  ownerOf ((known.map helper).contains ·) (helper n)

#guard owner "_private.M.0.f._proof_1" ["_private.M.0.f", "f"] == some (helper "_private.M.0.f")
#guard owner "_private.M.0.f._proof_1" ["f"] == some `f
#guard owner "_private.M.0.f._proof_1" [] == none
-- The private `f` of another module is not the owner.
#guard owner "_private.M.0.f._proof_1" ["_private.L.0.f"] == none
-- Not a helper.
#guard owner "f.match_1_4x" ["f"] == none
-- Not `aux`, folded by the importer all the same.
#guard owner "f.congr_simp" ["f"] == some `f

run_meta do
  let vs ← vertices [`uses_helper]
  let some root := vs[0]? | throwError "no root"
  check s!"refs of the root: {root.refs}" <|
    root.refs.contains "Fixture.boxed._proof_1" && !root.refs.contains "Fixture.boxed"
  let some v := vs.find? (·.name == `Fixture.boxed) | throwError "owner not visited"
  check "owner: taken for a leaf" !v.ext
  check "owner: references not visited" <|
    v.refs.contains "Subtype" && vs.any (·.name == ``Subtype)

-- Same in a library: the owner has its own line, as a leaf.
run_meta do
  let p := { ← project with prefixes := [] }
  let vs ← ofExcept (walk p [`Fixture.boxed._proof_1])
  check s!"owner in a library: {vs.map (·.name)}" <|
    vs.map (fun v => (v.name, v.ext, v.refs)) ==
      #[(`Fixture.boxed._proof_1, true, #[]), (`Fixture.boxed, true, #[])]

/-! ### Tags -/

run_meta do
  let tag (n : Name) : MetaM (Option String) := do tagOf (`Fixture ++ n) (← fixture n)
  check "tag: class" ((← tag `Nice) == some "class" && (← tag `Pointed) == some "class")
  check "tag: class with several constructors" ((← tag `Several) == none)
  check "tag: structure" ((← tag `Point) == some "structure")
  check "tag: abbrev" ((← tag `Twice) == some "abbrev")

/-! ### Twins -/

/-! Outside the prefix `Tests.Fixture`: a library for the next check. -/

theorem Lib._proof_1 : 12 + 34 = 46 := rfl
theorem Lib.g.match_1 : 12 + 34 = 46 := rfl
theorem Lib._proof_2 : 12 + 35 = 47 := rfl
theorem Lib.written : 12 + 35 = 47 := rfl

run_meta do
  let p := { ← project with prefixes := [`Tests.Fixture] }
  let vs ← ofExcept (walk p [`Fixture.only_generated, `Fixture.also_written, `Fixture.same_as_injEq])
  let (_, _, twins) := hashesAndTwins p vs
  let names := twins.toList.map fun (v, t) => (v, t.name)
  check s!"twin: {names}" (names == [(`Fixture.also_written, `Tests.Lib.written)])
  check "same statement expected" <|
    sameType (← fixture `same_as_injEq) (← getConstInfo ``Prod.mk.injEq) &&
    sameType (← fixture `only_generated) (← getConstInfo `Tests.Lib._proof_1)

run_meta do
  let p ← project
  let (hashes, _, twins) :=
    hashesAndTwins p (← vertices [`same_as_add_comm, `hash_constant, `nested])
  let texts := twins.toList.map fun (v, t) => (v, t.text)
  check s!"twin: {texts}" <| texts.length == 2 &&
    texts.contains (`Fixture.same_as_add_comm, "Nat.add_comm") &&
    texts.contains (`Fixture.hash_constant, "Nat.add_zero")
  check "hash missing" (hashes.contains `Fixture.nested)

#guard ({ name := `a.b, module := `Mathlib.A } : Twin).text == "a.b"
#guard ({ name := `a.b, module := `TauCeti.A } : Twin).text == "TauCeti: a.b"
#guard Twin.better { name := `long.name, module := `Mathlib.A } { name := `a, module := `TauCeti.A }
#guard Twin.better { name := `a, module := `Belyi.A } { name := `a, module := `TauCeti.A }

-- A module that is read, not loaded: it can use the names of the project.
run_meta do
  let p := { ← project with prefixes := [`Tests.Fixture] }
  let (_, wanted, _) := hashesAndTwins p (← ofExcept (walk p [`Fixture.hash_base]))
  let fixture ← findOLean `Tests.Fixture
  let files : Array (Name × System.FilePath) :=
    #[(`Missing, "missing.olean"), (`Other.Fixture, fixture)]
  let (twins, failed) ← twinsInFiles p wanted {} files
  let texts := twins.toList.map fun (v, t) => (v, t.text)
  check s!"twin: {texts}" (texts == [(`Fixture.hash_base, "Other: Fixture.hash_base")])
  check "missing module not reported" (failed.map (·.1) == #[`Missing])

/-! ### Trees, in a short notation: `[name : type]` is a binder, `«…»` an atom -/

mutual
partial def nodeText : Node → String
  | .atom s => s!"«{s}»"
  | .conn t args => s!"{t}({", ".intercalate (args.map nodeText).toList})"
  | .quant t bs b => s!"{t}{String.join (bs.map binderText).toList}({nodeText b})"
  | .along t f b body =>
    let parts := String.join (f.parts.map fun (key, s) => s!" {key} «{s}»").toList
    let unshown := if f.unshown then " unshown" else ""
    s!"{t} {f.kind} «{f.text}»{parts}{unshown}{binderText b}({nodeText body})"
partial def binderText : Binder → String
  | .mk n _ ty bi cls _ p =>
    let p := match p with | some p => s!" = {nodeText p}" | none => ""
    let bi := if bi == "explicit" then "" else s!" {bi}"
    s!"[{n.getD "_"} : {ty} | {cls}{bi}{p}]"
end

def treeFor (n : Name) : MetaM Tree := do
  let e ← Emitter.new (← project)
  let ci ← fixture n
  e.at ci ((treeOf ci).run' {})

def treeText (n : Name) : MetaM String := do
  let t ← treeFor n
  let content := match t.content with
    | .empty => ""
    | .concl c => s!" ⊢ {nodeText c}"
    | .body c => s!" := {nodeText c}"
    | .set b c => s!" := set{binderText b}({nodeText c})"
    | .value s => s!" := {s}"
  return s!"{String.join (t.binders.map binderText).toList}{content}"

def tree (n : Name) (expected : String) : MetaM Unit := do
  let actual ← treeText n
  unless actual == expected do throwError "{n}\n  expected {expected}\n  actual   {actual}"

run_meta tree `connectives <|
  "[p : Prop | obj][q : Prop | obj][r : Prop | obj][s : List Nat | obj]" ++
  "[_ : p ∧ q ∧ r ∨ ¬p | prop = or(and(«p», «q», «r»), not(«p»))]" ++
  "[_ : p ↔ q | prop = iff(«p», «q»)][_ : ¬1 ∈ s | prop = «¬1 ∈ s»]" ++
  " ⊢ and(not(«1 = 2»), «1 ≠ 2»)"

run_meta tree `conclusion <|
  "[p : Prop | obj][q : Prop | obj]" ++
  "[h : (p → q) ∧ (p ↔ q) | prop = and(imp(«p», «q»), iff(«p», «q»))]" ++
  " ⊢ and(imp(«p», «q»), ex[n : Nat | obj](or(and(«n = 0», «p»), «n = 1»)))"

run_meta tree `nested <|
  "[f : Nat → Nat | fn]" ++
  "[h : ∀ (ε : Nat), ε > 0 → ∃ (δ : Nat), δ > 0 ∧ ∀ (x : Nat), x < δ → f x < ε | prop = " ++
  "all[ε : Nat | obj](imp(«ε > 0», ex[δ : Nat | obj](and(«δ > 0», " ++
  "all[x : Nat | obj](imp(«x < δ», «f x < ε»))))))]" ++
  " ⊢ ex[δ : Nat | obj](and(«δ > 0», all[x : Nat | obj](imp(«x < δ», «f x < 1»))))"

run_meta tree `dependent <|
  "[l : List Nat | obj][P : Nat → Prop | fn]" ++
  "[H : ∀ (x : Nat), x ∈ l → P x | prop = all[x : Nat | obj](imp(«x ∈ l», «P x»))]" ++
  "[i : Nat | obj][h : i < l.length | prop = «i < l.length»] ⊢ «P l[i]»"

run_meta tree `shadowed <|
  "[P : Nat → Prop | fn][Q : Nat → Prop | fn]" ++
  "[h : (∀ (n : Nat), P n) ∧ ∀ (n : Nat), Q n | prop = " ++
  "and(all[n : Nat | obj](«P n»), all[n : Nat | obj](«Q n»))]" ++
  "[n : Nat | obj] ⊢ and(«P n», ex[n_1 : Nat | obj](«Q n_1»))"

run_meta tree `in_atoms <|
  "[g : (Nat → Nat) → Nat | fn]" ++
  "[h : ∀ (x : Nat), (g fun (x_1 : Nat) ↦ x_1) = x | prop = " ++
  "all[x : Nat | obj](«(g fun (x_1 : Nat) ↦ x_1) = x»)]" ++
  "[k : (g fun (x : Nat) ↦ x) = 0 | prop = «(g fun (x : Nat) ↦ x) = 0»]" ++
  "[x : Nat | obj] ⊢ «(g fun (x_1 : Nat) ↦ x_1) = g fun (y : Nat) ↦ x»"

-- `ty` and `p` give the same names.
run_meta tree `nested_names <|
  "[P : Nat → Prop | fn]" ++
  "[h : ∀ (x : Nat), P x ∧ ∀ (x_1 : Nat), P x_1 ∧ ∀ (x_2 : Nat), P x_2 | prop = " ++
  "all[x : Nat | obj](and(«P x», all[x_1 : Nat | obj](and(«P x_1», all[x_2 : Nat | obj](«P x_2»)))))]" ++
  "[x : Nat | obj] ⊢ «P x»"

run_meta tree `hidden_binder <|
  "[F : Nat → (a : Nat) → Fin (a + 1) | fn] ⊢ «F 0 0 = F 0 0»"

run_meta tree `uniques <|
  "[P : Nat → Nat → Prop | fn]" ++
  "[h : ExistsUnique fun (x : Nat) ↦ ExistsUnique fun (y : Nat) ↦ P x y | prop = " ++
  "exu[x : Nat | obj](exu[y : Nat | obj](«P x y»))]" ++
  " ⊢ ex[x : Nat | obj][y : Nat | obj](«P x y»)"

run_meta tree `exists_proof <|
  "[p : Prop | obj][q : p → Prop | fn]" ++
  "[h : ∃ (h : p), q h | prop = ex[h : p | prop = «p»](«q h»)] ⊢ «p»"

run_meta tree `eta <|
  "[P : Nat → Prop | fn][h : Exists P | prop = ex[x : Nat | obj](«P x»)]" ++
  " ⊢ ex[x : Nat | obj](«P x»)"

run_meta tree `instances <|
  "[α : Type | sort implicit][_ : Nice α | prop inst = «Nice α»][_ : Pointed α | inst inst]" ++
  "[a : α | obj] ⊢ «a = Pointed.point»"

run_meta tree `firstHidden <|
  "[α : Type | sort implicit][_ : Pointed α | inst inst][inst : Inhabited α | inst inst]" ++
  "[f : Inhabited α → α → Nat | fn] := f inst Pointed.point"

run_meta tree `hidden_use <|
  "[l : List Nat | obj][i : Nat | obj]" ++
  "[_ : ∃ (x : i < l.length), l[i] = 0 | prop = " ++
  "ex[_ : i < l.length | prop = «i < l.length»](«l[i] = 0»)] ⊢ «i < l.length»"

run_meta tree `defaults "[n : Nat | obj][h : 0 < n | prop = «0 < n»] ⊢ «0 < n»"

run_meta tree `numerals <|
  " ⊢ and(«(0 : Int) ≠ (1 : Int)», «0 ≠ 1», all[x : Int | obj](imp(«x = 0», «x = 0»)))"

run_meta tree `powers <|
  "[n : Nat | obj][h : 0 < (1 / 2) ^ n | prop = «0 < (1 / 2) ^ n»]" ++
  "[q : (0 : Rat) < (1 / 2 : Rat) ^ (n + 1) | prop = «(0 : Rat) < (1 / 2 : Rat) ^ (n + 1)»]" ++
  "[r : ratio 2 ^ n = 1 | prop = «ratio 2 ^ n = 1»] ⊢ «True»"
run_meta tree `mixed " ⊢ «↑(1 : Nat) = (1 : Int)»"
run_meta tree `ratioOfTwo " ⊢ «ratio (2 : Rat) = ratio (2 : Rat)»"
run_meta tree `half_is_zero " := decide ((1 / 2 : Rat) = (0 : Rat))"
run_meta tree `aHalf " := 1 / 2"

run_meta tree `lets " ⊢ «have x := 2; x + x = 4»"

run_meta tree `unnamed <|
  "[P : Nat → Prop | fn][_ : ∃ (n : Nat), P n | prop = ex[n : Nat | obj](«P n»)]" ++
  "[_ : True | prop = «True»] ⊢ ex[n : Nat | obj](«P n»)"

/-! ### Signs -/

/-- `-`: the sign has no meaning. -/
def signs (n : Name) (expected : List (String × String)) : MetaM Unit := do
  let e ← Emitter.new (← project)
  let ci ← fixture n
  let line ← e.details { name := ci.name, ci, ext := false } 0 none
  let json ← ofExcept (Json.parse ("{\"n\":\"\"" ++ line ++ "}"))
  let tree ← ofExcept (json.getObjVal? "tree")
  let found := match tree.getObjVal? "signs" with
    | .ok (.obj signs) => signs.toList.map fun (s, c) => (s, (c.getStr?.toOption).getD "-")
    | _ => []
  unless found == expected do throwError "{n}\n  expected {expected}\n  actual   {found}"

run_meta signs `signBars <|
  [(" + ", "HAdd.hAdd"), (" = ", "Eq"), ("μ[", "Fixture.addTo"), ("‖", "Fixture.size")]
-- `∈` after the variable of `∃` keeps its usual meaning.
run_meta signs `signNested <|
  [(" < ", "LT.lt"), (" ∈ ", "Membership.mem"), (" ∧ ", "And"), ("∃ ", "Exists")]
-- `-` with one argument or two.
run_meta signs `signTwice [(" - ", "HSub.hSub"), (" = ", "Eq"), (" ∧ ", "And"), ("-", "Neg.neg")]
-- `Nat.cast` and `Fin.val`: no meaning rather than a wrong one.
run_meta signs `signCasts [(" = ", "Eq"), (" ∧ ", "And"), ("↑", "-")]
run_meta signs `signBrackets [(" = ", "Eq"), ("[", "-")]
run_meta signs `signLists [("[", "List.cons")]
-- The name of a variable holds a sign.
run_meta signs `signVariable [(" = ", "Eq"), ("«‖»", "-"), ("‖", "Fixture.size")]
run_meta signs `signValue [(" ∣ ", "Dvd.dvd"), ("!", "Bool.not")]
-- Lean prints the variable and the constant in the same way.
run_meta signs `signSameName [(" < ", "LT.lt"), ("double", "-")]
run_meta signs `signNone []
run_meta signs `signPair [("{ ", "Fixture.Pair.mk")]
run_meta signs `signForall [(" < ", "LT.lt"), (" ∈ ", "Membership.mem")]
-- ` // ` of the notation, and the one of `{x // p}`.
run_meta signs `signBar <|
  [(" // ", "-"), (" < ", "LT.lt"), (" = ", "Eq"), ("E[", "Fixture.apart"), ("{ ", "Subtype")]
run_meta signs `signHidden [(" = ", "Eq"), ("↑", "-")]
run_meta signs `ordered [(" < ", "LT.lt"), (" × ", "Prod")]
-- In `value` only.
run_meta signs `evens [(" * ", "HMul.hMul"), (" = ", "Eq"), ("∃ ", "Exists")]

#guard oneSpace " a\n   b  c " == " a b c "
#guard pieceOf `Norm.norm true "(‖" == ("‖", .sign `Norm.norm)
#guard pieceOf `Set.image false " '' " == (" '' ", .sign `Set.image)
#guard pieceOf `Real.sqrt true "√" == ("√", .sign `Real.sqrt)
#guard pieceOf `Real.sqrt true "Real.sqrt " == ("Real.sqrt ", .rest)
#guard pieceOf `Foo.mk false " :=\n" == (" :=\n", .rest)
#guard signsOf {(" | ", .sign `A), (" | ", .after `A)} == #[(" | ", some `A)]
#guard signsOf {(" | ", .sign `A), (" | ", .after `B)} == #[(" | ", none)]
#guard signsOf {(" ∈ ", .sign `A), (" ∈ ", .after none), (" ∈ ", .after `B)} == #[(" ∈ ", some `A)]
#guard signsOf {(" ∈ ", .sign `A), (" ∈ ", .other)} == #[(" ∈ ", none)]
-- Punctuation is not a shared name.
#guard signsOf {(" : ", .rest), (" : ", .other)} == #[]
#guard signsOf {("δ", .rest), ("(δ : ", .other), ("δ", .other)} == #[("δ", none)]

run_meta tree `Even "[n : Nat | obj] := ex[k : Nat | obj](«n = 2 * k»)"
run_meta tree `Odd "[n : Nat | obj] := not(«Even n»)"
run_meta tree `Weird "[a : Nat | obj] := «Even a»"
run_meta tree `Mixed <|
  "[a : Nat | obj][b : Nat | obj][c : Nat | obj]" ++
  " := imp(«a < b», all[k : Nat | obj](imp(«k < c», «Even k»)))"
run_meta tree `Below <|
  "[n : Nat | obj][a : Nat | obj]" ++
  " := «match a with | 0 => 0 < n | k.succ => k < n ∧ Below n k»"

run_meta tree `evens " := set[n : Nat | obj](ex[k : Nat | obj](«n = 2 * k»))"
run_meta tree `between <|
  "[a : Nat | obj][b : Nat | obj] := set[x : Nat | obj](and(«a < x», «x < b»))"
run_meta tree `ordered " := set[x : Nat × Nat | obj](«match x with | (a, b) => a < b»)"
run_meta tree `all_even "[_ : Nat | obj] := set[x : Nat | obj](«Even x»)"
run_meta tree `truths " := set[b : Bool | obj](«b = true»)"
run_meta tree `truthsOf <|
  "[s : Finset Bool | obj] := Finset.filter (fun (b : Bool) ↦ b = true) s"

run_meta tree `double "[n : Nat | obj] := n + n"
run_meta tree `Twice "[n : Nat | obj] := double n"
run_meta tree `addTo "[a : Nat | obj][b : Nat | obj] := a + b"
run_meta tree `unnamedArgs <|
  "[a_1 : Nat | obj][a_2 : Nat | obj]" ++
  " := ((fun (a f : Nat) ↦ f + a) ∘ fun (a : Nat) ↦ a + 1) a_1 a_2"
run_meta tree `fact "[a : Nat | obj] := match a with | 0 => 1 | n.succ => (n + 1) * fact n"
run_meta tree `halve "[n : Nat | obj] := if h : n < 2 then 0 else 1 + halve (n - 2)"
run_meta tree `nestedMatch <|
  "[a : Nat | obj][b : Nat | obj]" ++
  " := match a with | 0 => (match b with | 0 => 1 | n.succ => 2) | n.succ => n"
-- Only a proof is elided.
run_meta tree `boxed "[n : Nat | obj] := ⟨n, ⋯⟩"
run_meta tree `isProof ""
run_meta tree `Point ""
run_meta tree `Point.mk "[x : Nat | obj][y : Nat | obj][le : x ≤ y | prop = «x ≤ y»]"
run_meta tree `Pointed "[α : Type | sort]"

run_meta do
  let text (n : Nat) := shortValue (mkConst ``String) (mkStrLit (String.ofList (List.replicate n 'a')))
  check "value of 200 characters: absent" (((← text 198).map (·.text.length)) == some 200)
  check "value of 201 characters: present" (← text 199).isNone
  -- The proof is elided at every step limit, the rest is not.
  let some (.defnInfo d) := (← getEnv).find? `Fixture.boxed | throwError "no definition"
  let out ← withOptions (pp.maxSteps.set · 2) <| render d.value PrettyPrinter.Delaborator.delab 90
  check s!"step limit not reported: {out.text}" out.cut

run_meta tree `capture <|
  "[double : Nat | obj][h : double = 1 | prop = «double = 1»]" ++
  " ⊢ «Fixture.double double = 2»"

run_meta tree `steps "[x : Nat | obj] := do let a ← some x; let _ ← some 3; pure (a + 1)"
run_meta tree `nestedSteps <|
  "[x : Nat | obj] := do let a ← id (do let b ← some x; some (b + 1)); " ++
  "let c ← id (match a with | 0 => some 1 | n.succ => some n); " ++
  "match c with | 0 => none | n.succ => some n"
run_meta tree `stepsAsArgument "[x : Nat | obj] := «(do let a ← some x; some (a + 1)) = some x»"

/-! ### Standard numbers -/

/-- Name and number type of each binder, then the number type of the result. -/
def numbers (n : Name) : MetaM (List (String × String)) := do
  let t ← treeFor n
  return (t.allBinders.map fun (.mk name _ _ _ _ num _) => (name.getD "_", num.getD "-")) ++
    [("", t.num.getD "-")]

run_meta do
  let expect (n : Name) (l : List (String × String)) : MetaM Unit := do
    let actual ← numbers n
    check s!"numbers of {n}: {actual}" (actual == l)
  expect `Own.size [("_n", "-"), ("_x", "-"), ("_y", "-"), ("Int", "-"), ("_i", "-"), ("k", "nat"),
    ("_z", "int"), ("_q", "rat"), ("_f", "-"), ("", "rat")]
  expect `Own.three [("", "-")]
  expect `Own.four [("", "nat")]
  expect `Own.quantified [("k", "nat"), ("i", "int"), ("", "-")]
  expect `between [("a", "nat"), ("b", "nat"), ("x", "nat"), ("", "-")]
  let json := (← treeFor `Own.four).json
  check s!"JSON: {json}" (json == "{\"binders\":[],\"value\":\"4\",\"num\":\"nat\"}")

/-! ### Formulas that look alike -/

run_meta do
  let expect (n : Name) (l : Array String) : MetaM Unit := do
    let actual := (← treeFor n).alike
    check s!"alike in {n}: {actual}" (actual == l)
  expect `two_orders #["a ≤ b"]
  expect `two_sides #["max a b"]
  expect `two_sizes #["Big"]
  expect `family #["Big"]
  expect `TwoOrders.mk #["a ≤ b"]
  let json := (← treeFor `two_sizes).json
  check s!"JSON: {json}" (json.contains ",\"alike\":[\"Big\"],\"hidden\":[")
  for n in [`one_order, `one_order_nat, `one_order_implicit, `two_types, `same_family,
      `two_proofs, `two_facts, `two_bounds, `defaults, `nested, `nested_names,
      `hash_base, `hidden_binder, `hidden_use, `numerals,
      `shadowed, `main] do
    expect n #[]

/-! ### Finite and infinite sets -/

run_meta tree `finitePairs <|
  "[a : Nat | obj][s : Set Nat | obj]" ++
  " := and(fin[a_1 : Nat | obj][q : Rat | obj](and(«0 < a_1», «q = 1»)), «s.Finite»)"
run_meta tree `finiteTriples <|
  "[ε : Nat | obj] := not(fin[a : Nat | obj][b : Nat | obj][c : Nat | obj]" ++
  "(and(«0 < a», «a + b = c», «c < ε»)))"
run_meta tree `finiteFlat " := fin[a : Nat | obj][p : Nat × Int | obj](«a = p.fst»)"
run_meta tree `infiniteEvens " := inf[x : Nat | obj](«Even x»)"
run_meta tree `finiteBelow "[k : Nat | obj] := fin[n : Nat | obj](and(«n < k», «Even n»))"
run_meta tree `finiteOther <|
  "[y : Nat × Nat | obj] := fin[x : Nat | obj](«match y with | (a, b) => a < x ∧ x < b»)"
run_meta tree `finiteFirst " := fin[a : Nat | obj][_ : Nat | obj](«a < 2»)"

run_meta do
  for n in [`finiteNested, `finiteNested', `finiteCases, `finiteNamed, `finiteWhole,
      `finiteConst] do
    let actual ← treeText n
    check s!"{n}: {actual}" ((actual.splitOn " := «(Set.ofPred ").length == 2)
  let json := (← treeFor `finitePairs).json
  check s!"JSON: {json}" <| (json.splitOn <| "{\"t\":\"fin\",\"b\":[" ++
    "{\"n\":\"a_1\",\"ty\":\"Nat\",\"bi\":\"explicit\",\"cls\":\"obj\",\"num\":\"nat\"}," ++
    "{\"n\":\"q\",\"ty\":\"Rat\",\"bi\":\"explicit\",\"cls\":\"obj\",\"num\":\"rat\"}]").length == 2

-- Lean recognises a `match` by the start of its name.
def match_ordered (motive : Nat × Nat → Sort u) (x : Nat × Nat)
    (alt : (a b : Nat) → motive (a, b)) : motive x := alt x.1 x.2
/-- A `match` for Lean, with the components in the other order. No source gives one. -/
def match_swapped (motive : Nat × Nat → Sort u) (x : Nat × Nat)
    (alt : (a b : Nat) → motive (b, a)) : motive x := alt x.2 x.1

-- The opened condition is compared with the original one.
run_meta do
  let open? (matcher : Name) : MetaM (Option (Option Expr)) := do
    let info : Match.MatcherInfo := {
      numParams := 0, numDiscrs := 1, uElimPos? := some 0, discrInfos := #[{}], overlaps := {}
      altInfos := #[{ numFields := 2, numOverlaps := 0, hasUnitThunk := false }] }
    Match.addMatcherInfo matcher info
    let pair := mkApp2 (.const ``Prod [.zero, .zero]) (mkConst ``Nat) (mkConst ``Nat)
    let less := mkApp4 (mkConst ``LT.lt [.zero]) (mkConst ``Nat) (mkConst ``instLTNat)
      (.bvar 1) (.bvar 0)
    let alt := .lam `a (mkConst ``Nat) (.lam `b (mkConst ``Nat) less .default) .default
    let motive := .lam `x pair (.sort .zero) .default
    openTuple? pair <| .lam `x pair
      (mkApp3 (.const matcher [.succ .zero]) motive (.bvar 0) alt) .default
  check "components in the other order: opened" ((← open? ``match_swapped) matches some none)
  check "components in order: not opened" ((← open? ``match_ordered) matches some (some _))

/-! ### Filters -/

run_meta tree `largeNat <|
  "[k : Nat | obj] := evt top «Filter.atTop»[n : Nat | obj](and(«k < n», «Even n»))"
run_meta tree `largeInt " := frq top «Filter.atTop»[n : Int | obj](«0 < n»)"
run_meta tree `largeRat " := evt top «Filter.atTop»[q : Rat | obj](«0 < q»)"
run_meta tree `largeNested <|
  "[P : Nat → Nat → Nat → Prop | fn] := frq top «Filter.atTop»[T : Nat | obj](" ++
  "ex[d : Nat | obj](and(«d < T», frq top «Filter.atTop»[p : Nat | obj](«P T d p»))))"
run_meta tree `allButFew <|
  "[α : Type | sort implicit][P : α → Prop | fn] := and(" ++
  "evt cofinite «Filter.cofinite»[x : α | obj](imp(«P x», «P x»)), " ++
  "frq cofinite «Filter.cofinite»[x : α | obj](«P x»))"
run_meta tree `alongVariable <|
  "[l : Filter Nat | obj] := and(evt other «l»[n : Nat | obj](«0 < n»), " ++
  "not(«Filter.Frequently (fun (n : Nat) ↦ 0 < n) l»))"
run_meta tree `largeOther <|
  "[α : Type | sort implicit][_ : Preorder α | inst inst][a : α | obj] := and(" ++
  "evt other «Filter.atTop»[x : α | obj](«a ≤ x»), " ++
  "«Filter.Frequently (fun (x : α) ↦ a ≤ x) Filter.atTop»)"
run_meta tree `alongUnnamed "[a : Filter Nat | obj] := evt other «a»[x : Nat | obj](«Even x»)"
run_meta tree `alongNothing " := evt top «Filter.atTop»[_ : Nat | obj](«1 = 2»)"
run_meta tree `alongNumeral " := evt other «aboveRat 0»[q : Rat | obj](«q = q»)"
-- The order is not the one of the reader: the text names it.
run_meta tree `largeReversed <|
  " := and(evt other «@Filter.atTop Nat reversed»[x : Nat | obj](«Even x»), " ++
  "«Filter.Frequently Even Filter.atTop»)"
run_meta tree `largeLocal <|
  "[inst : Preorder Nat | inst inst]" ++
  " := evt other «@Filter.atTop Nat inst»[x : Nat | obj](«Even x»)"
run_meta tree `largeFound " := evt other «@Filter.atTop Nat found»[x : Nat | obj](«Even x»)"

-- Around a point. `∃ᶠ` stays an atom.
run_meta tree `nearPoint <|
  "[α : Type | sort implicit][_ : TopologicalSpace α | inst inst][f : Nat → α | fn]" ++
  "[P : α → Prop | fn] := and(evt near «nhds (f 0)» pt «f 0»[x : α | obj](«P x»), " ++
  "not(«Filter.Frequently P (nhds (f 1))»))"
run_meta tree `nearZero " := evt near «nhds 0» pt «0»[x : Nat | obj](«Even x»)"
run_meta tree `nearWithin <|
  "[s : Set Nat | obj][a : Nat | obj]" ++
  " := evt within «nhdsWithin a s» pt «a» set «s»[x : Nat | obj](«Even x»)"
run_meta tree `nearAbove <|
  "[a : Nat | obj] := evt above «nhdsWithin a (Set.Ioi a)» pt «a»[x : Nat | obj](«Even x»)"
run_meta tree `nearBelow <|
  "[α : Type | sort implicit][_ : TopologicalSpace α | inst inst][_ : Preorder α | inst inst]" ++
  "[a : α | obj][P : α → Prop | fn]" ++
  " := evt below «nhdsWithin a (Set.Iio a)» pt «a»[x : α | obj](«P x»)"
run_meta tree `nearExcept <|
  "[a : Nat | obj]" ++
  " := evt except «nhdsWithin a (Compl.compl {a})» pt «a»[x : Nat | obj](«Even x»)"
run_meta tree `nearOther <|
  "[a : Nat | obj][b : Nat | obj] := and(" ++
  "evt within «nhdsWithin a (Set.Ioi b)» pt «a» set «Set.Ioi b»[x : Nat | obj](«Even x»), " ++
  "evt within «nhdsWithin a (Set.Iio b)» pt «a» set «Set.Iio b»[x : Nat | obj](«Even x»), " ++
  "evt within «nhdsWithin a (Compl.compl {b})» pt «a» set «Compl.compl {b}»[x : Nat | obj](«Even x»))"
run_meta tree `nearReversed <|
  "[a : Nat | obj][b : Nat | obj] := and(evt within «nhdsWithin a (Set.Ioi a)» pt «a» " ++
  "set «@Set.Ioi Nat reversed a»[x : Nat | obj](«Even x»), " ++
  "evt within «nhdsWithin a (Set.Icc a b)» pt «a» " ++
  "set «@Set.Icc Nat reversed a b»[x : Nat | obj](«Even x»))"
run_meta tree `nearInterval <|
  "[a : Nat | obj][b : Nat | obj] := evt within «nhdsWithin a (Set.Icc a b)» pt «a» " ++
  "set «Set.Icc a b»[x : Nat | obj](«Even x»)"
run_meta tree `nearStrange <|
  "[a : Nat | obj][s : Set Nat | obj] := and(" ++
  "evt other «@nhds Nat everywhere a»[x : Nat | obj](«Even x»), " ++
  "evt other «@nhdsWithin Nat everywhere a s»[x : Nat | obj](«Even x»))"
-- The words would not show that Lean writes one text for two filters.
run_meta tree `two_topologies <|
  "[α : Type | sort implicit][i : TopologicalSpace α | inst][j : TopologicalSpace α | inst]" ++
  "[a : α | obj][P : α → Prop | fn]" ++
  "[h : Filter.Eventually P (nhds a) | prop = evt other «nhds a»[x : α | obj](«P x»)]" ++
  "[e : i = j | prop = «i = j»] ⊢ evt other «nhds a»[x : α | obj](«P x»)"

-- The words of `cofinite` stay: they hide nothing but the type, which `alike` tells.
run_meta tree `two_boxes <|
  "[h : Filter.Eventually (fun (x : Box) ↦ x = x) Filter.cofinite | " ++
  "prop = evt cofinite «Filter.cofinite»[x : Box | obj](«x = x»)]" ++
  "[k : Filter.Eventually (fun (x : Box) ↦ x = x) Filter.cofinite | " ++
  "prop = evt cofinite «Filter.cofinite»[x : Box | obj](«x = x»)] ⊢ «True»"

-- Almost every one, for a measure and nothing else.
run_meta tree `almost <|
  "[α : Type | sort implicit][μ : MeasureTheory.Measure α | obj][P : α → Prop | fn] := and(" ++
  "evt measure «MeasureTheory.ae μ» mu «μ»[x : α | obj](«P x»), " ++
  "not(«Filter.Frequently P (MeasureTheory.ae μ)»))"
run_meta tree `almostOuter <|
  "[μ : Outer | obj] := evt other «MeasureTheory.ae μ»[x : Nat | obj](«Even x»)"

-- The variable that the formulas do not show.
run_meta tree `silentTold <|
  "[c : Nat | obj] := evt top «Filter.atTop»[p : Nat | obj](" ++
  "all[_ : Odds p | prop inst = «Odds p»](«Ready c»))"
run_meta tree `silentExists <|
  " := frq top «Filter.atTop» unshown[p : Nat | obj](" ++
  "ex[_ : Odds p | prop = «Odds p»](«tick 0 = tick 1»))"
run_meta tree `silentType " := evt top «Filter.atTop» unshown[p : Nat | obj](«tick 0 = tick 1»)"
run_meta tree `silentUnnamed <|
  "[l : Filter Nat | obj] := evt other «l» unshown[x : Nat | obj](«Silent»)"
run_meta tree `silentOnce <|
  " := and(evt top «Filter.atTop» unshown[p : Nat | obj](«tick 0 = tick 1»), " ++
  "evt top «Filter.atTop»[x : Nat | obj](«Even x»))"
run_meta tree `silentNot <|
  "[c : Nat | obj] := evt top «Filter.atTop»[p : Nat | obj](imp(«Odds p», «0 < c»))"
run_meta tree `silentBeside <|
  " := evt top «Filter.atTop» unshown[p : Nat | obj](and(«Even p», «tick 0 = tick 1»))"
run_meta tree `silentElsewhere <|
  " := and(" ++
  "ex[p : Nat | obj][c : Nat | obj](and(«p < 3», all[_ : Odds p | prop inst = «Odds p»](«Ready c»))), " ++
  "evt top «Filter.atTop» unshown[p : Nat | obj](«tick 0 = tick 1»))"
run_meta tree `silentLonger <|
  " := evt top «Filter.atTop» unshown[p : Nat | obj](" ++
  "all[p_1 : Bool | obj](«Same p_1 (tick 0 = tick 1)»))"
run_meta tree `silentTagged <|
  " := evt top «Filter.atTop» unshown[p : Nat | obj](«Tagged (tick 0 = tick 1)»)"
run_meta tree `silentBox <|
  " := evt top «Filter.atTop» unshown[p : Nat | obj](all[x : Box | obj](«x = x»))"
run_meta tree `silentMute <|
  " := evt top «Filter.atTop» unshown[p : Nat | obj](all[x : Clock p | obj](«Mute»))"
run_meta tree `silentPart <|
  "[_ : (n : Nat) → TopologicalSpace (Clock n) | inst inst][s : (n : Nat) → Set (Clock n) | fn]" ++
  " := evt top «Filter.atTop» unshown[n : Nat | obj](" ++
  "evt within «nhdsWithin (tick 0) (s n)» pt «tick 0» set «s n»[x : Clock n | obj](«x = x»))"
run_meta tree `silentClass <|
  " := evt top «Filter.atTop» unshown[p : Nat | obj](imp(«Odds p», «Calm»))"
run_meta tree `silentNear <|
  "[α : Type | sort implicit][t : Nat → TopologicalSpace α | inst][a : α | obj][P : α → Prop | fn]" ++
  " := evt top «Filter.atTop» unshown[n : Nat | obj](" ++
  "evt near «nhds a» pt «a»[x : α | obj](«P x»))"
run_meta tree `silentBinder <|
  " := evt top «Filter.atTop»[p : Nat | obj](all[x : Clock p | obj](«x = tick 0»))"
run_meta tree `silentFar <|
  " := evt top «Filter.atTop»[p : Nat | obj](" ++
  "all[R : Clock p → Type | fn][x : Clock p | obj][h : R x | obj](«Heavy h»))"
run_meta tree `shownRange <|
  "[c : Nat | obj] := evt top «Filter.atTop»[n : Nat | obj](«c ∈ 0...n»)"
run_meta tree `shownNot " := evt cofinite «Filter.cofinite»[b : Bool | obj](«(!b) = true»)"
run_meta tree `shownPoint <|
  "[α : Type | sort implicit][_ : TopologicalSpace α | inst inst][f : Nat → α | fn]" ++
  "[P : α → Prop | fn] := evt top «Filter.atTop»[n : Nat | obj](" ++
  "evt near «nhds (f n)» pt «f n»[x : α | obj](«P x»))"
run_meta tree `shownFilter <|
  " := evt top «Filter.atTop»[n : Nat | obj](evt other «above n»[x : Nat | obj](«Even x»))"
run_meta tree `silentProof <|
  " := and(evt top «Filter.atTop»[p : Nat | obj](imp(«0 < p», «True»)), " ++
  "evt top «Filter.atTop»[p : Nat | obj](«⟨1, ⋯⟩.val = 1»))"

run_meta do
  let alike (n : Name) (l : Array String) : MetaM Unit := do
    let actual := (← treeFor n).alike
    check s!"alike in {n}: {actual}" (actual == l)
  alike `two_topologies #["nhds a"]
  -- The texts are not the same.
  for n in [`two_filters, `usual_filter] do alike n #[]
  for n in [`filters_on_two_types, `one_filter, `largeNested, `allButFew, `largeReversed] do
    alike n #[]
  -- `phrase_of_two_orders` in `crates/foldout-core/tests/translate_notes.rs` reads this one.
  let json := (← treeFor `usual_filter).json
  let along (at' filter : String) :=
    "{\"t\":\"evt\",\"at\":\"" ++ at' ++ "\",\"s\":\"" ++ filter ++ "\",\"b\":[{\"n\":\"x\"," ++
    "\"ty\":\"Nat\",\"bi\":\"explicit\",\"cls\":\"obj\",\"num\":\"nat\"}],\"a\":[" ++
    "{\"t\":\"atom\",\"s\":\"P x\"}]}"
  let hypothesis (name p : String) :=
    "{\"n\":\"" ++ name ++ "\",\"ty\":\"Filter.Eventually P Filter.atTop\",\"bi\":\"explicit\"," ++
    "\"cls\":\"prop\",\"p\":" ++ p ++ "}"
  check s!"JSON: {json}" <| json ==
    "{\"binders\":[{\"n\":\"i\",\"ty\":\"Preorder Nat\",\"bi\":\"explicit\",\"cls\":\"inst\"}," ++
    "{\"n\":\"P\",\"ty\":\"Nat → Prop\",\"bi\":\"explicit\",\"cls\":\"fn\"}," ++
    hypothesis "h" (along "other" "@Filter.atTop Nat i") ++ "," ++
    hypothesis "k" (along "top" "Filter.atTop") ++
    "],\"concl\":{\"t\":\"atom\",\"s\":\"True\"}}"
  let json := (← treeFor `nearWithin).json
  check s!"JSON: {json}" <| json.contains <|
    "{\"t\":\"evt\",\"at\":\"within\",\"s\":\"nhdsWithin a s\",\"pt\":\"a\",\"set\":\"s\",\"b\":["
  let json := (← treeFor `silentType).json
  check s!"JSON: {json}" <| json.contains "\"s\":\"Filter.atTop\",\"unshown\":true,\"b\":["
  let json := { ← treeFor `alongNothing with pieces := {} }.json
  check s!"JSON: {json}" <| json ==
    "{\"binders\":[],\"body\":{\"t\":\"evt\",\"at\":\"top\",\"s\":\"Filter.atTop\",\"b\":[" ++
    "{\"ty\":\"Nat\",\"bi\":\"explicit\",\"cls\":\"obj\",\"num\":\"nat\"}]," ++
    "\"a\":[{\"t\":\"atom\",\"s\":\"1 = 2\"}]}}"

/-! ### Operations that differ from those of school -/

/-- Value of the last keys of the tree, from `key` on, without `signs`. -/
def lastKeys (n : Name) (key : String) : MetaM String := do
  return match { ← treeFor n with pieces := {} }.json.splitOn s!",\"{key}\":" with
    | [_, rest] => (rest.dropEnd 1).toString
    | _ => ""

run_meta do
  let expect (n : Name) (l : String) : MetaM Unit := do
    let actual ← lastKeys n "ops"
    check s!"operations of {n}: {actual}" (actual == l)
  for n in [`subZero, `bareSub, `subUnder, `subInType, `subInResult, `subInSet, `subCount,
      `subInside, `longSub, `halve, `alongAbove] do
    expect n "[\"nat_sub\"]"
  for n in [`divZero, `halfNat] do expect n "[\"nat_div\"]"
  expect `bothNat "[\"nat_sub\",\"nat_div\"]"
  for n in [`wholeInt, `towardsZero] do expect n "[\"int_div\"]"
  for n in [`exactNumerals, `numerals, `subInt, `divRat, `subIn, `Finset.sizes, `subOdd,
      `subInProof, `subInProof', `subInMotive, `aHalf, `half_is_zero, `double, `fact,
      `Own.three, `Own.four, `Own.size] do
    expect n ""

-- A long body is in the `value` of a project declaration, and nowhere for an external leaf.
run_meta do
  let e ← Emitter.new (← project)
  let ci ← fixture `longSub
  let has (ext : Bool) (key : String) : MetaM Bool :=
    return ((← e.details { name := ci.name, ci, ext } 0 none).splitOn s!",\"{key}\":").length > 1
  check "long body: not printed" (← has false "value")
  check "long body: operations missing" (← has false "ops")
  check "long body of a leaf: printed" !(← has true "value")
  check "long body of a leaf: operations of a text that is not shown" !(← has true "ops")

/-! ### Hidden arguments -/

run_meta do
  let expect (n : Name) (l : List (String × String × String)) : MetaM Unit := do
    let actual ← lastKeys n "hidden"
    let entry := fun (f, n, v) => s!"\{\"f\":\"{f}\",\"n\":\"{n}\",\"v\":\"{v}\"}"
    let expected := if l.isEmpty then "" else s!"[{",".intercalate (l.map entry)}]"
    check s!"hidden in {n}: {actual}" (actual == expected)
  expect `closeTwo [("Close", "flavor", "Flavor.dyadic")]
  expect `silentTold [("Ready", "n", "p")]
  expect `silentTagged [("Tagged", "k", "true")]
  expect `closeThree [("Close", "flavor", "Flavor.residue 3")]
  expect `HostTwo [("Host", "flavor", "Flavor.dyadic")]
  expect `hostOne [("Host", "flavor", "f")]
  expect `closeAll [("Close", "flavor", "Flavor.dyadic"), ("Close", "flavor", "Flavor.residue 5")]
  expect `closeUnder [("Close", "flavor", "Flavor.residue m")]
  expect `shiftOne [("Shift", "f", "fun (n : Nat) ↦ n + 1")]
  expect `positiveThree [("Positive", "n", "Nat.succ 2")]
  expect `family [("Big", "n", "0")]
  expect `two_sizes [("Big", "n", "n"), ("Big", "n", "m")]
  expect `twoUnnamed [("OneOfTwo", "n", "a")]
  check "a hidden value names no binder" <|
    (← treeText `twoUnnamed) == "[a : Nat | obj][a_1 : Nat | obj] := «OneOfTwo a_1»"
  expect `sameVec [("zeroVec", "k", "n")]
  expect `branchVec [("zeroVec", "k", "n")]
  expect `misread [("mark", "n", "k")]
  expect `alongMultiples [("multiples", "k", "3")]
  for n in [`closeSelf, `decideNot, `acts, `anonymous, `recursors, `knownVec, `lowest, `Close,
      `Host, `modulus, `positiveKnown, `lowOf, `within, `kinds, `same_family, `one_order_implicit,
      `two_orders, `dependent, `hidden_use, `nested, `boxed, `main, `largeNested, `allButFew,
      `alongVariable, `largeReversed] do
    expect n []

/-! ### Printing -/

run_meta do
  let e ← Emitter.new (← project)
  let value (n : Name) : MetaM (Option String) := do
    let ci@(.defnInfo d) ← fixture n | throwError "not a definition"
    return (← e.at ci (valueOf d)).map (·.text)
  check "value: arguments of the signature repeated" ((← value `addTo) == "fun (b : Nat) ↦ a + b")
  check "value: body" ((← value `Even) == "∃ (k : Nat), n = 2 * k")
  check "value: structural recursion" <| (← value `fact) ==
    "fun (x : Nat) ↦\n  match x with\n  | 0 => 1\n  | n.succ => (n + 1) * fact n"
  check "value: well-founded recursion" <|
    (← value `halve) == "if h : n < 2 then 0 else 1 + halve (n - 2)"
  let ci ← fixture `hidden_use
  let sig ← e.at ci (return ((← signatureOf ci).map (·.text)).getD "")
  check s!"signature: {sig}" <| sig ==
    "Fixture.hidden_use (l : List Nat) (i : Nat) :\n  (∃ (x : i < l.length), l[i] = 0) → i < l.length"

#guard oneLine "a\n    b\nc" == "a b c"
#guard mentions "f h.left" "h"
#guard !mentions "fh + h' + a.h" "h"
#guard mentions "∫ x in 0..h, f x" "h"
#guard mentions "c ∈ 0...h" "h"
#guard mentions "(!h) = true" "h"
#guard !mentions "a.get!h + h_1" "h"

/-! ### Command line -/

#guard parseName "_private.A.B.0.foo" == .str (.num `_private.A.B 0) "foo"
#guard parseName "Nat.add_comm" == ``Nat.add_comm
#guard (parseArgs ["--import"] {}).toOption.isNone
#guard (parseArgs ["--root", "--out", "x"] {}).toOption.isNone
#guard (parseArgs ["--unknown"] {}).toOption.isNone

end Tests
