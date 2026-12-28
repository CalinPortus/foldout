import FoldoutExtract.Signs

/-! Printing of terms, one setup for the whole output. -/

open Lean Meta PrettyPrinter Delaborator

namespace FoldoutExtract

/-- Beyond this many visited subterms Lean prints `⋯` in place of the rest. `Out.cut` reports it. -/
def maxPrintSteps : Nat := 1000000

/-- Bounds for the printed body of a definition. A longer body is left out, never cut. -/
def maxValueSteps : Nat := 50000
def maxValueChars : Nat := 200000

/-- Same for the `value` of a statement tree. -/
def maxShortSteps : Nat := 20000
def maxShortChars : Nat := 200

def printOptions : Options :=
  let o : Options := {}
  let o := pp.deepTerms.set o true
  let o := pp.maxSteps.set o maxPrintSteps
  -- Set explicitly: `delabCore` turns proofs on when the printed term is itself a proof.
  let o := pp.proofs.set o false
  let o := pp.unicode.fun.set o true
  let o := pp.funBinderTypes.set o true
  let o := maxRecDepth.set o 100000
  maxHeartbeats.set o 0

/-- Scoped notations switched on everywhere.

Left out on purpose, because one symbol would get two meanings or hide a usual variable name:
- `ContDiff`: `∞` is already `(⊤ : ℝ≥0∞)`, and `ω` is a usual variable;
- `Nat`: `φ` and `ψ`;
- `UpperHalfPlane`, `Quaternion`: both define `ℍ`;
- `symmDiff`: `⇔` is not `↔`;
- `RealInnerProductSpace`: hides the field of `⟪x, y⟫_ℝ`.

The namespace of a declaration is always active on top of these. -/
def notationScopes : List Name := [
  `BoundedContinuousFunction, `Cardinal, `ComplexConjugate, `Convolution, `DirectSum, `ENNReal,
  `EuclideanGeometry, `InnerProductSpace, `Interval, `Kronecker, `Matrix, `MatrixGroups,
  `MeasureTheory, `NNReal, `Polynomial, `Real, `TensorProduct, `Topology, `Uniformity]

/-- Printed text. `cut`: the step limit was reached, the text is incomplete. -/
structure Out where
  text   : String
  cut    : Bool := false
  pieces : Pieces := {}

/-- Runs `d` on `e` and formats the result. -/
def render (e : Expr) (d : Delab) (width : Nat) : MetaM Out := do
  let ((stx, cut), infos) ← delabCore e (delab := do
    let stx ← d
    let steps := (← getThe Delaborator.State).steps
    return (stx, decide (steps ≥ (← getPPOption getPPMaxSteps))))
  let format := (← ppTerm stx).group
  let tagged := Widget.TaggedText.prettyTagged format (w := width)
  return { text := format.pretty (width := width), cut, pieces := piecesOf infos none tagged }

/-- Keeps the limits of blocks that only line breaks and indentation show: `oneLine` drops both.
- `; ` between the steps of a `do`.
- Parentheses around a `match` or a `do` inside an alternative of a `match`, or inside a step of a
  `do` that is not the last one. -/
partial def closeBlocks (stx : Syntax) (inBlock : Bool := false) : Syntax :=
  match stx with
  | .node info kind args =>
    let inner := if kind == ``Parser.Term.paren then false
      else inBlock || kind == ``Parser.Term.matchAlt
    let args := if kind == ``Parser.Term.doSeqIndent then args.modify 0 closeSteps
      else args.map (closeBlocks · inner)
    let stx := Syntax.node info kind args
    if inBlock && (kind == ``Parser.Term.match || kind == ``Parser.Term.do) then
      Unhygienic.run do return (← `(($(⟨stx⟩)))).raw
    else stx
  | _ => stx
where
  /-- `steps`: nodes `doSeqItem`, a step and its optional `; `. -/
  closeSteps (steps : Syntax) : Syntax :=
    let last := steps.getNumArgs - 1
    steps.setArgs <| steps.getArgs.mapIdx fun i step =>
      if i == last then closeBlocks step
      else (closeBlocks step true).setArg 1 (mkNullNode #[mkAtom "; "])

/-- Term without notations, used when the printer fails. Free variables show their names. -/
def rawText (e : Expr) : MetaM String := do
  let lctx ← getLCtx
  return toString <| e.replace fun
    | .fvar id => (lctx.find? id).map fun d => mkConst d.userName
    | _ => none

/-- Line breaks and the indentation after them become one space.
Line breaks inside string literals are already escaped. -/
def oneLine (s : String) : String :=
  let lines := s.splitOn "\n"
  " ".intercalate <| (lines.map (·.trimAscii.toString)).filter (!·.isEmpty)

/-- `e` on one line. `full`: the head of `e` with all its arguments, `@atTop ℕ order`. -/
def renderLine (e : Expr) (full : Bool := false) : MetaM Out := do
  let d := if full then withOptionAtCurrPos pp.explicit.name true delab else delab
  let out ← render e (do return ⟨closeBlocks (← d)⟩) 1000000
  return { out with text := oneLine out.text }

/-- The namespace a declaration was written in. The private prefix is dropped. -/
def namespaceOf (n : Name) : Name :=
  (privateToUserName n).getPrefix

/-- `ns` and its parents, outermost first. -/
def withParents : Name → List Name
  | .anonymous => []
  | n@(.str p _) | n@(.num p _) => withParents p ++ [n]

end FoldoutExtract
