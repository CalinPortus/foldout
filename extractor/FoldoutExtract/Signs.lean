import Lean
import Lean.Widget.TaggedText

/-! Signs of a printed text, and the constant that each one stands for: `‖` in `‖x‖` is `Norm.norm`.

The printer keeps the term behind each piece of the text: the editor shows it under the pointer. A
piece that belongs to an application, and to none of its arguments, is a sign of its head. -/

open Lean Meta

namespace FoldoutExtract

/-- Whose text a piece is. -/
inductive Owner where
  /-- Sign of the constant. -/
  | sign (c : Name)
  /-- Text of the constant that is not a sign of it: its name, a comma. -/
  | rest
  /-- Text after the variable that its term declares. `c`: constant of the term, `none` for `∀`. -/
  | after (c : Option Name)
  /-- Text of anything else: a variable, `fun`, `→`, the signature. -/
  | other
  deriving BEq, Hashable, Inhabited

/-- Pieces of printed text, each one once. -/
abbrev Pieces := Std.HashSet (String × Owner)

/-- Each run of blanks becomes one space, at both ends too. -/
def oneSpace (s : String) : String :=
  s.foldl (init := "") fun out c =>
    if !c.isWhitespace then out.push c
    else if out.endsWith " " then out else out.push ' '

/-- `piece` names `c`: `norm`, `Real.sqrt`, `.card`, `@id`, `PUnit.{1}`. -/
def isNameOf (c : Name) (piece : String) : Bool :=
  let piece := (piece.splitOn ".{").headD piece
  let full := (privateToUserName c).toString
  piece.startsWith "." || piece.startsWith "@" || full == piece || full.endsWith ("." ++ piece)

/-- What `piece` is for the constant `c` that owns it. `first`: nothing of `c` is before it. The
parentheses around a term are nobody's sign. -/
def pieceOf (c : Name) (first : Bool) (piece : String) : String × Owner :=
  let isParen (ch : Char) := ch == '(' || ch == ')'
  let core := ((piece.dropWhile isParen).dropEndWhile isParen).toString
  let bare := core.trimAscii.toString
  let opens := first && (bare == "{" || bare == "[")
  let silent := bare.all fun (ch : Char) =>
    ch.isDigit || "()[]{},:;._\" ⋯₀₁₂₃₄₅₆₇₈₉".contains ch
  if (silent && !opens) || (bare.splitOn ":=").length > 1 || isNameOf c bare then (piece, .rest)
  else (core, .sign c)

/-- Term behind a tag of the printer, with the variables visible there. -/
def termOf? (infos : SubExpr.PosMap Elab.Info) (tag : Nat) : Option Elab.TermInfo :=
  match infos.get? tag with
  | some (.ofTermInfo i) => some i
  | some (.ofDelabTermInfo i) => some i.toTermInfo
  | _ => none

open Widget in
/-- Pieces of `text`, which belongs to `term`. -/
partial def piecesOf (infos : SubExpr.PosMap Elab.Info) (term : Option Elab.TermInfo)
    (text : TaggedText (Nat × Nat)) (out : Pieces := {}) : Pieces := Id.run do
  let parts := match text with
    | .append parts => parts
    | part => #[part]
  let head? := do
    let c ← (← term).expr.consumeMData.getAppFn.consumeMData.constName?
    if (privateToUserName c).isInternalDetail then none else some c
  let mut out := out
  let mut first := true
  -- After the variable that a notation introduces: `∃ x`, `∑ x`, `{x`.
  let mut bound := false
  for part in parts do
    match part with
    | .text s =>
      let s := oneSpace s
      out := out.insert <| match head? with
        | some c => if bound then (s, .after c) else pieceOf c first s
        | none => (s, if bound then .after none else .other)
    | .tag (tag, _) inside =>
      let below := termOf? infos tag
      if let (some outer, some inner) := (term, below) then
        if let .fvar x := inner.expr.consumeMData then
          if !outer.lctx.contains x then bound := true
      out := piecesOf infos below inside out
    | .append _ => out := piecesOf infos term part out
    first := false
  return out

/-- Relations that can follow a declared variable: `∃ x ∈ s, p`, `∀ x < n, p`. They keep their usual
meaning there, which is not the one of `∃`. -/
def isRelation (piece : String) : Bool :=
  ["∈", "∉", "⊆", "⊂", "⊇", "⊃", "≤", "<", "≥", ">", "≠"].contains piece.trimAscii.toString

/-- `piece` without the blanks and the parentheses around it, when it can be a name. -/
def nameIn (piece : String) : Option String :=
  let outside (ch : Char) := ch.isWhitespace || ch == '(' || ch == ')'
  let name := ((piece.dropWhile outside).dropEndWhile outside).toString
  let starts := name.front?.any fun ch => isIdFirst ch || isIdBeginEscape ch
  if !starts || name.any (·.isWhitespace) then none else some name

/-- Constant of each sign. `none`:
- The sign has several meanings in these texts.
- The piece holds the characters of a sign and is not one. A reader who looks for the longest piece
  first makes no mistake.
- The piece is the name of a constant and of a variable: `C` in `(C : ∀ a, p (C a))`.

Sorted: the same texts give the same bytes. -/
def signsOf (pieces : Pieces) : Array (String × Option Name) := Id.run do
  let mut signs : Std.HashMap String (Option Name) := {}
  for (s, owner) in pieces do
    if let .sign c := owner then
      signs := signs.insert s <| match signs[s]? with
        | some known => if known == some c then known else none
        | none => some c
  let mut names : Std.HashSet String := {}
  for (s, owner) in pieces do
    if let (.rest, some name) := (owner, nameIn s) then names := names.insert name
  let keys := signs.keys
  for (s, owner) in pieces do
    -- The text of a sign, with the meaning of that sign.
    let usual := match owner with
      | .sign _ => true
      | .after c => signs.contains s && (isRelation s || (c.isSome && signs[s]? == some c))
      | .rest | .other => false
    if usual then continue
    if let (.other, some name) := (owner, nameIn s) then
      if names.contains name && !signs.contains name then signs := signs.insert name none
    if keys.any (s.contains ·) then signs := signs.insert s none
  return signs.toArray.qsort fun a b => a.1 < b.1

end FoldoutExtract
