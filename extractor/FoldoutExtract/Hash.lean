import Lean

/-! 64-bit structural hash of kernel terms, and the comparison that confirms a hash match.

Ignored by both:
- binder names;
- binder kinds;
- metadata;
- the `have` / `let` distinction;
- names of universe parameters: a parameter counts by its position in the declaration.

The hash depends only on the term: no Lean hash function is used, so the value is stable across
Lean versions. -/

open Lean

namespace FoldoutExtract

/-- splitmix64 finaliser. -/
@[inline] def finalize (x : UInt64) : UInt64 :=
  let x := (x ^^^ (x >>> 30)) * 0xbf58476d1ce4e5b9
  let x := (x ^^^ (x >>> 27)) * 0x94d049bb133111eb
  x ^^^ (x >>> 31)

/-- Order-sensitive combination. -/
@[inline] def mix (a b : UInt64) : UInt64 :=
  finalize (a * 0x9e3779b97f4a7c15 + b + 0x2545f4914f6cdd1d)

/-- FNV-1a over the UTF-8 bytes, then `finalize`. -/
def hashString (s : String) : UInt64 :=
  finalize <| s.toUTF8.foldl (init := 0xcbf29ce484222325) fun h b =>
    (h ^^^ b.toUInt64) * 0x100000001b3

/-- Base 2^64 digits, low digit first. -/
partial def hashNat (n : Nat) : UInt64 :=
  if n < 2^64 then mix 1 (UInt64.ofNat n)
  else mix (hashNat (n / 2^64)) (UInt64.ofNat (n % 2^64))

def hashName : Name → UInt64
  | .anonymous => mix 2 0
  | .str p s   => mix (mix 3 (hashName p)) (hashString s)
  | .num p n   => mix (mix 4 (hashName p)) (hashNat n)

/-- Position of a universe parameter. A name outside the list cannot occur in a checked term. -/
def paramIdx (params : List Name) (n : Name) : Nat :=
  params.idxOf n

def hashLevel (params : List Name) : Level → UInt64
  | .zero     => mix 5 0
  | .succ l   => mix 6 (hashLevel params l)
  | .max a b  => mix (mix 7 (hashLevel params a)) (hashLevel params b)
  | .imax a b => mix (mix 8 (hashLevel params a)) (hashLevel params b)
  | .param n  => mix 9 (UInt64.ofNat (paramIdx params n))
  | .mvar _   => mix 10 0

structure HashState where
  /-- Subterm address → hash. Valid for one declaration: the hash of a level parameter depends on
  the parameter list. -/
  memo  : Std.HashMap USize UInt64 := {}
  /-- Constant name → hash. Valid for the whole run. -/
  names : Std.HashMap Name UInt64 := {}

abbrev HashM := StateM HashState

def hashNameM (n : Name) : HashM UInt64 := do
  if let some h := (← get).names[n]? then return h
  let h := hashName n
  modify fun s => { s with names := s.names.insert n h }
  return h

unsafe def hashExprUnsafe (params : List Name) (e : Expr) : HashM UInt64 := do
  match e with
  | .mdata _ e  => hashExprUnsafe params e
  | .bvar i     => return mix 11 (UInt64.ofNat i)
  | .sort l     => return mix 12 (hashLevel params l)
  | .const n ls => return ls.foldl (fun h l => mix h (hashLevel params l)) (mix 13 (← hashNameM n))
  | .lit (.natVal n) => return mix 14 (hashNat n)
  | .lit (.strVal s) => return mix 15 (hashString s)
  | .fvar _     => return mix 16 0
  | .mvar _     => return mix 17 0
  | .app ..     => memo e do
      let .app f a := e | unreachable!
      return mix (mix 18 (← hashExprUnsafe params f)) (← hashExprUnsafe params a)
  | .lam _ d b _     => memo e do
      return mix (mix 19 (← hashExprUnsafe params d)) (← hashExprUnsafe params b)
  | .forallE _ d b _ => memo e do
      return mix (mix 20 (← hashExprUnsafe params d)) (← hashExprUnsafe params b)
  | .letE _ t v b _  => memo e do
      return mix (mix (mix 21 (← hashExprUnsafe params t)) (← hashExprUnsafe params v))
        (← hashExprUnsafe params b)
  | .proj s i b      => memo e do
      return mix (mix (mix 22 (← hashNameM s)) (UInt64.ofNat i)) (← hashExprUnsafe params b)
where
  @[specialize] memo (e : Expr) (act : HashM UInt64) : HashM UInt64 := do
    let key := ptrAddrUnsafe e
    if let some h := (← get).memo[key]? then return h
    let h ← act
    modify fun s => { s with memo := s.memo.insert key h }
    return h

@[implemented_by hashExprUnsafe]
private opaque hashExprCore (params : List Name) (e : Expr) : HashM UInt64

/-- Hash of the statement of a declaration. -/
def hashType (ci : ConstantInfo) : HashM UInt64 := do
  modify fun s => { s with memo := {} }
  hashExprCore ci.levelParams ci.type

/-- 16 lowercase hex digits. -/
def toHex (h : UInt64) : String :=
  let digits := Nat.toDigits 16 h.toNat
  String.ofList (List.replicate (16 - digits.length) '0' ++ digits)

def eqLevel (ps qs : List Name) : Level → Level → Bool
  | .zero, .zero => true
  | .succ a, .succ b => eqLevel ps qs a b
  | .max a b, .max c d | .imax a b, .imax c d => eqLevel ps qs a c && eqLevel ps qs b d
  | .param a, .param b => paramIdx ps a == paramIdx qs b
  | _, _ => false

def eqLevels (ps qs : List Name) : List Level → List Level → Bool
  | [], [] => true
  | a :: as, b :: bs => eqLevel ps qs a b && eqLevels ps qs as bs
  | _, _ => false

/-- The state holds the address pairs already found equal. -/
unsafe def eqExprUnsafe (ps qs : List Name) (a b : Expr) :
    StateM (Std.HashSet (USize × USize)) Bool := do
  match a, b with
  | .mdata _ a, b => eqExprUnsafe ps qs a b
  | a, .mdata _ b => eqExprUnsafe ps qs a b
  | .bvar i, .bvar j => return i == j
  | .sort l, .sort m => return eqLevel ps qs l m
  | .const n ls, .const m ms => return n == m && eqLevels ps qs ls ms
  | .lit l, .lit m => return l == m
  | .app f x, .app g y => memo do eqExprUnsafe ps qs f g <&&> eqExprUnsafe ps qs x y
  | .lam _ d x _, .lam _ e y _
  | .forallE _ d x _, .forallE _ e y _ =>
    memo do eqExprUnsafe ps qs d e <&&> eqExprUnsafe ps qs x y
  | .letE _ t v x _, .letE _ u w y _ =>
    memo do eqExprUnsafe ps qs t u <&&> eqExprUnsafe ps qs v w <&&> eqExprUnsafe ps qs x y
  | .proj s i x, .proj t j y => return s == t && i == j && (← eqExprUnsafe ps qs x y)
  | _, _ => return false
where
  @[specialize] memo (act : StateM (Std.HashSet (USize × USize)) Bool) :
      StateM (Std.HashSet (USize × USize)) Bool := do
    let key := (ptrAddrUnsafe a, ptrAddrUnsafe b)
    if (← get).contains key then return true
    let r ← act
    if r then modify (·.insert key)
    return r

@[implemented_by eqExprUnsafe]
private opaque eqExprCore (ps qs : List Name) (a b : Expr) :
    StateM (Std.HashSet (USize × USize)) Bool

/-- Same statement, up to what the hash ignores. -/
def sameType (a b : ConstantInfo) : Bool :=
  (eqExprCore a.levelParams b.levelParams a.type b.type |>.run' {}).run

end FoldoutExtract
