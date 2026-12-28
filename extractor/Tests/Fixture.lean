/-! A small proof project. Input of `Tests` and of the end-to-end run in the README. -/

set_option linter.unusedVariables false

/-! Stand-ins for Mathlib's definitions: the extractor matches them by name. -/

def ExistsUnique {α : Sort u} (p : α → Prop) : Prop := ∃ x, p x ∧ ∀ y, p y → y = x
def Set (α : Type u) : Type u := α → Prop
def Set.ofPred {α : Type u} (p : α → Prop) : Set α := p
def Set.Finite {α : Type u} (s : Set α) : Prop := ∃ l : List α, ∀ x, s x → x ∈ l
def Set.Infinite {α : Type u} (s : Set α) : Prop := ¬ s.Finite
def Finset (α : Type u) : Type u := List α
def Finset.univ {α : Type} [Inhabited α] : Finset α := [default]
def Finset.filter {α : Type u} (p : α → Prop) [DecidablePred p] (s : Finset α) : Finset α :=
  List.filter p s
class Preorder (α : Type u) extends LE α
def Filter (α : Type u) : Type u := (α → Prop) → Prop
protected def Filter.Eventually {α : Type u} (p : α → Prop) (f : Filter α) : Prop := f p
protected def Filter.Frequently {α : Type u} (p : α → Prop) (f : Filter α) : Prop :=
  ¬ f.Eventually fun x => ¬ p x
def Filter.atTop {α : Type u} [Preorder α] : Filter α := fun s => ∃ a, ∀ b, a ≤ b → s b
def Filter.cofinite {α : Type u} : Filter α := fun s => Set.Finite fun x => ¬ s x
def Set.Ioi {α : Type u} [Preorder α] (a : α) : Set α := fun x => ¬ x ≤ a
def Set.Iio {α : Type u} [Preorder α] (a : α) : Set α := fun x => ¬ a ≤ x
def Set.Icc {α : Type u} [Preorder α] (a b : α) : Set α := fun x => a ≤ x ∧ x ≤ b
class Compl (α : Type u) where
  compl : α → α
instance Set.instCompl {α : Type u} : Compl (Set α) := ⟨fun s x => ¬ s x⟩
instance Set.instSingletonSet {α : Type u} : Singleton α (Set α) := ⟨fun a x => x = a⟩
class TopologicalSpace (α : Type u) where
  near : α → Filter α
def nhds {α : Type u} [TopologicalSpace α] (a : α) : Filter α := TopologicalSpace.near a
def nhdsWithin {α : Type u} [TopologicalSpace α] (a : α) (s : Set α) : Filter α :=
  fun p => nhds a fun x => s x → p x
instance instTopologicalSpaceNat : TopologicalSpace Nat := ⟨fun a s => s a⟩
structure MeasureTheory.Measure (α : Type u) where
  null : Set α → Prop
class MeasureTheory.Sized (F : Type u) (α : outParam (Type v)) where
  null : F → Set α → Prop
class MeasureTheory.Regular (F : Type u) (α : Type v) [Sized F α] : Prop
instance {α : Type u} : MeasureTheory.Sized (MeasureTheory.Measure α) α := ⟨fun μ => μ.null⟩
instance {α : Type u} : MeasureTheory.Regular (MeasureTheory.Measure α) α := ⟨⟩
/-- As in Mathlib, `μ` is not always a measure. -/
def MeasureTheory.ae {α : Type v} {F : Type u} [Sized F α] [Regular F α] (μ : F) : Filter α :=
  fun p => Sized.null μ fun x => ¬ p x

/-- At the root, but not the real numbers of Mathlib. -/
inductive Real where
  | only

namespace Fixture

/-! Same statement as a library theorem. -/

theorem same_as_add_comm : ∀ (x y : Nat), x + y = y + x := Nat.add_comm

/-- The library has it under a name made by `structure` only: `Prod.mk.injEq`. -/
theorem same_as_injEq {α : Type u} {β : Type v} (a : α) (b : β) (c : α) (d : β) :
    ((a, b) = (c, d)) = (a = c ∧ b = d) := Prod.mk.injEq a b c d

/-- `Tests.lean` declares it twice, under generated names. -/
theorem only_generated : 12 + 34 = 46 := rfl
/-- Same, with an ordinary name too. -/
theorem also_written : 12 + 35 = 47 := rfl

/-! Pairs for the hash. -/

theorem hash_base {α : Type u} {β : Type v} (f : α → β) (h : ∀ a b, f a = f b → a = b) :
    ∀ a, f a = f a := fun _ => rfl
theorem hash_renamed {X : Type a} {Y : Type b} (g : X → Y) (inj : ∀ x y, g x = g y → x = y) :
    ∀ z, g z = g z := fun _ => rfl
theorem hash_kinds (α : Type u) {β : Type v} ⦃f : α → β⦄ (h : ∀ {a b}, f a = f b → a = b) :
    ∀ a, f a = f a := fun _ => rfl
theorem hash_universes.{v, u} {α : Type u} {β : Type v} (f : α → β)
    (h : ∀ a b, f a = f b → a = b) : ∀ a, f a = f a := fun _ => rfl
theorem hash_constant (n : Nat) : n + 0 = n := rfl
theorem hash_constant' (n : Nat) : n - 0 = n := rfl
theorem hash_literal (n : Nat) (h : n = 1) : n = 1 := h
theorem hash_literal' (n : Nat) (h : n = 2) : n = 2 := h
theorem hash_nat (n : Nat) (h : n = 1) : n = 1 := h
theorem hash_int (n : Int) (h : n = 1) : n = 1 := h
theorem hash_order (a b : Nat) (h : a = b) : a = b := h
theorem hash_order' (a b : Nat) (h : b = a) : b = a := h

/-! Trees. -/

theorem connectives (p q r : Prop) (s : List Nat) :
    (p ∧ q ∧ r ∨ ¬ p) → (p ↔ q) → 1 ∉ s → ¬ (1 = 2) ∧ 1 ≠ 2 := by
  intros; decide

theorem conclusion (p q : Prop) (h : (p → q) ∧ (p ↔ q)) : (p → q) ∧ ∃ n : Nat, n = 0 ∧ p ∨ n = 1 :=
  ⟨h.1, 1, .inr rfl⟩

/-- `ε`, `δ`: nested quantifiers. -/
theorem nested (f : Nat → Nat) (h : ∀ ε > 0, ∃ δ > 0, ∀ x, x < δ → f x < ε) :
    ∃ δ > 0, ∀ x, x < δ → f x < 1 := h 1 Nat.one_pos

/-- The conclusion depends on the hypothesis `h`. -/
theorem dependent (l : List Nat) (P : Nat → Prop) (H : ∀ x ∈ l, P x) :
    ∀ i, ∀ h : i < l.length, P (l[i]'h) := fun _ _ => H _ (List.getElem_mem _)

/-- One name, four binders. Only the last one is under another `n`. -/
theorem shadowed (P Q : Nat → Prop) (h : (∀ n, P n) ∧ ∀ n, Q n) (n : Nat) : P n ∧ ∃ n, Q n :=
  ⟨h.1 n, n, h.2 n⟩

/-- Binders printed inside an atom: `fun x` under another `x`, then beside it. -/
theorem in_atoms (g : (Nat → Nat) → Nat) (h : ∀ x, g (fun x => x) = x) (k : g (fun x => x) = 0)
    (x : Nat) : g (fun x => x) = g (fun y => x) :=
  absurd ((h 0).symm.trans (h 1)) (by decide)

/-- Three binders `x`, one inside the other. -/
theorem nested_names (P : Nat → Prop) (h : ∀ x, P x ∧ ∀ x, P x ∧ ∀ x, P x) : ∀ x, P x :=
  fun x => (h x).1

/-- The binder of the first arrow is `a` for Lean, and is not printed: the written `a` stays. -/
theorem hidden_binder (F : Nat → (a : Nat) → Fin (a + 1)) : F 0 0 = F 0 0 := rfl

/-- `∃!` is not merged: `∃! x, ∃! y, p` differs from `∃! (x, y), p`. -/
theorem uniques (P : Nat → Nat → Prop) (h : ExistsUnique fun x => ExistsUnique fun y => P x y) : ∃ x y, P x y :=
  let ⟨x, ⟨y, hy, _⟩, _⟩ := h; ⟨x, y, hy⟩

/-- A proof as domain of `∃`. -/
theorem exists_proof (p : Prop) (q : p → Prop) (h : ∃ h : p, q h) : p := h.1

/-- Predicates that are not a `fun`. -/
theorem eta (P : Nat → Prop) (h : Exists P) : Exists P := h

class Nice (α : Type) : Prop where
  nice : ∀ a b : α, a = b

class Pointed (α : Type) where
  point : α

theorem instances {α : Type} [Nice α] [Pointed α] : ∀ a : α, a = Pointed.point :=
  fun a => Nice.nice a _

/-- Proof as an argument, hidden by the printer: `h` has no name left to show. -/
theorem hidden_use (l : List Nat) : ∀ i, (∃ _ : i < l.length, l[i] = 0) → i < l.length :=
  fun _ ⟨h, _⟩ => h

/-- The two instances have no name. Only the second one is printed: it is `inst`, not `inst_1`. -/
def firstHidden {α : Type} [Pointed α] [Inhabited α] (f : Inhabited α → α → Nat) : Nat :=
  f ‹Inhabited α› Pointed.point

theorem defaults (n : Nat := 3) (h : 0 < n := by decide) : 0 < n := h

/-- A lone numeral shows its type, unless it is a natural number. -/
theorem numerals : (0 : Int) ≠ 1 ∧ 0 ≠ 1 ∧ ∀ x : Int, x = 0 → x = 0 := by
  refine ⟨by decide, by decide, fun _ h => h⟩

def ratio (q : Rat) : Rat := q / 2
/-- The only variable is a natural number. The type of `ratio` tells about the numerals of `r`,
nothing tells about those of `q`. -/
theorem powers (n : Nat) (h : 0 < (1 / 2) ^ n) (q : 0 < (1 / 2 : Rat) ^ (n + 1))
    (r : ratio 2 ^ n = 1) : True := trivial
theorem ratioOfTwo : ratio 2 = ratio 2 := rfl
theorem mixed : ((1 : Nat) : Int) = 1 := rfl
def half_is_zero : Bool := (1 / 2 : Rat) = 0
def aHalf : Rat := 1 / 2

theorem lets : let x := 2; x + x = 4 := rfl

/-- `Prop` hypotheses without a name, of which one is used. -/
theorem unnamed (P : Nat → Prop) : (∃ n, P n) → True → ∃ n, P n := fun h _ => h

/-! Formulas with the same text. In the first group they stand for different terms. -/

theorem two_orders {α : Type} (i j : LE α) (h : ∀ a b, i.le a b) (e : i = j) :
    ∀ a b, j.le a b := e ▸ h
theorem two_sides {α : Type} (i j : Max α) (e : i = j) (a b : α) : i.max a b = j.max a b := e ▸ rfl
def Big {n : Nat} : Prop := 3 < n
theorem two_sizes (n m : Nat) (h : Big (n := n)) (e : n = m) : Big (n := m) := e ▸ h
theorem family (h : ∀ n, Big (n := n)) : Big (n := 0) := h 0
structure TwoOrders (α : Type) (i j : LE α) where
  mono : ∀ a b, i.le a b → j.le a b

class Left (α : Type) extends LE α
class Right (α : Type) extends LE α
class Both (α : Type) extends Left α, Right α
instance : Left Nat := { le := Nat.le }

/-- Two routes to one instance. -/
theorem one_order {α : Type} [Both α] (a b : α) (h : Both.toLeft.toLE.le a b) :
    Both.toRight.toLE.le a b := h
theorem one_order_nat (h : (inferInstance : Left Nat).toLE.le 1 2) : 1 ≤ 2 := h
instance usual : LE Nat := instLENat
def Small {i : LE Nat} : Prop := i.le 0 1
/-- An instance as an ordinary implicit argument. -/
theorem one_order_implicit (h : Small (i := usual)) : Small (i := instLENat) := h
/-- The types of `n` are printed. The two `m` are one variable for the reader. -/
theorem two_types (h : ∀ n : Nat, n = n) (k : ∃ m : Nat, m = 0) : (∀ n : Int, n = n) ∧ ∃ m, m = 0 :=
  ⟨fun _ => rfl, k⟩

/-- `n` and `m` are bound, and hidden: one name is as good as the other. -/
theorem same_family (h : ∀ n, Big (n := n)) : ∀ m, Big (n := m) := h
/-- Two proofs of `a ∨ b`. -/
theorem two_proofs (a b : Prop) (q : a ∨ b → Prop) (l : ∀ h : a, q (.inl h))
    (r : ∀ h : b, q (.inr h)) : True := trivial
/-- Proofs of two facts, printed as `⋯`. -/
theorem two_facts (a b : Prop) (r : {p q : Prop} → p → q → Prop) (h : a) (k : b)
    (l : r (And.intro h h) (And.intro k k)) : True := trivial
/-- `m` is hidden in the formula, the type of `x` shows it. -/
theorem two_bounds (n : Nat) (h : ∀ m, ∀ x : Fin (m + 1), 0 ≤ x) : ∀ x : Fin (n + 1), 0 ≤ x := h n

/-! Definitions. -/

def Even (n : Nat) : Prop := ∃ k, n = 2 * k
def Odd : Nat → Prop := fun n => ¬ Even n
def Weird : Nat → Prop := Even
def Mixed (a : Nat) : Nat → Nat → Prop := fun b c => a < b → ∀ k, k < c → Even k
def double (n : Nat) : Nat := n + n
abbrev Twice := double
def addTo (a : Nat) : Nat → Nat := fun b => a + b

/-- The variable hides the constant `Fixture.double`. -/
theorem capture (double : Nat) (h : double = 1) : Fixture.double double = 2 := by subst h; rfl

/-- Two arguments without a name: Lean calls them `a`, a name written in the value. -/
def unnamedArgs : Nat → Nat → Nat := (fun a f => f + a) ∘ fun a => a + 1

def evens : Set Nat := Set.ofPred fun n => ∃ k, n = 2 * k
def between (a b : Nat) : Set Nat := Set.ofPred fun x : Nat => a < x ∧ x < b
def ordered : Set (Nat × Nat) := Set.ofPred fun | (a, b) => a < b
def all_even : Nat → Set Nat := fun _ => Set.ofPred Even
def truths : Finset Bool := Finset.filter (fun b => b = true) Finset.univ
def truthsOf (s : Finset Bool) : Finset Bool := Finset.filter (fun b => b = true) s

set_option linter.defProp false in
def isProof : 1 + 1 = 2 := rfl

/-- `boxed._proof_1` holds the proof. -/
def boxed (n : Nat) : { m : Nat // n < m + 1 } := ⟨n, Nat.lt_succ_of_le (Nat.le_refl n)⟩
/-- Uses the helper of `boxed`, not `boxed`. -/
theorem uses_helper : 3 < 3 + 1 := boxed._proof_1 3

/-! Recursive definitions: structural, well-founded, with values in `Prop`. -/

def fact : Nat → Nat
  | 0 => 1
  | n + 1 => (n + 1) * fact n
def halve (n : Nat) : Nat := if h : n < 2 then 0 else 1 + halve (n - 2)
def Below (n : Nat) : Nat → Prop
  | 0 => 0 < n
  | k + 1 => k < n ∧ Below n k

/-- A `match` inside an alternative that is not the last one. -/
def nestedMatch (a b : Nat) : Nat :=
  match a with
  | 0 => match b with
    | 0 => 1
    | _ + 1 => 2
  | n + 1 => n

def steps (x : Nat) : Option Nat := do
  let a ← some x
  let _b ← some 3
  pure (a + 1)
/-- A `do` and a `match` inside a step, then a `match` as the last step. -/
def nestedSteps (x : Nat) : Option Nat := do
  let a ← id do let b ← some x; some (b + 1)
  let c ← id (α := Option Nat) (match a with | 0 => some 1 | n + 1 => some n)
  match c with
  | 0 => none
  | n + 1 => some n
def stepsAsArgument (x : Nat) : Prop := (do let a ← some x; some (a + 1)) = some x

/-! Types with the name or the notation of a standard number type. -/

namespace Own
inductive Nat where
  | zero
notation "ℝ" => Fin 1
def three : Nat := .zero
def four : _root_.Nat := 4
def size (_n : Nat) (_x : Real) (_y : ℝ) (Int : Type) (_i : Int) (k : _root_.Nat) (_z : _root_.Int)
    (_q : Rat) (_f : _root_.Nat → _root_.Nat) : Rat := k
theorem quantified (k : _root_.Nat) : ∃ i : _root_.Int, i = k := ⟨k, rfl⟩
end Own

/-! Finite and infinite sets. -/

def finitePairs (a : Nat) (s : Set Nat) : Prop :=
  (Set.ofPred fun x : Nat × Rat => match x with | (a, q) => 0 < a ∧ q = 1).Finite ∧ s.Finite
def finiteTriples (ε : Nat) : Prop :=
  ¬ (Set.ofPred fun | ((a, b, c) : Nat × Nat × Nat) => 0 < a ∧ a + b = c ∧ c < ε).Finite
/-- The last component is a pair. -/
def finiteFlat : Prop :=
  (Set.ofPred fun x : Nat × Nat × Int => match x with | (a, p) => a = p.1).Finite
def infiniteEvens : Prop := (Set.ofPred Even).Infinite
def finiteBelow (k : Nat) : Prop := (Set.ofPred fun n : Nat => n < k ∧ Even n).Finite
/-- The second component has no name. -/
def finiteFirst : Prop := (Set.ofPred fun x : Nat × Nat => match x with | (a, _) => a < 2).Finite
/-- The pattern is not on the element. -/
def finiteOther (y : Nat × Nat) : Prop :=
  (Set.ofPred fun x : Nat => match y with | (a, b) => a < x ∧ x < b).Finite

/-! Same, with a pattern that is not a plain tuple of variables. -/

def finiteNested : Prop :=
  (Set.ofPred fun x : (Nat × Nat) × Nat => match x with | ((a, b), c) => a + b = c).Finite
def finiteNested' : Prop :=
  (Set.ofPred fun x : (Nat × Nat) × Nat × Nat => match x with | ((a, b), c) => (a, b) = c).Finite
def finiteCases : Prop :=
  (Set.ofPred fun x : Nat => match x with | 0 => True | n + 1 => n < 3).Finite
def finiteNamed : Prop :=
  (Set.ofPred fun x : Nat × Nat => match x with | p@(a, b) => a < b ∧ p = (1, 2)).Finite
/-- `x` is still there beside its components. -/
def finiteWhole : Prop :=
  (Set.ofPred fun x : Nat × Nat => match x with | (a, b) => a < b ∧ x = (1, 2)).Finite
/-- `x` is there, and a computation removes it. -/
def finiteConst : Prop :=
  (Set.ofPred fun x : Nat × Nat => match x with | (a, b) => Function.const _ (a < b) x).Finite

/-! Filters. -/

instance standard : Preorder Nat := { le := Nat.le }
instance : Preorder Int := {}
instance : Preorder Rat := {}

def largeNat (k : Nat) : Prop := Filter.Eventually (fun n => k < n ∧ Even n) Filter.atTop
def largeInt : Prop := Filter.Frequently (fun n : Int => 0 < n) Filter.atTop
def largeRat : Prop := Filter.Eventually (fun q : Rat => 0 < q) Filter.atTop
def largeNested (P : Nat → Nat → Nat → Prop) : Prop :=
  Filter.Frequently (fun T => ∃ d, d < T ∧ Filter.Frequently (fun p => P T d p) Filter.atTop)
    Filter.atTop
def allButFew {α : Type} (P : α → Prop) : Prop :=
  Filter.Eventually (fun x => P x → P x) Filter.cofinite ∧ Filter.Frequently P Filter.cofinite
/-- `∃ᶠ` along any filter has no plain meaning. -/
def alongVariable (l : Filter Nat) : Prop :=
  Filter.Eventually (fun n => 0 < n) l ∧ ¬ Filter.Frequently (fun n => 0 < n) l
def largeOther {α : Type} [Preorder α] (a : α) : Prop :=
  Filter.Eventually (fun x => a ≤ x) Filter.atTop ∧ Filter.Frequently (fun x => a ≤ x) Filter.atTop
/-- Neither the predicate nor the argument has a name. Only the filter names the argument. -/
def alongUnnamed : Filter Nat → Prop := Filter.Eventually Even
/-- The variable is not used. -/
def alongNothing : Prop := Filter.Eventually (fun _ : Nat => 1 = 2) Filter.atTop

@[instance_reducible]
def reversed : Preorder Nat := { le := fun a b => b ≤ a }
def largeReversed : Prop :=
  Filter.Eventually Even (@Filter.atTop Nat reversed) ∧
    Filter.Frequently Even (@Filter.atTop Nat reversed)
/-- The order is an argument, and Lean finds it first. -/
def largeLocal [Preorder Nat] : Prop := Filter.Eventually Even Filter.atTop

/-- Two filters on one type, with one text. -/
theorem two_filters (i j : Preorder Nat) (P : Nat → Prop) (h : (@Filter.atTop Nat i).Eventually P)
    (e : i = j) : (@Filter.atTop Nat j).Eventually P := e ▸ h
theorem usual_filter (i : Preorder Nat) (P : Nat → Prop) (h : (@Filter.atTop Nat i).Eventually P)
    (k : (@Filter.atTop Nat standard).Eventually P) : True := trivial
/-- One text, two types: the binders show them. -/
theorem filters_on_two_types (α : Type) [Preorder α]
    (h : Filter.atTop.Eventually fun n : Nat => n = n)
    (k : Filter.atTop.Eventually fun x : α => x = x) : True := trivial
theorem one_filter (h : ∀ (α : Type) [Preorder α], Filter.atTop.Eventually fun x : α => x = x) :
    ∀ (α : Type) [Preorder α], Filter.atTop.Eventually fun y : α => y = y := h

def multiples {k : Nat} : Filter Nat := fun s => ∀ n, s (k * n)
def alongMultiples : Prop := Filter.Eventually Even (multiples (k := 3))
def above (k : Nat) : Filter Nat := fun s => ∀ n, k < n → s n
def alongAbove (k : Nat) : Prop := Filter.Eventually Even (above (k - 1))
def aboveRat (_ : Rat) : Filter Rat := fun s => ∀ q, s q
/-- The type of the variable settles the one of the numeral. -/
def alongNumeral : Prop := Filter.Eventually (fun q => q = q) (aboveRat 0)

/-! Filters around a point. -/

def nearPoint {α : Type} [TopologicalSpace α] (f : Nat → α) (P : α → Prop) : Prop :=
  Filter.Eventually P (nhds (f 0)) ∧ ¬ Filter.Frequently P (nhds (f 1))
def nearZero : Prop := Filter.Eventually Even (nhds 0)
def nearWithin (s : Set Nat) (a : Nat) : Prop := Filter.Eventually Even (nhdsWithin a s)
def nearAbove (a : Nat) : Prop := Filter.Eventually Even (nhdsWithin a (Set.Ioi a))
def nearBelow {α : Type} [TopologicalSpace α] [Preorder α] (a : α) (P : α → Prop) : Prop :=
  Filter.Eventually P (nhdsWithin a (Set.Iio a))
def nearExcept (a : Nat) : Prop := Filter.Eventually Even (nhdsWithin a (Compl.compl {a}))
/-- The bound is not the point. -/
def nearOther (a b : Nat) : Prop :=
  Filter.Eventually Even (nhdsWithin a (Set.Ioi b)) ∧
    Filter.Eventually Even (nhdsWithin a (Set.Iio b)) ∧
    Filter.Eventually Even (nhdsWithin a (Compl.compl {b}))
/-- "Greater" and "close" have another meaning here. -/
def nearReversed (a b : Nat) : Prop :=
  Filter.Eventually Even (nhdsWithin a (@Set.Ioi Nat reversed a)) ∧
    Filter.Eventually Even (nhdsWithin a (@Set.Icc Nat reversed a b))
def nearInterval (a b : Nat) : Prop := Filter.Eventually Even (nhdsWithin a (Set.Icc a b))
@[instance_reducible]
def everywhere : TopologicalSpace Nat := ⟨fun _ s => ∀ x, s x⟩
def nearStrange (a : Nat) (s : Set Nat) : Prop :=
  Filter.Eventually Even (@nhds Nat everywhere a) ∧
    Filter.Eventually Even (@nhdsWithin Nat everywhere a s)
/-- Two topologies on one type, with one text. -/
theorem two_topologies {α : Type} (i j : TopologicalSpace α) (a : α) (P : α → Prop)
    (h : (@nhds α i a).Eventually P) (e : i = j) : (@nhds α j a).Eventually P := e ▸ h

def Box {_ : Nat} : Type := Nat
/-- Two types with one text. -/
theorem two_boxes (h : Filter.cofinite.Eventually fun x : @Box 1 => x = x)
    (k : Filter.cofinite.Eventually fun x : @Box 2 => x = x) : True := trivial

structure Outer where
instance : MeasureTheory.Sized Outer Nat := ⟨fun _ s => ∀ n, ¬ s n⟩
instance : MeasureTheory.Regular Outer Nat := ⟨⟩
def almost {α : Type} (μ : MeasureTheory.Measure α) (P : α → Prop) : Prop :=
  Filter.Eventually P (MeasureTheory.ae μ) ∧ ¬ Filter.Frequently P (MeasureTheory.ae μ)
def almostOuter (μ : Outer) : Prop := Filter.Eventually Even (MeasureTheory.ae μ)

/-! The variable of a filter disappears from the text. -/

/-- As `Fact` in Mathlib. -/
class Odds (n : Nat) : Prop where
  out : ¬ Even n
def Clock (_ : Nat) : Type := Nat
def tick {n : Nat} (_ : Nat) : Clock n := (0 : Nat)
def Heavy {n : Nat} {R : Clock n → Type} {x : Clock n} (_ : R x) : Prop := n = n
def Ready {n : Nat} [Odds n] (k : Nat) : Prop := k < n
/-- An entry of `hidden` tells it. -/
def silentTold (c : Nat) : Prop :=
  Filter.Eventually (fun p => ∀ [Odds p], Ready (n := p) c) Filter.atTop
def silentExists : Prop :=
  Filter.Frequently (fun p => ∃ _ : Odds p, (tick 0 : Clock p) = tick 1) Filter.atTop
/-- Lean hides the type of `tick 0`, and nothing gives it. -/
def silentType : Prop := Filter.Eventually (fun p => (tick 0 : Clock p) = tick 1) Filter.atTop
def Silent {n : Nat} : Prop := n = 0
/-- The source has no name for the variable. -/
def silentUnnamed (l : Filter Nat) : Prop := Filter.Eventually @Silent l
/-- One name twice. The second variable is there to see. -/
def silentOnce : Prop :=
  Filter.Eventually (fun p => (tick 0 : Clock p) = tick 1) Filter.atTop ∧
    Filter.Eventually Even Filter.atTop
/-- One formula shows the variable, the other does not. -/
def silentBeside : Prop :=
  Filter.Eventually (fun p => Even p ∧ (tick 0 : Clock p) = tick 1) Filter.atTop
def Same (b : Bool) (q : Prop) : Prop := b = true ↔ q
/-- `p_1` is not `p`. -/
def silentLonger : Prop :=
  Filter.Eventually (fun p => ∀ p_1 : Bool, Same p_1 ((tick 0 : Clock p) = tick 1)) Filter.atTop
/-- An entry of `hidden` tells the `p` of `Ready`, not the one of `tick`. -/
def silentElsewhere : Prop :=
  (∃ p c, p < 3 ∧ ∀ [Odds p], Ready (n := p) c) ∧
    Filter.Eventually (fun p => (tick 0 : Clock p) = tick 1) Filter.atTop
def Tagged {k : Bool} (q : Prop) : Prop := k = true ∧ q
/-- An entry of `hidden` tells the `k` of `Tagged`, and nothing about `p`. -/
def silentTagged : Prop :=
  Filter.Eventually (fun p => Tagged (k := true) ((tick 0 : Clock p) = tick 1)) Filter.atTop
/-- The type of `x` hides the variable. The type is the text that counts, not `x = x`. -/
def silentBox : Prop := Filter.Eventually (fun p => ∀ x : @Box p, x = x) Filter.atTop
def Mute {n : Nat} {x : Clock n} : Prop := n = x
/-- The type of `x` shows the variable, and the text does not show `x`. -/
def silentMute : Prop := Filter.Eventually (fun p => ∀ x : Clock p, @Mute p x) Filter.atTop
/-- The set shows the variable, the point does not. -/
def silentPart [∀ n, TopologicalSpace (Clock n)] (s : (n : Nat) → Set (Clock n)) : Prop :=
  Filter.Eventually (fun n => Filter.Eventually (fun x => x = x) (nhdsWithin (tick 0) (s n)))
    Filter.atTop
/-- A class can be the statement itself. -/
class Calm {n : Nat} : Prop where
  out : n = 0
def silentClass : Prop := Filter.Eventually (fun p => ∀ [Odds p], @Calm p) Filter.atTop
/-- The topology depends on the variable. -/
def silentNear {α : Type} (t : Nat → TopologicalSpace α) (a : α) (P : α → Prop) : Prop :=
  Filter.Eventually (fun n => Filter.Eventually P (@nhds α (t n) a)) Filter.atTop
/-! Nothing to tell. -/
def silentNot (c : Nat) : Prop := Filter.Eventually (fun p => Odds p → 0 < c) Filter.atTop
/-- The type of `x` shows the variable. -/
def silentBinder : Prop :=
  Filter.Eventually (fun p => ∀ x : Clock p, x = tick 0) Filter.atTop
/-- Same, through `R x`, the type of `h`: the type of `x` shows the variable. -/
def silentFar : Prop :=
  Filter.Eventually (fun p => ∀ (R : Clock p → Type) (x : Clock p) (h : R x), Heavy h) Filter.atTop
def shownRange (c : Nat) : Prop := Filter.Eventually (fun n => c ∈ (0...n)) Filter.atTop
def shownNot : Prop := Filter.Eventually (fun b => (!b) = true) Filter.cofinite
def shownPoint {α : Type} [TopologicalSpace α] (f : Nat → α) (P : α → Prop) : Prop :=
  Filter.Eventually (fun n => Filter.Eventually P (nhds (f n))) Filter.atTop
def shownFilter : Prop :=
  Filter.Eventually (fun n => Filter.Eventually Even (above n)) Filter.atTop
/-- Only the proof, printed as `⋯`, uses the variable. -/
def silentProof : Prop :=
  Filter.Eventually (fun p => ∀ h : 0 < p, True) Filter.atTop ∧
  Filter.Eventually (fun p => (⟨1, id (fun _ : Nat => Nat.one_pos) p⟩ : { n : Nat // 0 < n }).val = 1)
    Filter.atTop

/-- From here on, Lean finds this order on `Nat`. -/
instance found : Preorder Nat := reversed
def largeFound : Prop := Filter.Eventually Even Filter.atTop

/-! Subtraction and division that differ from those of school. -/

theorem subZero (a b : Nat) (h : a ≤ b) : a - b = 0 := Nat.sub_eq_zero_of_le h
theorem divZero (a b : Nat) (h : a < b) : a / b = 0 := Nat.div_eq_of_lt h
def bothNat (a b : Nat) : Nat := a / b - a
def wholeInt (a b : Int) : Int := a / b
def towardsZero (a b : Int) : Int := a.tdiv b
def bareSub : Nat → Nat → Nat := Nat.sub
def subUnder (f : (Nat → Nat) → Prop) : Prop := ∀ k, f fun n => n - k
def subInType (n : Nat) (i : Fin (n - 1)) : Prop := i = i
def subInResult (n : Nat) (h : 1 < n) : Fin (n - 1) := ⟨0, Nat.sub_pos_of_lt h⟩
def subInSet (n : Nat) : Set Nat := Set.ofPred fun x => x < n - 1
abbrev Count := Nat
def subCount (a b : Count) : Count := a - b
/-- The result is not a natural number, the operation is. -/
def subInside (a b : Nat) : Int := (a - b : Nat)
theorem halfNat : 1 / 2 = 0 := rfl

/-! No such operation. -/

theorem exactNumerals : 5 - 3 = 2 ∧ 6 / 3 = 2 ∧ (6 : Int) / 3 = 2 := ⟨rfl, rfl, rfl⟩
def subInt (a b : Int) : Int := a - b
def divRat (a b : Rat) : Rat := a / b
def subIn {α : Type} [Sub α] (a b : α) : α := a - b
def Finset.sizes : Finset Nat := [3, 4]
/-- Another subtraction on `Nat`. -/
@[instance_reducible]
def oddSub : Sub Nat := ⟨fun a b => a + b⟩
theorem subOdd (a b : Nat) : @HSub.hSub Nat Nat Nat (@instHSub Nat oddSub) a b = a + b := rfl
/-- Only the proof subtracts. -/
theorem subInProof (a b : Nat) (r : {p : Prop} → p → Prop) (h : r (Nat.le_refl (a - b))) : True :=
  trivial
theorem subInProof' (a b : Nat) (r : {p : Prop} → p → Prop)
    (h : r fun i : Fin (a - b) => Nat.le_refl i.val) : True := trivial
/-- Only the type of the `match` subtracts, and it is not printed. -/
def subInMotive (b : Bool) (n : Nat) (g : {k : Nat} → Fin k) (r : {α : Type} → α → Prop) : Prop :=
  r (match b with | true => (g : Fin (n - 1)) | false => g)
def longSub (a b : Nat) : List Nat :=
  [a - b, 1000000000000000, 1000000000000000, 1000000000000000, 1000000000000000,
    1000000000000000, 1000000000000000, 1000000000000000, 1000000000000000, 1000000000000000,
    1000000000000000, 1000000000000000, 1000000000000000, 1000000000000000, 1000000000000000]

/-! Arguments that the printed text hides. -/

inductive Flavor where
  | dyadic
  | residue (m : Nat)

/-- As in the `abc` proof: Lean finds `flavor` through an instance. -/
class Working (f : outParam Flavor) : Prop
instance (priority := low) : Working .dyadic := ⟨⟩

section
variable {flavor : Flavor}
def modulus [Working flavor] : Nat := match flavor with | .dyadic => 2 | .residue m => m
def Close [Working flavor] (x y : Nat) : Prop := ∃ z, x = y + modulus (flavor := flavor) * z
def Host [Working flavor] : Prop := Close (flavor := flavor) 2 0 → 0 < modulus (flavor := flavor)
theorem closeSelf [Working flavor] (x : Nat) : Close x x := ⟨0, rfl⟩
end

theorem closeTwo (v : Nat) : Close (2 * v) 0 := ⟨v, by simp [modulus]⟩
theorem closeThree (v : Nat) : @Close (.residue 3) ⟨⟩ (3 * v) 0 := ⟨v, by simp [modulus]⟩
def HostTwo : Prop := Host
/-- Two variables of one type: the text does not tell which one. -/
def hostOne (f g : Flavor) : Prop := @Host f ⟨⟩ ∨ f = g
/-- The same twice, then another. -/
def closeAll (P : Prop) : Prop := (P → Close 1 2) ∧ Close 1 2 ∧ @Close (.residue 5) ⟨⟩ 1 2
def closeUnder (g : (Nat → Prop) → Prop) : Prop :=
  g fun m => @Close (.residue m) ⟨⟩ 1 2

def Shift {f : Nat → Nat} : Prop := f 0 = 1
def shiftOne : Prop := Shift (f := fun n => n + 1)
def Positive {n : Nat} (h : 0 < n) : Prop := n = n
/-- `0 < 3` is printed as `⋯`. -/
def positiveThree : Prop := Positive (Nat.succ_pos 2)
/-- `h` is printed, its type is known. -/
def positiveKnown (n m : Nat) (h : 0 < n) : Prop := Positive h

/-! Hidden arguments that the rest of the text settles, and those that are not values. -/

def OneOfTwo {n : Nat} (m : Nat) : Prop := m = 0 → n = 0
/-- Lean calls both arguments `a`. The first one is in no printed text. -/
def twoUnnamed : Nat → Nat → Prop := @OneOfTwo
/-- The branches of the `match` have the type of the definition. -/
def decideNot {p : Prop} (d : Decidable p) : Decidable (¬ p) :=
  match d with
  | .isTrue h => .isFalse fun k => k h
  | .isFalse h => .isTrue h

class Acts (F : Type) (α : outParam Type) where
  act : F → α → Prop
instance {F α : Type} [Acts F α] : Acts (Option F) α := ⟨fun f x => ∀ g, f = some g → Acts.act g x⟩
def Table (n : Nat) : Type := Fin n → Prop
instance {n : Nat} : Acts (Table n) (Fin n) := ⟨fun t => t⟩
def nothing {n : Nat} : Option (Option (Option (Option (Option (Table n))))) := none
/-- `x` gives the `n` of `nothing`, through six instances. -/
def acts (n m : Nat) (x : Fin n) : Prop := Acts.act nothing x

def Phantom (_ : Nat) : Type := Nat
def mark {n : Nat} : Phantom n := n
/-- The types lead to `m`, the value is `k`. -/
def misread (k m : Nat) (x : Phantom m) : Prop := @Eq (Phantom m) (mark (n := k)) x

/-- The text shows `⟨1, ⋯⟩`, not the constant whose argument is hidden. -/
def anonymous : Prop := (⟨1, Nat.succ_pos 0⟩ : { n : Nat // 0 < n }).val = 1
def recursors (n : Nat) (h : n + 1 = 0) (x : Fin 2) (k : 2 = n) : Nat × Fin n :=
  (Nat.noConfusion (id h), id k ▸ x)
def zeroVec {k : Nat} : Fin k → Nat := fun _ => 0
def oneVec {k : Nat} : Fin k → Nat := fun _ => 1
/-- The value of one `k` gives the other. -/
def sameVec (n m : Nat) : Prop := zeroVec (k := n) = oneVec ∨ n = m
/-- Only the type of the `match` gives `k`, and it is not printed. -/
def branchVec (b : Bool) (n m : Nat) (r : {α : Type} → α → Prop) : Prop :=
  r (match b with | true => zeroVec (k := n) | false => zeroVec)
/-- `x` gives `k`, through the type of the equality. -/
def knownVec (n m : Nat) (x : Fin n → Nat) : Prop := zeroVec = x ∨ n = m
/-- The type of the definition gives `n`, through an anonymous constructor. -/
def lowest (n m : Nat) (h : 0 < n) : Fin n × Nat := (⟨0, id h⟩, m)
def Low {n : Nat} (i : Fin n) : Prop := i.val = 0
def lowOf (n m : Nat) (i : Fin n) (j : Fin m) : Prop := Low i
class Bounded (α : Type) (bound : outParam (α → Nat)) where
  le : ∀ a : α, bound a ≤ bound a
instance : Bounded Nat (fun n => n + 1) := ⟨fun _ => Nat.le_refl _⟩
def Within {α : Type} {bound : α → Nat} [Bounded α bound] (a : α) : Prop := bound a = 0
def within (n : Nat) : Prop := Within n
def Kind {α : Type} {β : Nat → Type} {i : LE Nat} {h : 0 < 1} : Prop := Nonempty (α × β 0)
def kinds : Prop := Kind (α := Nat) (β := Fin) (i := instLENat) (h := Nat.one_pos)

/-- With only the first case in sight, it would pass for a structure. -/
class inductive Several (n : Nat) : Prop where
  | mk (h : n = 1)
  | other (h : n = 2)

structure Point where
  x : Nat
  y : Nat
  le : x ≤ y

instance : Pointed Point := ⟨⟨0, 1, by decide⟩⟩

/-! ### Signs -/

def size (n : Nat) : Nat := n
notation "‖" x "‖" => size x
notation "μ[" d "]" => addTo d
/-- Same bars as in `size`. -/
def total (l : List Nat) : Nat := l.length
notation "∑ " x " in " l ", " f => total (List.map (fun x => f) l)
theorem signBars (u v : Nat) (hu : ‖u‖ = 1) : ‖u‖ + μ[2] v = v + 3 := by
  cases hu; simp [addTo, size, Nat.add_comm]; omega
theorem signNested (s : List Nat) : (∃ x ∈ s, x < 2) → 0 < 1 := fun _ => Nat.one_pos
theorem signTwice (a : Nat) (b : Int) : a - 0 = a ∧ -b = -b := ⟨rfl, rfl⟩
theorem signCasts (a : Nat) (i : Fin 3) : (a : Int) = a ∧ (i : Nat) = i := ⟨rfl, rfl⟩
theorem signVariable (f : Nat → Nat) (h : ∀ «‖» : Nat, f «‖» = 1) : ‖f 0‖ = 1 := h 0
def signValue (a : Nat) : Bool := !decide (a ∣ 6)
theorem signBrackets (l : List Nat) (i : Fin l.length) : l[i] :: [] = [l[i]] := rfl
def signLists (l : List Nat) : List (List Nat) := [l, [1, 2]]
theorem signSameName (double : ∀ n, 0 < n → 0 < Fixture.double n) : 0 < Fixture.double 1 :=
  double 1 Nat.one_pos
theorem signNone (p : Prop) (h : p) : p := h
structure Pair where
  fst : Nat
  snd : Nat
def signPair : Pair := { fst := 1, snd := 2 }
theorem signForall (s : List Nat) : (∀ x ∈ s, x < 2) → 3 ∈ s → ∀ x < 1, x < 0 :=
  fun h k => absurd (h 3 k) (by decide)
def apart (a b : Nat) : Nat := a - b
notation "E[" a " // " b "]" => apart a b
theorem signBar (x : { x : Nat // 0 < x }) : E[x.1 // 0] = x.1 := rfl
def scaled {k : Int} (n : Nat) : Int := k * n
/-- `k` is `↑a`, a `Nat.cast`. The text shows another `↑`. -/
theorem signHidden (a : Nat) (i : Fin 3) : scaled (k := a) i = scaled (k := a) i := rfl

private theorem hidden (n : Nat) : n ≤ n + 1 := Nat.le_succ n

theorem uses_hidden (n : Nat) : n ≤ n + 1 := hidden n

theorem main : (∃ p : Point, p.x ≤ p.y) ∧ (Weird 2 → Odd 1 → Mixed 1 2 3 → addTo 1 1 = Twice 1) :=
  ⟨⟨Pointed.point, (Pointed.point : Point).le⟩, fun _ _ _ => rfl⟩

end Fixture
