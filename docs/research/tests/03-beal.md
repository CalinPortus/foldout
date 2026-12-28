# Blind test 3: Beal's conjecture

Run on 2026-12-28. Protocol, findings and limits: [blind tests](../blind-tests.md).

- Statement: If two powers of positive whole numbers add up to a third, with exponents at least 3, the three bases share a prime factor.
- Main theorem of the test: `OAI.NumberTheory.Beal.conjecture`
- Steps: 19,805
- Sheets given: 48, and 40 candidate ideas
- Answer key taken from: the Lean code and its comments
- French pass, with names: 147 k tokens, 2 min 18 s
- French pass, masked names: 156 k tokens, 7 min 23 s
- English pass, with names: 140 k tokens, 1 min 46 s
- English pass, masked names: 150 k tokens, 2 min 33 s
- Model: Claude Opus 5.5 and 5.6 for the French pass, Claude Opus 5.5 and 5.6 for the English pass

## Result

`yes`: found. `partly`: found without the detail. `no`: missed.

The points come from the answer key, written before the answers were read. Some are grouped or reworded. Full key: below.

| Point of the plan | French, names | French, masked | English, names | English, masked |
|---|---|---|---|---|
| Reduce to exponents that are prime or 4, then families | yes | yes | yes | yes |
| Core: one large inequality, `Spectral.inequality` | yes | yes | yes | yes |
| Apply it to the equation: solutions are not large | yes | yes | yes | yes |
| Exclude the rest by finite computations | yes | partly | yes | yes |
| By contradiction | yes | no | yes | yes |
| How the inequality is proved | no | no | no | no |

## What the agents found, French pass

- A solution without a common factor cannot be very large: a large inequality bounds it.
- Finite computations then exclude the small ones, family by family.
- Both agents chose the same three decisive ideas: the inequality `Spectral.inequality`, the bridge `Cyclic.global_of_spectral` that ties it to the equation, the explicit bounds.

## What they missed, French pass

- How the inequality is proved. It holds 80 % of the steps. Hence test 4.

## English pass

- Same steps, same questions, same points. Sheets, questions and answers in English.
- The English masked agent names the contradiction and the finite computations, which the French one gave in part or missed.

## Reliability

- 40 of the sheets were candidate ideas: small steps whose statement ties notions of several files. They brought almost nothing.
- OpenAI says that the Lean proof is not the one of the paper: [note](https://github.com/openai/math/blob/main/lean/docs/385.md).
- The agents were told to open one file and nothing else. The list of the files they opened was checked after the test.
- One AI wrote the key and marked the answers. No mathematician checked the marks.

## Steps given

<details>
<summary>48 sheets</summary>

- `conjecture`
- `Cyclic.degreeSix_of_global`
- `Cyclic.degreeTwelve_of_global`
- `Cyclic.global_of_spectral`
- `Cyclic.localBridge`
- `Cyclic.rationalBounds`
- `Edwards.exclude345`
- `Klein.finite347`
- `Mordell.exclude34`
- `Pair.exclude`
- `Spectral.inequality`
- `conjecture_of_signature_families`
- `exclude33k`
- `Gauss.existence`
- `Gauss.exists_core`
- `ExtendedRiemannHypothesis.ColdPrice.exists_pf`
- `ExtendedRiemannHypothesis.Price.localProductFormula`
- `ExtendedRiemannHypothesis.Price.Height.exists_price`
- `ExtendedRiemannHypothesis.Price.Height.heightObstruction`
- `ExtendedRiemannHypothesis.Price.Height.noCrossing`
- `Calibration.calibrate`
- `Jets.jets`
- `Mordell.finite`
- `Mordell.exclusion`
- `Transcendence.Tensor.Diagonal.PatchImpliesCompression.assemblyStep`
- `Transcendence.Tensor.Diagonal.PatchImpliesCompression.stepFlavor`
- `Transcendence.Tensor.Diagonal.Grammar.Params.Plan.compress`
- `Transcendence.Tensor.Diagonal.Host.assemblyStep`
- `Transcendence.Tensor.Diagonal.Host.stepFlavor`
- `Transcendence.Tensor.Diagonal.Grammar.Params.Plan.advance`
- `Pair.Ranges.verified`
- `Transcendence.Tensor.Tropical.assemblyStepBlock`
- `Width.of_saturated`
- `Transcendence.Tensor.WireGeometry.PriceGeometry.assemblyStep`
- `Transcendence.Tensor.WireGeometry.FieldLogPrice.laws`
- `NeutralSubstitution.rule`
- `Transcendence.Tensor.Diagonal.CrossingImpliesPatch.assemblyStep`
- `WindowPrice.sensorFormula`
- `Transcendence.Tensor.WireGeometry.shifted`
- `profiles`
- `Transcendence.Tensor.Diagonal.Recut.assemblyStep`
- `Transcendence.Tensor.Diagonal.Recut.stepFlavor`
- `Jets.lower`
- `WindowPrice.from_inputs`
- `Transcendence.Tensor.RobustPrice.assemblyStep`
- `Transcendence.Schanuel.Cube.of_estimates`
- `NeutralSubstitution.selection`
- `Klein.physicalTheory`

</details>

<details>
<summary>40 sheets: candidate ideas</summary>

- `Calibration.Tree.calibrate`
- `WindowPrice.Mux.Schedule.Run.bracket_of_cost`
- `Calibration.sweepUpper`
- `Gauss.Zoom.sheet`
- `Transcendence.Tensor.Diagonal.CompressionImpliesPhaseA.stepFlavor`
- `Segre.compare`
- `Calibration.Tree.selection`
- `NeutralSubstitution.admits_one`
- `Width.Run.step`
- `Segre.saturated`
- `WindowPrice.Mux.transmit`
- `Segre.thermal`
- `WindowPrice.Mux.Schedule.Run.cost_lower`
- `NeutralSubstitution.auxiliary`
- `NeutralSubstitution.hasBasis_often`
- `Jets.FlagOverlap.eventually_gain`
- `Transcendence.Tensor.Diagonal.Host.Sim.Session.diagonal`
- `Segre.Mesh.compare`
- `Width.pricing`
- `Transcendence.Tensor.Diagonal.CompressionImpliesPhaseA.assemblyStep`
- `Jets.flagOverlap`
- `SpectralBound.source`
- `WindowPrice.Mux.passage`
- `WindowPrice.Pool.literal`
- `WindowPrice.exists_system_of_sheet`
- `Calibration.SweepData.sweepUpper_of_estimates`
- `Gauss.Zoom.page`
- `ExtendedRiemannHypothesis.Envelope.Setting.exists_wire_tight`
- `Degree.Scene.Good.gain`
- `Cyclic.Bridge.single_bound`
- `Calibration.SweepData.cold_bound`
- `Calibration.Taper.thermal`
- `Calibration.Tree.Run.exists_sharp`
- `Degree.Trial.gain`
- `NeutralSubstitution.gap`
- `Transcendence.Tensor.Diagonal.Host.passed_iff`
- `WindowPrice.Pool.final_gap`
- `WindowPrice.Mux.Schedule.Run.cost_full`
- `Calibration.Taper.cold`
- `SpectralBound.exchange_lab`

</details>

## Answer key

<details>
<summary>Full key, translated from French</summary>

Points to find (set before the answers, from the Lean code and its comments)

- 1. Contradiction + reduction to exponents that are prime or 4, then families of exponents.
- 2. Core: a spectral inequality (height) over number fields.
- 3. Applied through two cyclic covers, degrees 6 and 12: bounds the size of the solutions.
- 4. Large exponents: bound, then finite sieve (Pair).
- 5. Family (3,3,k) handled separately.
- 6. (3,4,5): descent + finite search (icosahedral forms).
- 7. (3,4,7): lattices of dimension 3 + finite tables; other (3,4,k): cubic forms + finite certificate.
- 8. Same "price" machine as for abc (heightObstruction, noCrossing).
- 9. The inequality: bound a cost from both sides (Calibration above, NeutralSubstitution/Jets below).
Difference from the paper: same core (two covers, spectral inequality); the small exponents are proved instead of being cited.

</details>

## Answers of the agents

- Original texts, not translated: the French pass answered in French. Local file paths shortened, headings resized.
- The answers may hold errors. They are kept as they are.

<details>
<summary>English, with names</summary>

**1. What the proof establishes**

In plain terms: if a power plus a power equals a power, with whole numbers and all three exponents at least 3, then the three bases share a prime factor. This is **Beal's conjecture**.

Precisely, as read on the sheet `Beal.conjecture`: take naturals a, b, c > 0 and x, y, z ≥ 3 with a^x + b^y = c^z. Then some prime p divides a, b and c. The only axioms listed are Lean's standard ones (no `sorryAx`, nothing from `native_decide`).

**2. Central idea**

Reduce the problem to a few exponent families. Prove one very large, effective "height inequality" over number fields. Specialise it to the Gaussian and Eisenstein fields, Q(i) and Q(ζ₃). That yields explicit abc-style bounds for coprime sums of powerful numbers. Those bounds either contradict the equation outright or confine any solution below an explicit size (2^74 … 2^240). Exhaustive verified computation then rules out what remains.

**3. Plan**

1. **Reduction** (`conjecture_of_signature_families`). Each exponent can be cut down to a prime or to 4 (`ReducedExponent`), the exponents can be sorted, and coprimality can be assumed (`PrimitiveSum`). The cases are then:
   - the bulk, where i ≥ 4 or j ≥ 5;
   - (3,3,k) with k prime ≥ 5;
   - (3,4,5);
   - (3,4,k) with k prime ≥ 7;
   - (3,3,3), (3,3,4) and (3,4,4), handled internally (`exclude333/334/344`; these have no sheets).
2. **Engine** (`Spectral.inequality`, 15,917 of the 19,805 steps). For every Galois, totally complex number field K and every "Input" s, a weighted sum over finite places is bounded by band constants. Below it sit a product formula for "prices" (`ColdPrice.exists_pf`), a prime number theorem with a de la Vallée-Poussin error term (`PrimeEstimate.Result`), and large "Tensor/Diagonal", "Calibration", "Jets" and "NeutralSubstitution" blocks.
3. **Local bridge** (`localBridge`, a p-adic statement) together with `global_of_spectral` gives `Global Shape.Local`. This is an effective bound on `primeSum g`, for ratios a/b in Galois-stable sets, where w is a root of w² + e·w + 1 (square: n=2, hex: n=3).
4. **Explicit bounds**, derived from Global:
   - `DegreeSix`: weighted logs ≤ max(logHt/3, 10) + 2.333;
   - `DegreeTwelve` and `RationalBounds`: for primitive sums of k-powerful numbers, either a log inequality or an explicit cap such as max < 2^74, 2^112, 2^191 or 2^206.
5. **Per-family exclusion**:
   - `Pair.exclude` (the bulk), from the bounds plus range computations (`Pair.Ranges.verified`);
   - `exclude33k`, from Global directly;
   - `Edwards.exclude345`, by descent plus a search;
   - `Mordell.exclude34`. This is the curve y² = x³ + z^(2m+1) with explicit bounds, closed by 940 computation "pieces". The case k=7 goes to `Klein.finite347` (u⁴+v³=z⁷ is impossible below 2^240).
6. All families are excluded, so Beal holds.

**4. Type of proof**

A reduction to cases. Effective analytic and arithmetic inequalities turn each case into a contradiction or a bounded search. Large finite computations finish it. Globally it is a proof by contradiction: there is no primitive solution.

**5. Decisive ideas**

- **`Spectral.inequality`.** In plain terms: arithmetic "sizes" of an algebraic point, summed over all primes, cannot exceed an explicit budget.
  - Why essential: every bound in the proof comes from it.
  - Why not technical: 80% of the proof, and the only source of effective control.
- **`Cyclic.Global` via `localBridge` and `global_of_spectral`.** In plain terms: the abstract inequality is specialised to the factorisation over Q(i) and Q(ζ₃), with a p-adic dictionary saying what each prime contributes.
  - Why essential: without it the engine says nothing about a^x + b^y = c^z.
  - Why not technical: this is where the Diophantine equation enters the analytic machinery.
- **The explicit bounds `DegreeSix`, `DegreeTwelve` and `RationalBounds`.** In plain terms: an effective abc-type bound for powerful numbers, with concrete constants.
  - Why essential: this is what makes every remaining case a finite, checkable search.
  - Why not technical: the numbers 2^74 … 2^240 decide whether computation can finish the job.

I discard the 40 candidate small steps as a group (Calibration.Tree/Taper/SweepData, Mux.Schedule.Run cost lemmas, Segre.thermal/compare, Width.Run.step, NeutralSubstitution.gap/auxiliary/selection, Jets.FlagOverlap, Diagonal.Host, Cyclic.Bridge.single_bound, Degree.Trial.gain and the rest). They are cost comparisons, asymptotic bookkeeping or assembly steps inside the engine. `Bridge.single_bound` is closest to idea 2, but it is a single-field instance of `Global`. The reduction lemma and the computation chunks are needed but standard.

**6. Sources and certainty**

- **Read directly in the sheets:**
  - the main statement;
  - the reduction into families, and which hypotheses each exclusion uses;
  - the definitions of Global, LocalBridge, the bound structures, Klein.HeightExclusion, Mordell.Problem and PrimeEstimate.Result;
  - the step counts.
- **Deduced by me:**
  - that Shape square/hex means Q(i)/Q(ζ₃) (from w² + e·w + 1 and δ = log√(4−e²)), medium-high certainty;
  - that the bounds work "abc-like" for powerful numbers, high certainty;
  - that the computations close bounded ranges, high certainty;
  - how (3,4,k) maps to the Mordell curve: b⁴ = (b²)², and k = 7 goes to Klein because the Mordell problem needs m ≥ 5. Medium certainty.
- **I do not know:**
  - what the "Spectral" inequality means mathematically (Flags, Bands, "prices", "Bose", "tensor diagonal");
  - how it is proved;
  - how the Edwards descent works;
  - how (3,3,3), (3,3,4) and (3,4,4) are done.
  - Above all, I cannot tell whether some definition or hypothesis makes a step vacuous. Proofs are absent, so the sheets cannot certify soundness.

**7. Recognition**

I recognise Beal's conjecture. To my knowledge it is **open**, so a complete Lean proof that uses only standard axioms would be extraordinary. I cannot confirm it from the sheets.

Some names recall known results:
- the Mordell curves y² = x³ + k;
- the Klein quartic, tied to the signature (2,3,7);
- Edwards on x²+y³=z⁵;
- the (3,4,5) case, solved by Siksek–Stoll.

So the late stages look like classical methods: descent, elliptic curves and searches. The namespaces `ExtendedRiemannHypothesis` and `Transcendence.Schanuel` suggest the proof relies on statements named after famous open problems. That makes me cautious: the description above is of the formal architecture, not an endorsement that the mathematics is correct. Apart from this caution, my prior knowledge only helped name the families. The plan itself comes from the sheets.

</details>

<details>
<summary>English, masked names</summary>

**1. What is established**

In plain words: if a power of one positive whole number plus a power of a second equals a power of a third, and every exponent is at least 3, then the three numbers share a prime factor.

Precisely (T1): for naturals a, b, c > 0 and x, y, z ≥ 3 with a^x + b^y = c^z, there is a prime p that divides a, b and c. This is Beal's conjecture. The axioms are only Lean's standard three. *Read directly.*

**2. Central idea in plain words**

Assume a solution with no common prime. It then gives three coprime numbers u, v, w with one equal to the sum of the other two, each a perfect power (D25 and D87). Writing a cube or a fourth power as a value tied to cube roots or fourth roots of unity (w² + e·w + 1 = 0, D9) gives two kinds of measurement of how close certain roots come to each other: one at each prime p (p-adic) and one in the complex numbers. A product-formula style height inequality says the two kinds cannot all be large at once. This yields explicit abc-type inequalities, which bound the size of any solution. The bounded range left over is then cleared by machine computation.

**3. Plan**

- **Reduction (T9).** Replace each exponent by a divisor that is 4 or a prime ≥ 3 (D95). Take a primitive solution, sort the exponents i ≤ j ≤ k, and split into cases:
  - i ≥ 4 or j ≥ 5 (F5)
  - (3,3,k), k prime ≥ 5 (F6)
  - (3,4,5) (F7)
  - (3,4,k), k prime ≥ 7 (F8)
  - (3,3,3), (3,3,4) and (3,4,4) fit none of these cases. T9's own 82 steps (T105–T108) must handle them, maybe with classical results such as Fermat's theorem for exponent 3. *Deduced; I do not know how.*
- **Local part (T10 ⇒ D44).** At each prime p, an n-th root z of t ≠ 0, ±1 gets an SL₂(ℤ) matrix with weights w, c, d (D48). These satisfy explicit approximation inequalities (D51).
- **Global part (T2 ⇒ D43, 15,917 of the 19,805 steps).** For every totally complex Galois number field K and every configuration s, the weighted sum over places of the local contributions is bounded (D46). This rests on a large framework:
  - limits along ultrafilters of p-adic structures (D242, D257)
  - archimedean "metrics" (D124, D170, T110–T122)
  - a strong prime number theorem with error term (D557)
  - counting and asymptotic estimates over tensor-type constructions (D521, D1069, D610)
  - a combinatorial "flavor" block (D306, D311, D585, T122–T135) that I cannot interpret.
- **Synthesis (T7: D43 + D44 ⇒ D1 D2).** A global inequality: the sum over primes of g(p)·log p is at most the archimedean height A plus explicit constants (D1).
- **Explicit abc-type corollaries.** These give inequalities for coprime triples where one term is a cube or a fourth power, or else outright size bounds:
  - T12 ⇒ D3
  - T11 ⇒ D4, including max < 2^206 and max < 2^191 in sub-cases
  - T13 ⇒ D5, including (4,4,4) < 2^74, (7,3,3) < 2^112, and an inequality for (3,5,6)
- **Finite computations.**
  - T4 (D91): u⁴ + v³ = z⁷ has no solution up to 2^240, using an explicit invariant-theory and reduction set-up (D93: invariants of weights 4, 6, 14, 21 with a syzygy).
  - T78 (D290/D292): no y² = x³ + z^(2m+1) in a bounded range, apparently through a 1,100-case enumeration (T161).
- **Case theorems.**
  - T8 handles (3,3,k).
  - T5 handles (3,4,5).
  - T3 handles (3,4,k), using D5, D3, D4, D91 and T78.
  - T6 handles the general case.
  - T1 assembles them through T9.

**4. Type of proof**

Contradiction (no primitive solution exists), split into cases on the exponents. The core is a heavy analytic and arithmetic inequality, closed off by explicit bounds and finite computer verification.

**5. Decisive ideas**

1. **The global-local height inequality D1 D2 (T7).**
   - What it says: the p-adic closeness measures, summed over all primes, cannot exceed what the complex size of the numbers allows.
   - Without it: nothing bounds the solutions. Every exponent case (T8, T11, T12, T13) takes it as its only hypothesis.
   - Not technical: it is the step that turns a Diophantine equation into a size bound.
2. **The global statement D43 (T2).**
   - What it says: for every suitable number field, the weighted sum of local contributions is bounded (D46).
   - Without it: T7 has nothing to combine the local data with. It carries about 80% of the steps.
   - Not technical: it is the new arithmetic engine. I cannot reconstruct its internal mechanism; ultrafilter limits, the prime number theorem and tensor-power asymptotics are visible.
3. **The local p-adic statement D44 (T10).**
   - What it says: near roots of unity, each prime yields matrix data with controlled weights. This is what attaches the equation's shape (cube or fourth root, w² + e·w + 1 = 0) to the general inequality.
   - Without it: the general inequality cannot be applied to the triples coming from a solution.

Discarded as a group:
- The 40 small-step candidates (T146, T1205, T1277, T1303, T1334, T1443, T1474, …). They are internal estimates of the D43 and D119 machinery: limits, comparison inequalities, existence of auxiliary structures.
- The finite searches (T4, T78). They are indispensable but mechanical.
- The reduction T9. It is elementary.

**6. Certainty**

- Read directly, certain:
  - the statement of T1
  - the case split and the dependency graph
  - the contents of D25, D87, D95, D3, D4, D5, D91, D290, D44, D45/D46, D557
- Deduced, fairly confident:
  - the "local p-adic plus global ⇒ height inequality" reading of T7
  - the role of the cube and fourth roots of unity
  - that the 2^k bounds are closed by computation
- Deduced, low confidence:
  - what D43 means conceptually (Arakelov-like, slope-like or Thue–Siegel-like)
  - how the small cases (3,3,3), (3,3,4), (3,4,4) are handled
  - how T6 removes the leftover range (4,4,4) < 2^74
- I do not know:
  - the content of the "flavor" block (D306, D585 look like a lower bound on tensor or bilinear decompositions)
  - where the class instances D114, D115, D120 and D121 are proved
  - the proofs themselves, which are absent from the sheets

**7. Recognition**

I recognise the statement as Beal's conjecture. As far as I know it is an open problem, so I know no proof to compare with. That made me cautious: I describe the architecture the sheets show and do not vouch for its mathematical content. The local pieces recall the hypergeometric and Thue–Siegel methods (effective approximation of n-th roots near roots of unity) and effective abc-type bounds, followed by computer searches, as in Poonen–Schaefer–Stoll for x² + y³ = z⁷. I recognise no known method for the global part D43.

</details>

<details>
<summary>Names behind the codes of the English answer</summary>

| Code | Name |
|---|---|
| D1 | `Beal.Cyclic.Global` |
| D2 | `Beal.Cyclic.Shape.Local` |
| D3 | `Beal.Cyclic.DegreeSix` |
| D4 | `Beal.Cyclic.DegreeTwelve` |
| D5 | `Beal.Cyclic.RationalBounds` |
| D9 | `Beal.Cyclic.Shape.Root` |
| D25 | `Beal.PrimitiveSum` |
| D43 | `Beal.Spectral.SpectralInequality` |
| D44 | `Beal.Cyclic.LocalBridge` |
| D45 | `Beal.Spectral.Input` |
| D46 | `Beal.Spectral.Input.Bound` |
| D48 | `Beal.Spectral.Flag` |
| D51 | `Beal.Cyclic.Credible` |
| D87 | `Beal.Exclude` |
| D91 | `Beal.Klein.HeightExclusion` |
| D93 | `Beal.Klein.PhysicalTheory` |
| D95 | `Beal.ReducedExponent` |
| D114 | `Beal.Cone.Costs` |
| D115 | `Beal.Bose` |
| D119 | `Beal.JetAPI` |
| D120 | `Beal.Degree.PenaltyTheory` |
| D121 | `Beal.UnivBose` |
| D124 | `Beal.Gauss.System` |
| D170 | `Beal.Gauss.Core` |
| D242 | `Beal.ScaledModel` |
| D257 | `Beal.LocalModel` |
| D290 | `Beal.Mordell.Problem` |
| D292 | `Beal.Mordell.Exclusion` |
| D306 | `Transcendence.Tensor.Diagonal.Flavor` |
| D311 | `Transcendence.Tensor.Diagonal.Scale` |
| D521 | `Beal.Width.API` |
| D557 | `Beal.PrimeEstimate.Result` |
| D585 | `Transcendence.Tensor.Diagonal.CrossingRule` |
| D610 | `Beal.WindowPrice.SensorFormula` |
| D1069 | `Beal.Width.Pricing` |
| F5 | `field:hbulk` |
| F6 | `field:h33` |
| F7 | `field:h345` |
| F8 | `field:h34` |
| T1 | `Beal.conjecture` |
| T2 | `Beal.Spectral.inequality` |
| T3 | `Beal.Mordell.exclude34` |
| T4 | `Beal.Klein.finite347` |
| T5 | `Beal.Edwards.exclude345` |
| T6 | `Beal.Pair.exclude` |
| T7 | `Beal.Cyclic.global_of_spectral` |
| T8 | `Beal.exclude33k` |
| T9 | `Beal.conjecture_of_signature_families` |
| T10 | `Beal.Cyclic.localBridge` |
| T11 | `Beal.Cyclic.degreeTwelve_of_global` |
| T12 | `Beal.Cyclic.degreeSix_of_global` |
| T13 | `Beal.Cyclic.rationalBounds` |
| T78 | `Beal.Mordell.finite` |
| T105 | `Beal.exclude334` |
| T108 | `Beal.exclude333` |
| T110 | `Beal.Gauss.exists_core` |
| T122 | `ExtendedRiemannHypothesis.Price.Height.noCrossing` |
| T135 | `Transcendence.Tensor.Diagonal.CompressionImpliesPhaseA.assemblyStep` |
| T146 | `Beal.Calibration.Tree.calibrate` |
| T161 | `Beal.Mordell.exclusion` |
| T1205 | `Beal.WindowPrice.Mux.Schedule.Run.bracket_of_cost` |
| T1277 | `Beal.Calibration.Tree.selection` |
| T1303 | `Beal.Segre.thermal` |
| T1334 | `Beal.WindowPrice.Mux.transmit` |
| T1443 | `Beal.Degree.Trial.gain` |
| T1474 | `Beal.Calibration.Taper.cold` |

</details>

<details>
<summary>French, with names</summary>

##### 1. Ce que la preuve établit

**En langage courant.** Prenons trois puissances entières, chacune d'exposant au moins 3, telles que a^x + b^y = c^z. Alors a, b et c ont forcément un facteur premier commun. C'est la conjecture de Beal.

**Précisément** (fiche `Beal.conjecture`, lu directement) : pour a, b, c > 0, x, y, z ≥ 3 et a^x + b^y = c^z, il existe p premier avec p | a, p | b et p | c. Axiomes : les trois standards de Lean.

##### 2. Idée centrale

On raisonne par l'absurde. On suppose une solution sans facteur commun. Ses trois termes sont alors des nombres « puissants » (chaque premier y apparaît au moins à la puissance 3, 4, 5…) premiers entre eux, avec A = B + C. Une grande inégalité de hauteurs, de type abc et explicite, montre que de tels triplets ne peuvent pas être grands : on obtient des bornes chiffrées (2^74, 2^112, 2^206, 2^240…). Sous ces bornes, des calculs finis et des descentes classiques éliminent tout ce qui reste (déduit, certitude élevée).

##### 3. Plan

1. **Réduction aux signatures** (`conjecture_of_signature_families`, lu).
   - `Exclude i j k` veut dire : aucun triplet `PrimitiveSum` (positifs, premiers entre eux deux à deux, l'un égal à la somme des deux autres) de la forme (a^i, b^j, c^k).
   - `ReducedExponent` : un exposant premier ≥ 3, ou égal à 4.
   - Déduit : tout exposant ≥ 3 a un diviseur de ce type. On trie i ≤ j ≤ k, ce qui est possible car `PrimitiveSum` est symétrique.
   - Les cas (3,3,3), (3,3,4) et (3,4,4) sont traités à part, par des étapes sans fiche.
   - Restent les familles (3,3,k) avec k ≥ 5, (3,4,5), (3,4,k) avec k ≥ 7, et le « gros » des cas (i ≥ 4 ou j ≥ 5).
2. **Inégalité spectrale** (`Spectral.inequality`, 15 917 étapes, soit 80 % de la preuve, lu).
   - Pour tout corps de nombres galoisien totalement complexe et toute « entrée » (une paire d'entiers algébriques, des drapeaux locaux faits d'une matrice de SL2(ℤ) et de poids, une matrice de conjugués de Galois), une somme pondérée sur les places finies est majorée par une quantité archimédienne.
   - Elle repose sur `Gauss.existence`, `Calibration`, `Jets`, `NeutralSubstitution`, et sur `PrimeEstimate.Result`, une forme du théorème des nombres premiers avec terme d'erreur de type de la Vallée Poussin.
3. **Pont cyclique** (`Cyclic.LocalBridge` et `global_of_spectral`, lu).
   - Deux « formes » : `square` (n = 2, w² + 1 = 0) et `hex` (n = 3, w² + w + 1 = 0).
   - Avec z^n = a/b et la ligne (1 − z, w − (−w − e)z), chaque premier p fournit un « gain local » : c'est `LocalBridge`, en p-adique.
   - Le résultat est `Global` : la somme des gains sur les premiers est au plus A + δ + budget(q).
4. **Bornes explicites** (`DegreeSix`, `DegreeTwelve`, `RationalBounds`, lu). Ce sont des inégalités de type abc pour des sommes de nombres puissants, par exemple :
   - trois nombres 4-puissants ⇒ max < 2^74 ;
   - (7, 3, 3)-puissants ⇒ max < 2^112 si max(U, V) ≤ 2T ;
   - (3, 4, 4)-puissants ⇒ max < 2^206.
5. **Fermeture cas par cas** (lu ; le contenu exact de chaque étape est déduit).
   - Gros des cas : `Pair.exclude`, plus un calcul exhaustif `Pair.Ranges.verified` (crible « Wheel », bisection) sur les exposants ≤ 103 et les valeurs ≤ 2^74 à 2^102.
   - (3,3,k) : directement depuis `Global`.
   - (3,4,5) : `Edwards.exclude345`, une descente avec une recherche finie.
   - (3,4,k) avec k ≥ 7 :
     - courbes de Mordell y² = x³ + z^(2m+1), ramenées à des formes cubiques binaires F(t) = |disc|^m ;
     - 940 morceaux de calcul (`Mordell.exclusion`) ;
     - pour k = 7, `Klein.finite347` : les covariants de Klein, de degrés 4, 6, 14 et 21, avec un crible jusqu'à 2^240.

##### 4. Type de preuve

C'est une preuve par l'absurde (`Exclude` est une négation), avec une analyse de cas sur les exposants. Chaque cas combine des inégalités analytiques et arithmétiques (hauteurs, places p-adiques) et un calcul fini exhaustif certifié.

##### 5. Idées décisives

1. **`Spectral.inequality`** : une inégalité locale-globale sur les places d'un corps de nombres. Sans elle, il n'y a aucune borne, donc aucune réduction au fini. Ce n'est pas une étape technique : c'est le seul ingrédient qui contrôle des solutions de taille arbitraire, et il porte 80 % des étapes.
2. **`Cyclic.LocalBridge` et `Global`** : le pont entre le problème et l'inégalité. Le rapport a/b est vu comme une puissance n-ième dans un corps cyclotomique (ℚ(i) ou ℚ(ζ3)), et la « puissance » de chaque premier devient un gain local mesurable. Sans ce pont, l'inégalité spectrale ne dit rien sur Beal. C'est le choix de modélisation de la preuve, pas un simple calcul.
3. **Les bornes chiffrées `DegreeSix`, `DegreeTwelve` et `RationalBounds`** : elles transforment une inégalité de hauteurs en plafonds numériques. Sans constantes explicites, les vérifications finies (Pair, Mordell, Klein) n'auraient pas de domaine à couvrir.

**Candidates écartées en bloc** :
- presque toute la deuxième partie (`Calibration.*`, `WindowPrice.Mux.*`, `Segre.*`, `Width.*`, `Jets.FlagOverlap`, `Degree.*`, `Transcendence.Tensor.Diagonal.*`) : des engrenages internes de l'inégalité spectrale, que je ne sais pas hiérarchiser ;
- `Cyclic.Bridge.single_bound` : la version à un seul corps de l'idée 2 ;
- `NeutralSubstitution.selection` et `auxiliary`, qui choisissent de grands premiers p via le théorème des nombres premiers : elles pourraient être importantes, mais je ne peux pas en juger ;
- la réduction aux signatures : classique.

##### 6. Lu ou déduit, et certitude

- Énoncés, dépendances, définitions de `Exclude`, `Global`, `LocalBridge`, des bornes, de `Mordell.Problem`, de `Klein.HeightExclusion` et de `Pair.Ranges.Run` : **lu**, certitude élevée.
- L'interprétation « abc pour nombres puissants » : **déduit** de la forme des bornes, certitude bonne.
- Ce que l'inégalité spectrale mesure réellement, comment elle se démontre, et le rôle de `Bose`, `Cone.Costs`, `Profiles` et `Gauss` : **je ne sais pas**.
- Les noms internes (`ExtendedRiemannHypothesis.*`, `Transcendence.Schanuel.*`) ne correspondent pas aux énoncés célèbres. Par exemple, `NoCrossing` veut dire « ¬ CrossingRule ». Je n'en tire rien.
- Le traitement de (3,3,3), (3,3,4) et (3,4,4) : pas de fiche, donc **je ne sais pas**.
- Les fiches ne permettent pas de vérifier que la preuve compile, ni qu'aucune définition n'est vide ou trivialement satisfaite.

##### 7. Résultats connus

- Je reconnais la conjecture de Beal. **À ma connaissance, elle est ouverte.** Les bornes `RationalBounds` et `DegreeTwelve` seraient à elles seules des avancées majeures, de force abc explicite.
- Je reconnais aussi des méthodes classiques : réduction aux exposants premiers ou égaux à 4, courbes de Mordell et formes cubiques, covariants de Klein pour (2,3,7), descente pour (3,4,5).
- Effet sur ma réponse : ces souvenirs m'ont aidé à nommer les blocs de fin (Mordell, Klein, Edwards). Ils m'ont surtout fait signaler qu'il faut une vérification indépendante avant de croire le résultat. Je n'ai pas inventé le contenu de l'inégalité spectrale : il m'est inconnu.

Fichier lu : fiches.md

</details>

<details>
<summary>French, masked names</summary>

**1. Ce que la preuve établit**
En langage courant : si une puissance plus une autre puissance donnent une troisième puissance, avec trois exposants au moins égaux à 3, alors les trois bases ont un facteur premier commun.

Précisément (T1, lu dans la fiche) : pour a, b, c > 0 et x, y, z ≥ 3 avec a^x + b^y = c^z, il existe un premier p qui divise a, b et c. C'est exactement la conjecture de Beal. La fiche ne liste que les axiomes standards de Lean, sans `sorryAx`.

**2. Idée centrale**
Une inégalité générale de type « hauteur » : un point de la droite projective sur un corps de nombres ne peut pas être proche de certaines positions en trop de nombres premiers à la fois. La preuve la spécialise aux sommes de nombres « k-puissants » : chaque premier qui les divise y figure au moins à la puissance k. On en tire des bornes explicites sur la taille des solutions. Les cas restants sont bornés, puis exclus par calcul. C'est une déduction de ma part, certitude moyenne.

**3. Plan**
- **A. T2 prouve D43**, soit environ 16 000 des 19 805 étapes (lu).
  - Énoncé : pour tout corps de nombres galoisien totalement complexe K et toute donnée s, on a l'inégalité D46. La donnée s comprend un point x de O_K², des données locales à chaque place et ses conjugués de Galois.
  - D46 : la somme sur les places de termes locaux est bornée par un terme global.
  - Chaîne lue : T91 fournit une structure adélique S qui vérifie D125. Viennent ensuite T96, puis T97, qui donne un objet de type D117 K. T92, T94 et T99 s'appliquent à cet objet. T94 utilise D557, des formes fortes du théorème des nombres premiers.
  - L'assemblage final de D46 passe par T98 et T100 à T104, qui n'ont pas de fiche : je ne sais pas comment il se fait.
- **B. T10 prouve D44**, une analyse locale p-adique de z^n = t, où w² + e·w + 1 = 0.
  - D7 a deux variantes : n = 2 et n = 3.
  - Je les lis comme le cadre de Gauss (le nombre i) et celui d'Eisenstein (la racine cubique de l'unité). C'est une déduction, certitude moyenne.
- **C. T7 combine D43 et D44** et obtient `D1 D2`, une borne explicite sur la somme des g(p)·log p (lu). T1444 fait la jonction sur un corps de nombres : sa conclusion a la même forme que celle de D1.
- **D. T11, T12 et T13 tirent de `D1 D2`** les bornes D3, D4 et D5.
  - Ce sont des bornes numériques sur les triplets A + B = C premiers entre eux, formés de nombres k-puissants (D25 et D28).
  - Exemple lu : pour (4,4,4), le plus grand terme est inférieur à 2^74.
- **E. Cas par signature d'exposants** :
  - T5 : (3,4,5).
  - T6 : tous les (i,j,k) dont les exposants sont premiers ou égaux à 4, avec i ≥ 4 ou j ≥ 5.
  - T8 : (3,3,k) avec k premier ≥ 5, directement depuis `D1 D2`.
  - T3 : (3,4,k) avec k premier ≥ 7. Il ajoute deux vérifications bornées :
    - T4 : pas de solution à u⁴ + v³ = z⁷ sous 2^240 ;
    - T78 : pas de solution à y² = x³ + z^(2m+1) dans un domaine borné. T78 s'appuie sur T161 et ses 940 lemmes sur des formes binaires (D292).
- **F. T9 fait la réduction élémentaire.**
  - Sans premier commun, les trois termes sont premiers entre eux.
  - Chaque exposant ≥ 3 a un diviseur qui est un premier ≥ 3 ou 4 (D95).
  - On trie ensuite les exposants.
  - Les cas (3,3,3), (3,3,4) et (3,4,4) ne sont pas couverts par les hypothèses F5 à F8 de T9. Ils passent par T105 à T108, sans fiche : je ne sais pas comment.

**4. Type de preuve**
- Au niveau haut, la preuve est directe : disjonction de cas sur les exposants, inégalités explicites, vérification bornée.
- L'absurde n'apparaît que localement : D87 (« aucun triplet ») et D233 (« D585 est faux »).
- Comment T5 et T6 se ferment n'est pas dans les fiches.

**5. Idées décisives**
1. **D43 (T2).**
   - En clair : une inégalité globale d'approximation diophantienne sur la droite projective, valable sur tout corps de nombres galoisien totalement complexe.
   - Sans elle, il n'y a aucune borne effective : tout le reste en découle.
   - Ce n'est pas une étape technique : c'est le contenu arithmétique neuf.
   - Les fiches montrent un appareil inhabituel : ultrafiltres, corps p-adiques algébriquement clos, mesures, un paramètre `flavor`, des classes D114 à D121, et D585, qui ressemble à une borne sur le rang d'un tenseur. Je n'ai pas interprété cet appareil.
2. **`D1 D2` (T7, via T1444).**
   - En clair : la traduction de D43 en une borne concrète sur les premiers en jeu, pour un rapport a/b dont une racine n-ième est liée à i ou à la racine cubique de l'unité.
   - Sans elle, D43 ne touche pas l'équation.
   - C'est le pivot : quatre branches en dépendent (T8, T11, T12, T13).
3. **Les bornes D3 à D5 sur les nombres k-puissants.**
   - En clair : une somme de nombres très puissants et premiers entre eux reste petite.
   - Elles rendent chaque signature bornée, donc traitable par calcul.
   - Le choix est conceptuel, pas technique : énoncer l'inégalité pour les nombres k-puissants plutôt que pour les puissances exactes.

Candidates écartées en bloc :
- Toutes les candidates de la deuxième partie, sauf T1444, sont internes à T2.
- Elles relèvent de trois familles :
  - inégalités de passage à la limite ou par ultrafiltre (T1303, T1205, T1314, T1334, T1443, T1474, etc.) ;
  - choix de grands premiers par le théorème des nombres premiers (T1175, T1262, T1307, etc.) ;
  - énoncés d'existence « pour presque tout g » et lemmes sur `flavor` (T146, T1277, T1409, T1116, T1294, etc.).
- Raison : ce sont des maillons de comparaison dont l'énoncé n'a pas de sens lisible hors de cet appareil. Je ne peux pas y repérer l'idée qui débloque.

**6. Lu ou déduit**
- Lu, certitude forte : T1, la chaîne T2/T10/T7, D3 à D5, D25, D28, D87, D91, D290, le découpage de T9.
- Déduit, certitude moyenne : la lecture Gauss/Eisenstein de D7 ; D46 comme inégalité de type hauteur.
- Je ne sais pas :
  - comment D46 est assemblé ;
  - ce qui prouve D557 et les classes D114, D115, D120 et D121. T2 n'a aucune hypothèse, donc quelque chose les établit ;
  - les constructeurs de D2, D26 et D27, donc les coefficients de D3 ;
  - comment sont traités (3,3,3), (3,3,4) et (3,4,4) ;
  - comment T5 et T6 se ferment ;
  - le rôle de D585.

**7. Reconnaissance**
- T1 est la conjecture de Beal, ouverte à ma connaissance. Plusieurs signatures traitées ici ne sont pas résolues pour tout p dans la littérature que je connais, notamment (3,3,p) et (3,4,p). Si la vérification Lean passe vraiment, ce serait un résultat majeur. Les fiches ne permettent pas d'en juger.
- D93 a des poids 4, 6, 14 et 21, avec une relation qui exprime un carré, en degré 42. Cela ressemble aux invariants de Klein de la quartique de Klein, liée à la signature (2,3,7). T4 s'en servirait pour u⁴ + v³ = z⁷.
- La reconnaissance m'a donné le nom du théorème et l'hypothèse de la quartique de Klein. Le plan vient des fiches.

</details>

<details>
<summary>Names behind the codes of the French answer</summary>

| Code | Name |
|---|---|
| D1 | `Beal.Cyclic.Global` |
| D2 | `Beal.Cyclic.Shape.Local` |
| D3 | `Beal.Cyclic.DegreeSix` |
| D4 | `Beal.Cyclic.DegreeTwelve` |
| D5 | `Beal.Cyclic.RationalBounds` |
| D7 | `Beal.Cyclic.Shape` |
| D25 | `Beal.PrimitiveSum` |
| D26 | `Beal.Cyclic.ShortWeight` |
| D27 | `Beal.Cyclic.LongWeight` |
| D28 | `Beal.Full` |
| D43 | `Beal.Spectral.SpectralInequality` |
| D44 | `Beal.Cyclic.LocalBridge` |
| D46 | `Beal.Spectral.Input.Bound` |
| D87 | `Beal.Exclude` |
| D91 | `Beal.Klein.HeightExclusion` |
| D93 | `Beal.Klein.PhysicalTheory` |
| D95 | `Beal.ReducedExponent` |
| D114 | `Beal.Cone.Costs` |
| D115 | `Beal.Bose` |
| D117 | `Beal.WindowPrice.System` |
| D120 | `Beal.Degree.PenaltyTheory` |
| D121 | `Beal.UnivBose` |
| D125 | `Beal.Gauss.System.Valid` |
| D233 | `Transcendence.Tensor.Diagonal.NoCrossing` |
| D290 | `Beal.Mordell.Problem` |
| D292 | `Beal.Mordell.Exclusion` |
| D557 | `Beal.PrimeEstimate.Result` |
| D585 | `Transcendence.Tensor.Diagonal.CrossingRule` |
| F5 | `field:hbulk` |
| F8 | `field:h34` |
| T1 | `Beal.conjecture` |
| T2 | `Beal.Spectral.inequality` |
| T3 | `Beal.Mordell.exclude34` |
| T4 | `Beal.Klein.finite347` |
| T5 | `Beal.Edwards.exclude345` |
| T6 | `Beal.Pair.exclude` |
| T7 | `Beal.Cyclic.global_of_spectral` |
| T8 | `Beal.exclude33k` |
| T9 | `Beal.conjecture_of_signature_families` |
| T10 | `Beal.Cyclic.localBridge` |
| T11 | `Beal.Cyclic.degreeTwelve_of_global` |
| T12 | `Beal.Cyclic.degreeSix_of_global` |
| T13 | `Beal.Cyclic.rationalBounds` |
| T78 | `Beal.Mordell.finite` |
| T91 | `Beal.Gauss.existence` |
| T92 | `Beal.Calibration.calibrate` |
| T94 | `Beal.NeutralSubstitution.rule` |
| T96 | `Beal.WindowPrice.sensorFormula` |
| T97 | `Beal.WindowPrice.from_inputs` |
| T98 | `Beal.Cone.costs` |
| T99 | `Beal.SpectralBound.source` |
| T100 | `Beal.PrimeEstimate.result` |
| T104 | `Beal.univBose` |
| T105 | `Beal.exclude334` |
| T108 | `Beal.exclude333` |
| T146 | `Beal.Calibration.Tree.calibrate` |
| T161 | `Beal.Mordell.exclusion` |
| T1116 | `Transcendence.Tensor.Diagonal.Host.Sim.Session.diagonal` |
| T1175 | `Beal.NeutralSubstitution.selection` |
| T1205 | `Beal.WindowPrice.Mux.Schedule.Run.bracket_of_cost` |
| T1262 | `Beal.NeutralSubstitution.auxiliary` |
| T1277 | `Beal.Calibration.Tree.selection` |
| T1294 | `Transcendence.Tensor.Diagonal.CompressionImpliesPhaseA.stepFlavor` |
| T1303 | `Beal.Segre.thermal` |
| T1307 | `Beal.NeutralSubstitution.admits_one` |
| T1314 | `Beal.Width.Run.step` |
| T1334 | `Beal.WindowPrice.Mux.transmit` |
| T1409 | `Beal.Calibration.SweepData.cold_bound` |
| T1443 | `Beal.Degree.Trial.gain` |
| T1444 | `Beal.Cyclic.Bridge.single_bound` |
| T1474 | `Beal.Calibration.Taper.cold` |

</details>
