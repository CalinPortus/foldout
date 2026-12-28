# Blind test 2: The abc conjecture

Run on 2026-12-28. Protocol, findings and limits: [blind tests](../blind-tests.md).

- Statement: For every exponent above 1, c is larger than the radical of abc raised to that exponent in finitely many cases only.
- Main theorem of the test: `OAI.NumberTheory.ABC.abc`
- Steps: 9,833
- Sheets given: 48
- Answer key taken from: the paper, "Outline of the direct proof"
- French pass, with names: 115 k tokens, 2 min 0 s
- French pass, masked names: 135 k tokens, 3 min 1 s
- English pass, with names: 153 k tokens, 1 min 13 s
- English pass, masked names: 126 k tokens, 2 min 18 s
- Model: Claude Opus 5.5 for the French pass, Claude Opus 5.5 and 5.6 for the English pass

## Result

`yes`: found. `partly`: found without the detail. `no`: missed.

The points come from the answer key, written before the answers were read. Some are grouped or reworded. Full key: below.

| Point of the plan | French, names | French, masked | English, names | English, masked |
|---|---|---|---|---|
| By contradiction: a long list of counterexamples of very different sizes | yes | yes | yes | yes |
| Pivot: the system they would give cannot exist, `finite_obstruction` | yes | yes | yes | yes |
| End: a "price" rises at each step and is bounded | yes | yes | yes | partly |
| Separate part that builds the price, `noCrossing` | yes | yes | yes | yes |
| Matrices made from each counterexample, with a gain due to the small radical | partly | partly | partly | partly |
| Polynomials modulo infinitely many primes | partly | yes | partly | partly |
| From these polynomials to the "transport" | partly | partly | partly | partly |
| How these polynomials are built | partly | no | partly | no |
| Why the price rises: the target repeated at several positions | no | no | no | no |

## What the agents found, French pass

- If abc is false, there is a long list of counterexamples of very different sizes.
- They give an object, the "transport", on which a "price" rises at each step.
- The price is bounded: no such object.
- The price exists because a "crossing" cannot be simulated cheaply. Both agents rebuilt that argument: a function that differs from every simple function.

## What they missed, French pass

- The idea that makes the price rise: repeat the target at several positions.
- How a counterexample is coded into matrices.

## English pass

- Same steps, same questions, same points. Sheets, questions and answers in English.
- English masked version: names in plain text are no longer masked, names in code are masked better. The codes differ from the French version.
- Third row: the English masked agent sees the rise. It says that it does not know how the contradiction closes.

## Reliability

- Third row: both agents deduced the end, no sheet states it.
- How the polynomials are built: the agent with names guessed a part from the names.
- The agent with names read the last 1,600 lines of sheets in part.
- A few names escaped the mask. The masked agent lists them.
- Both recognised the statement, not the method.
- The agents were told to open one file and nothing else. The list of the files they opened was checked after the test.
- One AI wrote the key and marked the answers. No mathematician checked the marks.

## Steps given

<details>
<summary>48 sheets</summary>

- `abc`
- `Rational.Probes.radical_pos`
- `abc.variants.lt_constant_mul`
- `finite_obstruction`
- `Cost.no_transport`
- `Cost.prices`
- `HeightPrice.exists_price`
- `ExtendedRiemannHypothesis.Price.Height.heightObstruction`
- `ExtendedRiemannHypothesis.Price.Height.noCrossing`
- `Assembly.reduction`
- `Assembly.assembly`
- `Rational.reduction`
- `Rational.forbidden`
- `Transcendence.Tensor.Diagonal.PatchImpliesCompression.assemblyStep`
- `Transcendence.Tensor.Diagonal.PatchImpliesCompression.stepFlavor`
- `Transcendence.Tensor.Diagonal.Grammar.Params.Plan.compress`
- `Transcendence.Tensor.Diagonal.Host.assemblyStep`
- `Transcendence.Tensor.Diagonal.Host.stepFlavor`
- `Transcendence.Tensor.Diagonal.Grammar.Params.Plan.advance`
- `Transcendence.Tensor.Tropical.assemblyStepBlock`
- `Transcendence.Tensor.WireGeometry.PriceGeometry.assemblyStep`
- `Transcendence.Tensor.WireGeometry.FieldLogPrice.laws`
- `Transcendence.Tensor.Diagonal.CrossingImpliesPatch.assemblyStep`
- `Transcendence.Tensor.WireGeometry.shifted`
- `Transcendence.Tensor.Diagonal.Recut.assemblyStep`
- `Transcendence.Tensor.Diagonal.Recut.stepFlavor`
- `Transcendence.Tensor.RobustPrice.assemblyStep`
- `Transcendence.Schanuel.Cube.of_estimates`
- `Polar.polar`
- `Transcendence.Tensor.Diagonal.CompressionImpliesPhaseA.assemblyStep`
- `Transcendence.Tensor.Diagonal.CompressionImpliesPhaseA.stepFlavor`
- `Transcendence.Tensor.Diagonal.PhaseA.final`
- `Transcendence.Schanuel.Cube.Challenge.wins`
- `ExtendedRiemannHypothesis.Envelope.thermalize`
- `Cost.price_jump`
- `Transcendence.Tensor.Diagonal.Host.Sim.Session.diagonal`
- `Decoder.decoder`
- `Transcendence.Tensor.hasAmplifiers`
- `Transcendence.Schanuel.TensorPrice.of_estimates`
- `Transcendence.Schanuel.TensorHeight.HeightObstruction.of_estimates`
- `Transcendence.Tensor.Diagonal.Host.verifier_count`
- `Transcendence.Schanuel.TensorHeight.fence_square`
- `ExtendedRiemannHypothesis.Envelope.Setting.exists_wire_tight`
- `Transcendence.Shared.SpectralBooks.Fermion.laurentCrossingIdentity`
- `Transcendence.Tensor.Diagonal.Host.state_count`
- `Transcendence.Schanuel.Cube.Challenge.Ready.good`
- `Transcendence.Tensor.Robust.Book.amplifies`
- `Transcendence.Tensor.Diagonal.Host.passed_iff`

</details>

## Answer key

<details>
<summary>Full key, translated from French</summary>

Points to find (set before the answers, from "Outline of the direct proof")

- 1. Contradiction: if abc is false, a long list of counterexample triples with widely spaced heights.
- 2. Three integer matrices ("probes") per triple, which carry a local gain due to the radical being too small.
- 3. Polynomials on Witt vectors modulo p (certificates), for infinitely many p.
- 4. Pivot: finite obstruction, such a system cannot exist.
- 5. Construction of the certificates: dimension count, vanishing, digits.
- 6. Polarisation, decoder, transport: go from the certificates to matrices in characteristic zero.
- 7. Geometric functional on tensors ("price"); on a long list, one step costs little.
- 8. Repeat the target among m positions: the gain in log m contradicts the bound; final contradiction.
- 9. The existence of the functional comes from an adelic comparison (separate block, noCrossing).

</details>

## Answers of the agents

- Original texts, not translated: the French pass answered in French. Local file paths shortened, headings resized.
- The answers may hold errors. They are kept as they are.

<details>
<summary>English, with names</summary>

**1. What is established**

In everyday language: when a + b = c with no common factors, c can only rarely be much bigger than the product of the distinct primes dividing abc. This is the abc conjecture.

Precisely (`ABC.abc`, read directly): for every ε > 0, the set of triples (a, b, c) of positive integers that are pairwise coprime, with a + b = c and rad(abc)^(1+ε) < c, is finite. `radical n` is the product of the distinct prime factors of n, which is the standard definition. The listed axioms are Lean's standard three. The main theorem follows from the constant form `lt_constant_mul`: c < K·rad(abc)^(1+ε). That form comes from `ABC.Conjecture` (c ≤ K·rad^(1+ε), with only a and b assumed coprime) through `Rational.reduction`, once `FiniteObstruction` is proved.

**2. Central idea, in everyday language**

Assume there are many "bad" triples, whose radical is too small. Pick a few of them whose sizes grow very fast. From them, build an arithmetic object: "probe data" over a number field, certified modulo infinitely many primes. Then show that such an object cannot exist. A hidden "price" (a height-like measure) would have to rise by a fixed amount at every step while staying bounded. That price is itself built from a lower-bound result on tensor/circuit complexity, proved by a diagonal argument.

**3. Plan**

- **A. Reduction from abc to a forbidden configuration** (`Rational.forbidden`, `Rational.of_forbidden`).
  - A triple is `Bad` when log c ≥ k³ and log rad ≤ (1 − 100ε)·log c.
  - `Forbidden` says: at a large enough scale (k ≥ exp(s^225), k a power of 2), there is no sequence of P.length bad triples whose heights grow geometrically (`Spaced`).
  - `of_forbidden` turns this into the abc statement. Presumably infinitely many bad triples would let one pick such a sequence.
  - `forbidden` derives it from `FiniteObstruction`. It uses `probeLemma`, `splitLemma`, `Count.auxBound`, `Zero.badBound`, `Vanishing.stability` and `target_of_aux_bad`. The names suggest the Thue–Siegel–Roth pattern: build an auxiliary object with a counting bound, force it to vanish, then use a zero estimate. This is deduced from the names only; the proofs are absent.
- **B. `FiniteObstruction`.** For any scale σ, seed and number field K, `seed.GivesProbes K` is false. GivesProbes means: probe data with heights T·H_i, polynomially many rows and columns, and certificates (`HasCert`) modulo infinitely many primes p.
  - `Assembly.reduction`: NoTransport ⇒ FiniteObstruction.
  - `Assembly.assembly` (Spec): from probes, build `Cost.Data` that "wins" at every index, is `Tall` for any h₀, and is `Decodable` (residues of size ≤ p^e for infinitely many p).
  - The ingredients are `Polar.polar` (Witt-vector polarisation), `Decoder.decoder`, the `Transport` box theorems and `networksExist`.
- **C. `Cost.NoTransport`.** Data that wins everywhere, is tall and is decodable does not exist. It combines:
  - `Cost.prices`: a `ColdPrice` H exists that satisfies `Menu` and `Recovery`.
  - `price_jump`: under those conditions, H(U_{i+1}) > H(U_i) + 1/m* for every i ≥ 1.
  - `boundSpec`: presumably an upper bound on the price.
  - The jumps add up beyond the bound, so there is a contradiction. This is deduced from the statement shapes.
- **D. Existence of the price** (`HeightPrice.exists_price`). It needs a ColdPrice with a product formula. The inputs are `Envelope.thermalize` (height + tpUpper ⇒ product formula, via a compactness/saturation argument, `exists_wire_tight`) and `heightObstruction`.
- **E. `HeightObstruction`** (a tight, conic profile with a "thermal height"). It is assembled from `TensorPrice.Laws`, `Cube.Amplification`, `RobustPrice` (amplifiers), `WireGeometry.PriceGeometry` (log-price metric laws, the `shifted` cut sizes, a fermionic Wick/Laurent identity) and `BlockObstruction`. The last one needs `NoCrossing`.
- **F. `NoCrossing`, the deepest single block** (3,473 steps of its own).
  - `CrossingRule` would approximate the 4-index identity tensor [x₁=x₃ ∧ x₂=x₄], modulo 2^{Aw}, by at most 2^{w/D} small terms. It is refuted by a chain: Crossing ⇒ Patch ⇒ Compression ⇒ PhaseA, then PhaseB (re-cut).
  - `HostDiagonal` then gives a fast host F with F.val x = 1 + S.val x for every small fast "soup" S. This is a diagonal argument: F differs from each S. PhaseB says S comes within 1/4 of A, which presumably yields the contradiction.

**4. Type of proof**

The overall proof is by contradiction, nested several times: (bad triples ⇒ probes ⇒ cost data ⇒ impossible). It also contains explicit constructions: the auxiliary data, the price H, the host F. At the bottom sit a diagonal argument and an inductive stage-by-stage compression (`Plan.advance`: Stage r ⇒ Stage r+1).

The heart is the chain C to F: proving that the arithmetic object cannot exist, through a monotone "price" whose existence rests on a complexity lower bound. Part A is conventional in shape. The sheets give the main share of steps to `Cost.no_transport` (7,438 of its own, of 9,832) and, inside it, to `HeightPrice.exists_price` (6,769).

**5. Sources and certainty**

| Point | Source | Certainty |
|---|---|---|
| Main statement, abc form, radical definition | read directly | high |
| Implication chain FiniteObstruction ⇒ Conjecture ⇒ abc, and NoTransport ⇒ FiniteObstruction | read directly | high |
| Definitions of Bad, Spaced, Wins, Tall, Decodable, PriceJump, CrossingRule, HostDiagonal, PhaseB | read in the glossary | high |
| Role of each step (Roth-like auxiliary method, telescoping price contradiction, diagonalisation) | deduced from names and statement shapes | medium to low |

What I do not know:
- how `of_forbidden` extracts spaced bad triples;
- what `HasCert` and the probes really encode;
- what `boundSpec` says exactly;
- how a tensor lower bound turns into a height price on a number field;
- why the namespaces are called "ExtendedRiemannHypothesis" and "Schanuel" (they look like labels, not uses of those conjectures as hypotheses; I cannot confirm);
- whether the proofs are sound.

**6. Recognition**

I recognise the statement: it is the abc conjecture of Masser and Oesterlé. As far as I know, it has no generally accepted proof (Mochizuki's claimed proof remains disputed). The plan does not match any proof I know, IUT included. The "tensor/diagonal/host/soup" machinery is unfamiliar to me. So is an unconditional lower bound of this kind.

Only the outer Diophantine part resembles a known method: Thue–Siegel–Roth with a gap principle on sparse sequences. That recognition shaped my reading of part A.

Knowing abc is open made me more cautious overall. A Lean proof that compiles with only standard axioms would be extraordinary. The sheets cannot tell me whether the build was really checked, or whether some auxiliary definition trivialises a step. So I describe the plan as written, without endorsing its correctness.

</details>

<details>
<summary>English, masked names</summary>

**1. What the proof establishes**

In everyday terms: if a + b = c with a, b, c coprime, then c is almost never much larger than the product of the distinct primes dividing abc.

Precisely (T1), with rad(n) = D1(n), the product of the distinct prime factors of n: for every ε > 0, the set of triples (a, b, c) of positive, pairwise coprime integers with a + b = c and rad(abc)^(1+ε) < c is finite. This is the abc conjecture of Masser and Oesterlé. The proof gets it from T2: for every ε > 0 there is a K with c < K·rad(abc)^(1+ε).

**2. Central idea**

It argues by contradiction, in the style of Thue–Siegel–Roth.
- If abc fails, there are infinitely many "good" triples, with log rad ≤ (1−100δ)·log c and c huge.
- From these one picks a chain of such triples whose heights log c grow geometrically.
- The chain is turned into algebraic data over a number field: integer matrices, heights h_i growing by a fixed ratio, and reductions mod primes p.
- A height theory built for this purpose (a product-formula inequality, a Liouville bound for tensor powers, a mod-p reduction axiom) shows such data cannot exist.

**3. Plan**

- **A. T1 from T2 and T3 (rad > 0).** Apply T2 with ε/2. That bounds rad, hence c, so the set is finite. (Deduced, high certainty.)
- **B. T2 from T6 and T7.**
  - T6 is D2: no "seed" D4, over any number field, satisfies D5.
  - T7 is D2 ⇒ D135, which is abc with a constant for coprime a, b.
- **C. T7, from abc triples to seeds.** T55 proves D2 ⇒ D136. D136 says there is no chain of P.length triples with
  - log c ≥ k³,
  - log rad ≤ (1−100δ)·log c,
  - log c_j ≥ D7·log c_i for i < j.
  
  The step from D136 to abc (T56) has no sheet. I suppose it extracts a lacunary chain from infinitely many counterexamples. T57–T65 (no sheets) presumably build a seed with σ = D144(P) from a chain.
- **D. T6, the core contradiction.**
  - T9 is D49 ⇒ D2. Through T46 (D134), a seed satisfying D5 yields, for every h₀, data d satisfying D51 (heights growing by the ratio D7), D52 (heights ≥ h₀·log of the sizes) and D53 (a small mod-p structure for infinitely many p).
  - T8 (D49) says such data cannot exist once h₀ is large. It uses:
    - T10: on every number field there is a height H with D68 (an approximation/stability inequality using the Gaussian width D71) and D69 (mod-p reductions);
    - T11 (D505): with such an H, the height H.A89 increases by more than 1/D11 from each index to the next;
    - T12 and T13 (no sheets) presumably close the contradiction.
- **E. Building H (T10, then T14, then T16 and T17).**
  - T14 (D97) gives H with D96, a product-formula-type inequality summed over places.
  - T17: D482 (a Liouville bound for tensor powers at finite places) and D108 give D96.
  - T16 (D109) is the archimedean part over a subfield of ℂ containing i. It provides a "norm" ρ on complex tensors that is multiplicative, monotone and convex (D112), plus D113: T^⊗n cannot be well approximated by tensors with small conjugates and dyadic denominators.
  - T16 assembles the auxiliary classes, each proved separately:
    - D126 (T29), D127 (T24), D320 (T25), D406 (T27) and D407 (T26);
    - D571, a lattice approximation (transference) statement of Kronecker type, which appears as an assumption of T29 (no sheet shows where it is proved);
    - T28 gives D126 ∧ D407 ⇒ D109.
- **F. T23 (D128 = ¬D342).** D342 would be a small approximate decomposition of the identity 4-tensor on (2^w)^4, with at most 2^(w/D) bounded "contraction" terms, modulo 2^(Aw). T23 refutes it by a chain of implications:
  - D342 ⇒ D154 (T35);
  - D154 ⇒ D155 (T32), using graph-encoding classes (graphs as involutions on half-edges, polynomial-size labellings);
  - D155 ⇒ D455 (T36): an F gives an A within 1/4;
  - D155 ⇒ D396 (T34): A gives B within 1/4, with B satisfying D249 and D250;
  - D245 (T33) gives an F with F(x) = 1 + B(x) for some x;
  - that contradicts |F − B| ≤ 1/2.

**4. Type of proof**

Nested proofs by contradiction, fed by explicit constructions: seeds from triples, data from seeds, a height H. By step count the heart is T8/T10: the existence of the height H and its strict increase along the chain (T6: 8,600 own steps; T8: 7,438). Within it, the tensor Liouville bound (T16, 5,792 steps) and its combinatorial lower bound T23 (3,473 steps) are the largest blocks. The arithmetic reduction (T7, T9) is smaller, about 800 to 1,100 steps each.

**5. Certainty**

Read directly in the sheets:
- the statements of T1, T2, D135, D136, D2, D49, D505, D97, D109 and D128/D342;
- every dependency link above;
- the claim that only the standard axioms are used.

Deduced by me:
- part A (high certainty);
- the meaning of D136 as a "lacunary chain of good triples" (high);
- the role of T11 in the contradiction (medium);
- the closing argument of T23 with the two 1/4-approximations (medium);
- the reading of D67 as a "height" and of D113 as a "Liouville bound for tensor powers" (medium to low).

I do not know:
- how the chain is turned into a seed (T57–T65);
- how T12 and T13 close the contradiction;
- what D5's polynomial congruences really encode;
- the exact meaning of the plane-indexed relations D73 and of D186;
- how D342 links to abc conceptually.

I could not check that the formalization is sound or that its definitions say what their names suggest.

**6. Recognition**

I recognise the statement: the abc conjecture, which as far as I know has no accepted proof. Mochizuki's claim is disputed, and I know of no formalization. I recognise the general method (many approximations with a gap principle, auxiliary constructions, heights and the product formula, à la Roth/Bombieri) but not this proof. Recognising it made me careful not to call the result established. I report only that the sheets present a complete Lean derivation from the standard axioms. I did not use my knowledge to fill the sheetless steps.

</details>

<details>
<summary>Names behind the codes of the English answer</summary>

| Code | Name |
|---|---|
| A89 | `real` |
| D1 | `ABC.radical` |
| D2 | `ABC.FiniteObstruction` |
| D4 | `ABC.Seed` |
| D5 | `ABC.Seed.GivesProbes` |
| D7 | `ABC.Scale.separation` |
| D11 | `ABC.Scale.mstar` |
| D49 | `ABC.Cost.NoTransport` |
| D51 | `ABC.LooseProbeData.Wins` |
| D52 | `ABC.Cost.Data.Tall` |
| D53 | `ABC.Cost.Data.Decodable` |
| D67 | `ExtendedRiemannHypothesis.ColdPrice` |
| D68 | `ABC.HeightPrice.Menu` |
| D69 | `ABC.Cost.Recovery` |
| D71 | `Transcendence.Tensor.Flat.width` |
| D73 | `Transcendence.Tensor.Layout` |
| D96 | `ExtendedRiemannHypothesis.ColdPrice.ProductFormulaAt` |
| D97 | `ABC.HeightPrice.HasPrice` |
| D108 | `ExtendedRiemannHypothesis.ColdPrice.tpUpper` |
| D109 | `Transcendence.Schanuel.TensorHeight.HeightObstruction` |
| D112 | `Transcendence.PeriodRelations.Score.Conic` |
| D113 | `Transcendence.Schanuel.ThermalPrice.Height` |
| D126 | `Transcendence.Schanuel.TensorPrice.Laws` |
| D127 | `Transcendence.Tensor.BlockObstruction` |
| D128 | `Transcendence.Tensor.Diagonal.NoCrossing` |
| D134 | `ABC.Assembly.Spec` |
| D135 | `ABC.Conjecture` |
| D136 | `ABC.Rational.Forbidden` |
| D144 | `ABC.Rational.Param.scale` |
| D154 | `Transcendence.Tensor.Diagonal.PatchRule` |
| D155 | `Transcendence.Tensor.Diagonal.HasCompression` |
| D186 | `Transcendence.Tensor.Diagonal.Port` |
| D245 | `Transcendence.Tensor.Diagonal.HostDiagonal` |
| D249 | `Transcendence.Tensor.Diagonal.Soup.SmallB` |
| D250 | `Transcendence.Tensor.Diagonal.Soup.FastB` |
| D320 | `Transcendence.Tensor.WireGeometry.PriceGeometry` |
| D342 | `Transcendence.Tensor.Diagonal.CrossingRule` |
| D396 | `Transcendence.Tensor.Diagonal.PhaseB` |
| D406 | `Transcendence.Tensor.RobustPrice` |
| D407 | `Transcendence.Schanuel.Cube.Amplification` |
| D455 | `Transcendence.Tensor.Diagonal.PhaseA` |
| D482 | `ExtendedRiemannHypothesis.ColdPrice.height` |
| D505 | `ABC.Cost.PriceJump` |
| D571 | `Transcendence.Arith.TransferLaws` |
| T1 | `ABC.abc` |
| T2 | `ABC.abc.variants.lt_constant_mul` |
| T3 | `ABC.Rational.Probes.radical_pos` |
| T6 | `ABC.finite_obstruction` |
| T7 | `ABC.Rational.reduction` |
| T8 | `ABC.Cost.no_transport` |
| T9 | `ABC.Assembly.reduction` |
| T10 | `ABC.Cost.prices` |
| T11 | `ABC.Cost.price_jump` |
| T12 | `ABC.Cost.boundSpec` |
| T13 | `ABC.Cost.noTransport_of` |
| T14 | `ABC.HeightPrice.exists_price` |
| T16 | `ExtendedRiemannHypothesis.Price.Height.heightObstruction` |
| T17 | `ExtendedRiemannHypothesis.Envelope.thermalize` |
| T23 | `ExtendedRiemannHypothesis.Price.Height.noCrossing` |
| T24 | `Transcendence.Tensor.Tropical.assemblyStepBlock` |
| T25 | `Transcendence.Tensor.WireGeometry.PriceGeometry.assemblyStep` |
| T26 | `Transcendence.Schanuel.Cube.of_estimates` |
| T27 | `Transcendence.Tensor.RobustPrice.assemblyStep` |
| T28 | `Transcendence.Schanuel.TensorHeight.HeightObstruction.of_estimates` |
| T29 | `Transcendence.Schanuel.TensorPrice.of_estimates` |
| T32 | `Transcendence.Tensor.Diagonal.PatchImpliesCompression.assemblyStep` |
| T33 | `Transcendence.Tensor.Diagonal.Host.assemblyStep` |
| T34 | `Transcendence.Tensor.Diagonal.Recut.assemblyStep` |
| T35 | `Transcendence.Tensor.Diagonal.CrossingImpliesPatch.assemblyStep` |
| T36 | `Transcendence.Tensor.Diagonal.CompressionImpliesPhaseA.assemblyStep` |
| T46 | `ABC.Assembly.assembly` |
| T55 | `ABC.Rational.forbidden` |
| T56 | `ABC.Rational.of_forbidden` |
| T57 | `ABC.Rational.probeLemma` |
| T65 | `ABC.Rational.integerObstruction_of_finiteObstruction` |

</details>

<details>
<summary>French, with names</summary>

**Test à l'aveugle sur abc : le plan de la preuve retrouvé à partir des fiches seules**

Je n'ai lu que fiches.md : les 48 fiches en entier, plus le glossaire, interrogé par grep.

Légende : [L] lu dans les fiches, [D] déduit par moi, suivi de mon degré de certitude.

##### 1. Ce que la preuve établit

**En langage courant.** Quand a + b = c avec a, b, c premiers entre eux, c ne peut dépasser que rarement le produit des nombres premiers qui divisent abc (le radical), même légèrement élevé à une puissance. C'est la conjecture abc.

**Précisément [L].** Pour tout ε > 0, l'ensemble des triplets (a, b, c) d'entiers > 0, premiers entre eux deux à deux, avec a + b = c et rad(abc)^(1+ε) < c, est fini.
- Étape intermédiaire `lt_constant_mul` : il existe K tel que c < K·rad(abc)^(1+ε).
- Le passage de cette borne à la finitude est standard [D, sûr] : on l'applique avec ε/2, ce qui borne le radical, donc c.
- Axiomes affichés : seulement les trois axiomes standards, pas de `sorryAx` [L].

##### 2. L'idée centrale, en langage courant [D, certitude moyenne]

1. Si abc était fausse, on aurait une longue suite de « mauvais » triplets, de tailles très espacées.
2. Ces triplets servent de graine à des objets auxiliaires sur un corps de nombres : des matrices à petits coefficients, avec des certificats modulo p.
3. Ces objets donnent une « donnée de transport » décodable.
4. Une fonction de type hauteur, appelée « prix », augmenterait alors d'au moins 1/m* à chacune des N étapes, avec N gigantesque. Or ce prix est borné : contradiction.
5. Construire ce prix demande une borne inférieure sur la complexité des réseaux de tenseurs : le tenseur de « croisement » ne peut pas être simulé à bas coût. Cette borne est prouvée par diagonalisation.

##### 3. Le plan

**A. Réduction arithmétique (`Rational.*`, 809 étapes dédiées).**
- `Rational.reduction` : FiniteObstruction ⇒ Conjecture [L].
- Elle passe par `Forbidden` [L] : pour des paramètres dans l'échelle, on ne peut pas avoir une suite de triplets « Bad » qui soit « Spaced ».
  - Bad : log c ≥ k³ et log rad ≤ (1 − 100ε)·log c.
  - Spaced : les log c croissent d'un facteur fixe d'un triplet au suivant.
- `of_forbidden` : un contre-exemple à abc donne une infinité de triplets Bad, donc des suites espacées aussi longues qu'on veut [D, assez sûr].
- `forbidden` s'appuie sur `auxBound`, `badBound`, `stability`, `target_of_aux_bad` [L]. Ces noms évoquent la méthode de Thue–Siegel–Roth : polynôme auxiliaire, lemme de zéros, non-annulation [D, moyen].
- Elle transforme la suite en une graine `Seed` qui vérifie `GivesProbes`. Je ne connais pas le détail du codage.

**B. Obstruction finie (`finite_obstruction`, 8 600 étapes dédiées sur 9 832).**
- `FiniteObstruction` [L] : aucune graine ne donne de sondes, sur aucun corps de nombres.
- Elle découle de `Assembly.reduction` : NoTransport ⇒ FiniteObstruction [L].
- `Assembly.Spec` [L] : des sondes fournissent, pour tout h₀, une donnée `Data` qui « gagne » à chaque indice, qui est « haute » (Tall h₀) et qui est « décodable ». Cela passe par `Polar`, `Decoder` et `Transport.Expansion` (1 084 étapes).
- Cette partie est donc une construction [L].

**C. Pas de transport (`Cost.no_transport`, 7 438 étapes dédiées).**
- NoTransport [L] : aucune donnée à la fois gagnante, haute et décodable.
- Ingrédients [L] :
  - `prices` : il existe un prix H qui vérifie `Menu` (une borne supérieure par approximation place par place) et `Recovery` (contrôle après réduction mod p) ;
  - `price_jump` : pour toute donnée de ce type, le prix de U(i+1) dépasse celui de U(i) d'au moins 1/m*.
- La combinaison est mon hypothèse [D, moyen] : `boundSpec` borne probablement le prix total, et `noTransport_of` conclut parce que N·(1/m*) dépasse cette borne. Je n'ai l'énoncé ni de `boundSpec` ni de `noTransport_of`.

**D. Construction du prix (`HeightPrice.exists_price`, puis `heightObstruction`, 5 792 étapes dédiées).**
- `HeightObstruction` [L] : sur tout corps de nombres contenant i, il existe un profil « tight », « conic », qui porte une hauteur thermique.
- Elle s'obtient [L] à partir de :
  - `TensorPrice.Laws`, qui vient de `TransferLaws`, `RobustPrice` (lui-même tiré de `BlockObstruction`) et `PriceGeometry` ;
  - `Cube.Amplification`.
- `BlockObstruction` utilise NoCrossing : un « carré » de réseau ne se ramène pas à un arbre (`nonTree`) [L].
- `thermalize` donne la formule du produit [L].

**E. Pas de croisement (`Diagonal.*`, 3 473 étapes dédiées).**
- CrossingRule [L] : le tenseur identité δ(x₁,x₃)δ(x₂,x₄) sur 2^w étiquettes s'approcherait, modulo 2^(Aw), par au plus 2^(w/D) contractions de quatre petites tables disposées en cycle.
- NoCrossing = ¬CrossingRule [L].
- La chaîne d'implications est lue [L] : Crossing ⇒ Patch ⇒ Compression ⇒ PhaseA et PhaseB.
- Au milieu, `Plan.advance` passe de Stage r à Stage r+1 : c'est une récurrence [L].
- `HostDiagonal` [L] : il existe un hôte F rapide tel que, pour toute « soupe » S petite, F(x) = 1 + S(x) en au moins un point x.
- La conclusion est déduite [D, assez sûr] :
  - PhaseA donne une soupe A à moins de 1/4 de F ;
  - PhaseB donne une soupe B à moins de 1/4 de A ;
  - donc |F − B| ≤ 1/2 partout, ce qui contredit F(x) = 1 + B(x).
- C'est une diagonalisation de type « théorème de hiérarchie », avec un vérifieur qui simule les soupes (`Sim`, `verifier`).

##### 4. Type de preuve

- **Le squelette est une cascade de preuves par l'absurde** [L] : chaque énoncé clé est une non-existence (FiniteObstruction, NoTransport, Forbidden, NoCrossing).
- **Les parties A, B et D sont des constructions** : des objets bâtis à partir d'une hypothèse de contre-exemple, ou un prix bâti dans l'absolu.
- **La partie E combine récurrence et diagonalisation.**
- **Cœur logique** [D] : la contradiction « le prix saute N fois mais reste borné », dans `no_transport`.
- **Cœur technique** [L, d'après la taille] : l'existence du prix, dans `heightObstruction` (5 792 étapes dédiées), qui dépend elle-même de `noCrossing` (3 473).
- Je ne sais pas laquelle des deux parties porte la vraie difficulté mathématique.

##### 5. Ce que les fiches ne disent pas

- Aucune démonstration n'y figure.
- Il manque les énoncés de `boundSpec`, `noTransport_of`, `of_forbidden`, `probeLemma` et `Cube.Amplification`.
- Je ne sais pas comment un triplet est codé dans la graine (z, Axis).
- Je ne sais pas d'où viennent les constantes (m*, B, N = ⌈exp(1000·n·B)⌉).
- Je ne sais pas pourquoi la non-simulation du croisement donne un prix.
- Les noms (ExtendedRiemannHypothesis, Schanuel, Fermion…) sont des étiquettes. Je ne les ai pas interprétées comme des appels à ces conjectures : aucun énoncé lu ne les suppose.

##### 6. Ce que je reconnais, et ce que cela a changé

- **L'énoncé.** Je reconnais la conjecture abc, standard et correctement formulée (radical = produit des facteurs premiers). À ma connaissance elle est ouverte : la preuve de Mochizuki n'est pas acceptée, et les meilleurs résultats prouvés sont des bornes exponentielles (Stewart–Yu).
- **La méthode.** Je reconnais deux schémas :
  - pour les parties A et B, la méthode de Thue–Siegel–Roth : beaucoup d'approximations très espacées, un objet auxiliaire, des estimations de hauteur ;
  - pour la partie E, la diagonalisation de la théorie de la complexité.
- **L'ensemble.** Je ne connais aucune preuve d'abc qui suive ce plan.
- **Effet sur ma réponse.**
  - Ces souvenirs m'ont servi à nommer les schémas, et seulement à cela.
  - Le plan vient des liens et des énoncés.
  - Ils m'ont rendu prudent sur la validité. Si les fiches sont fidèles (axiomes standards, pas de `sorry`), Lean aurait vérifié une preuve d'un problème ouvert, ce qui serait extraordinaire. Les fiches seules ne permettent pas de trancher entre un vrai résultat, une erreur de l'outil et un artefact de construction.

</details>

<details>
<summary>French, masked names</summary>

**1. Ce que la preuve établit**

En langage courant, c'est la conjecture abc. Fixons ε > 0. Il n'existe qu'un nombre fini de triplets premiers entre eux a + b = c dont le produit des facteurs premiers distincts, élevé à la puissance 1+ε, reste plus petit que c.

Précisément :
- T1 : l'ensemble des (a, b, c) avec a, b, c > 0, premiers entre eux deux à deux, a + b = c et rad(abc)^(1+ε) < c est fini. Ici D1 = rad.
- T2 : c'est la forme avec constante, c < K·rad(abc)^(1+ε).
- T1 se déduit de T2 en l'appliquant avec ε/2, ce qui borne rad, puis c. C'est un calcul que j'ai fait ; T3 sert à avoir rad > 0.

Lu dans les fiches, certitude forte.

**2. L'idée centrale, en langage courant**

C'est une preuve par l'absurde. Si abc était faux, on aurait une suite de « mauvais » triplets dont la taille croît géométriquement. Cette suite sert à fabriquer un objet algébrique, une « graine », réalisable sur un corps de nombres. On montre ensuite qu'un tel objet ne peut pas exister, grâce à une notion de **hauteur de tenseurs** disposés dans le plan. Une cascade d'arguments fait monter cette hauteur à chaque étape, au-delà de ce qu'elle peut atteindre.

**3. Le plan**

A. Réduction arithmétique (lu, certitude forte sur la logique, moyenne sur le contenu) :
- T7 : D3 ⇒ D135 (abc avec constante).
- T7 passe par T55 : D3 ⇒ D136. D136 dit qu'aucune longue chaîne de triplets t₁…t_N n'est à la fois mauvaise (log c ≥ k³ et log rad ≤ (1−100δ)·log c, D141) et à hauteurs géométriquement croissantes (D142).
- D3 : aucune « graine » (D5 : des entiers z, des hauteurs H croissantes) n'est réalisable sur un corps de nombres K (D6). D6 demande des matrices d'entiers algébriques de hauteur T·Hᵢ et, modulo une infinité de premiers p, une identité polynomiale de type vecteurs de Witt (D10, D16, D27).
- Déduit : la graine est codée à partir de la chaîne de triplets. Je ne sais pas comment.

B. Impossibilité des graines (lu) :
- T6 : D3 vient de T8 (D49) et de T9 (D49 ⇒ D3).
- T9 passe par T46 (D134) : une graine fournit des « données » d de hauteur arbitrairement grande devant leurs dimensions, avec une réduction mod p de petit rang (D53).
- D49 : de telles données n'existent pas au-delà d'un seuil h₀.
- T8 combine T10, T11, T12 et T13. T10 donne sur tout corps de nombres une hauteur H avec deux propriétés : D68 (contrôle par approximation locale) et D69 (contrôle mod p). T11 (D508) dit que H(Uᵢ₊₁) > H(Uᵢ) + 1/σ.D12 à chaque niveau.
- Déduit : T12 et T13 bornent sans doute la hauteur totale, d'où une croissance impossible. Pas de fiche pour T12 et T13, certitude moyenne.

C. Construction de la hauteur (lu pour l'enchaînement) :
- T10 ← T14 (D97 : H avec D68 et une formule du produit D96) ← T16 et T17.
- T17 tire D96 de D485, une inégalité de type Liouville ou formule du produit : on ne peut pas approcher trop bien, à toutes les places, un tenseur entier non nul.
- T16 (D109) donne, sur K ⊂ ℂ contenant i, une « norme » archimédienne ρ des réseaux de tenseurs plans. Elle est multiplicative, décroît par contraction, coûte la distance pour 2 points (D111), est convexe en les positions (D112) et vérifie une non-approximation (D113).
- T16 combine des classes-interfaces : D126, D127, D128, D324, D325, D409, D410, D576.
- D576 est un énoncé de transfert de type Kronecker sur les réseaux euclidiens.
- D324 ← T25 ← T114 : la métrique d'une telle hauteur vérifie des inégalités de géométrie euclidienne (D339). La construction passe par T136 et T137, une identité de commutation graduée.

D. Brique de complexité (lu, logique reconstruite par moi, certitude assez forte) :
- T23 prouve D128 = ¬D346.
- D346 dit : le tenseur « diagonal » δ(x₁=x₃)δ(x₂=x₄) sur 2^w valeurs s'approche 2-adiquement par au plus 2^(w/D) termes de complexité bornée.
- La chaîne : D346 ⇒ D154 (T35, D345) ⇒ D155 (T32, D133) ⇒ D400 (T34) et D458 (T36).
- T33 (D248) donne une fonction F qui vaut 1 + S(x) en un point x, pour toute fonction S « petite ».
- Combinaison, déduite par moi : D458 donne A à 1/4 de F, D400 donne B petit à 1/4 de A. Donc |F − B| < 1/2 partout, alors que F = 1 + B en un point. Contradiction.
- T82 et D302 (la fonction universelle évaluée sur le code de A donne 1 + A) montrent un **argument diagonal à la Cantor**, comme pour les théorèmes de hiérarchie.

Assemblage : D128 ⇒ D127 (T24) ⇒ D409 (T27) ⇒ D126 (T29) ⇒ D410 (T26) ⇒ D109 (T28) ⇒ D97 ⇒ hauteur H ⇒ D49 ⇒ D3 ⇒ abc.

**4. Type de preuve**

C'est une preuve par l'absurde, emboîtée deux fois :
- Au niveau global : un contre-exemple à abc donne une graine, puis des données de grande hauteur, qui sont impossibles (D3, D49).
- Au cœur, D128 : une borne inférieure de complexité prouvée par diagonalisation.

Le volume suggère où est le poids :
- T23 : 3 473 étapes dédiées.
- T16 : 5 792.
- T14 : 6 769.
- T8 : 7 438, sur 9 832 au total.

Le cœur est donc la construction de la hauteur des tenseurs (T10/T14/T16) et, dedans, la borne inférieure T23. La réduction arithmétique (T7, T9) est comparativement courte, environ 800 à 1 100 étapes.

**5. Ce que je lis, ce que je déduis, ce que j'ignore**

Lu directement :
- les énoncés de T1, T2, D135, D136, D140-D142, D3, D5, D6, D49, D134 ;
- les implications entre classes ;
- les définitions de D346, D248, D400 et D458.

Déduit par moi :
- la combinaison contradictoire de T23 ;
- le rôle de T12 et T13 ;
- le codage triplets → graine ;
- le sens « géométrique » de la hauteur.

Je ne sais pas :
- comment les triplets deviennent une graine ;
- d'où vient la graine sur un corps de nombres (T56 et T57-T65 sans fiche) ;
- comment D325 et D576 sont prouvés (aucune fiche) ;
- ce que valent σ.N, σ.B et P.length ;
- si les démonstrations sont correctes.

La liste d'axiomes (standards, pas de `sorryAx`) suggère qu'il n'y a pas de trou, mais je ne vois pas les preuves.

Anomalies :
- Des codes sont partagés par plusieurs objets distincts. D4 est {S, n} mais on écrit aussi s.T et s.B, comme dans D157. D70 a deux sens.
- Des noms non anonymisés ont fuité : `Transcendence.Arith.Gauge`, `Data`, `W`, `WP`, `Constraint`, `TP`.

**6. Résultats connus**

Je reconnais la conjecture abc et l'astuce ε/2 pour passer de T2 à T1. Je reconnais aussi des outils connus :
- vecteurs de Witt ;
- formule du produit et inégalité de Liouville ;
- largeur gaussienne moyenne (D71) ;
- transfert de Kronecker ;
- diagonalisation de Cantor.

Je ne reconnais pas la méthode d'ensemble. Ce n'est pas l'IUT de Mochizuki telle que je la connais. Je ne connais aucune preuve acceptée d'abc par hauteurs de tenseurs plans. Abc est une conjecture ouverte : je ne prends donc pas cette formalisation pour une preuve validée. Mon savoir n'a servi qu'à nommer l'énoncé et les outils. Le plan vient des fiches.

Fichier lu : fiches.md

</details>

<details>
<summary>Names behind the codes of the French answer</summary>

| Code | Name |
|---|---|
| D1 | `ABC.radical` |
| D3 | `ABC.FiniteObstruction` |
| D4 | `ABC.Scale` |
| D5 | `ABC.Seed` |
| D6 | `ABC.Seed.GivesProbes` |
| D10 | `ABC.Seed.Certified` |
| D12 | `ABC.Scale.mstar` |
| D16 | `ABC.HasCert` |
| D27 | `ABC.Witt.Jet` |
| D49 | `ABC.Cost.NoTransport` |
| D53 | `ABC.Cost.Data.Decodable` |
| D68 | `ABC.HeightPrice.Menu` |
| D69 | `ABC.Cost.Recovery` |
| D70 | `ExtendedRiemannHypothesis.Price` |
| D71 | `Transcendence.Tensor.Flat.width` |
| D96 | `ExtendedRiemannHypothesis.ColdPrice.ProductFormulaAt` |
| D97 | `ABC.HeightPrice.HasPrice` |
| D109 | `Transcendence.Schanuel.TensorHeight.HeightObstruction` |
| D111 | `Transcendence.Tensor.Flat.Profile.Tight` |
| D112 | `Transcendence.PeriodRelations.Score.Conic` |
| D113 | `Transcendence.Schanuel.ThermalPrice.Height` |
| D126 | `Transcendence.Schanuel.TensorPrice.Laws` |
| D127 | `Transcendence.Tensor.BlockObstruction` |
| D128 | `Transcendence.Tensor.Diagonal.NoCrossing` |
| D133 | `Transcendence.Tensor.Diagonal.PatchImpliesCompression` |
| D134 | `ABC.Assembly.Spec` |
| D135 | `ABC.Conjecture` |
| D136 | `ABC.Rational.Forbidden` |
| D140 | `ABC.Rational.Triple` |
| D141 | `ABC.Rational.Param.Bad` |
| D142 | `ABC.Rational.Param.Spaced` |
| D154 | `Transcendence.Tensor.Diagonal.PatchRule` |
| D155 | `Transcendence.Tensor.Diagonal.HasCompression` |
| D157 | `Transcendence.Tensor.Diagonal.Scale` |
| D248 | `Transcendence.Tensor.Diagonal.HostDiagonal` |
| D302 | `Transcendence.Tensor.Diagonal.Host.verifier` |
| D324 | `Transcendence.Tensor.WireGeometry.PriceGeometry` |
| D325 | `Transcendence.Tensor.WireGeometry.MetricResults` |
| D339 | `Transcendence.Tensor.WireGeometry.WireLaws` |
| D345 | `Transcendence.Tensor.Diagonal.CrossingImpliesPatch` |
| D346 | `Transcendence.Tensor.Diagonal.CrossingRule` |
| D400 | `Transcendence.Tensor.Diagonal.PhaseB` |
| D409 | `Transcendence.Tensor.RobustPrice` |
| D410 | `Transcendence.Schanuel.Cube.Amplification` |
| D458 | `Transcendence.Tensor.Diagonal.PhaseA` |
| D485 | `ExtendedRiemannHypothesis.ColdPrice.height` |
| D508 | `ABC.Cost.PriceJump` |
| D576 | `Transcendence.Arith.TransferLaws` |
| T1 | `ABC.abc` |
| T2 | `ABC.abc.variants.lt_constant_mul` |
| T3 | `ABC.Rational.Probes.radical_pos` |
| T6 | `ABC.finite_obstruction` |
| T7 | `ABC.Rational.reduction` |
| T8 | `ABC.Cost.no_transport` |
| T9 | `ABC.Assembly.reduction` |
| T10 | `ABC.Cost.prices` |
| T11 | `ABC.Cost.price_jump` |
| T12 | `ABC.Cost.boundSpec` |
| T13 | `ABC.Cost.noTransport_of` |
| T14 | `ABC.HeightPrice.exists_price` |
| T16 | `ExtendedRiemannHypothesis.Price.Height.heightObstruction` |
| T17 | `ExtendedRiemannHypothesis.Envelope.thermalize` |
| T23 | `ExtendedRiemannHypothesis.Price.Height.noCrossing` |
| T24 | `Transcendence.Tensor.Tropical.assemblyStepBlock` |
| T25 | `Transcendence.Tensor.WireGeometry.PriceGeometry.assemblyStep` |
| T26 | `Transcendence.Schanuel.Cube.of_estimates` |
| T27 | `Transcendence.Tensor.RobustPrice.assemblyStep` |
| T28 | `Transcendence.Schanuel.TensorHeight.HeightObstruction.of_estimates` |
| T29 | `Transcendence.Schanuel.TensorPrice.of_estimates` |
| T32 | `Transcendence.Tensor.Diagonal.PatchImpliesCompression.assemblyStep` |
| T33 | `Transcendence.Tensor.Diagonal.Host.assemblyStep` |
| T34 | `Transcendence.Tensor.Diagonal.Recut.assemblyStep` |
| T35 | `Transcendence.Tensor.Diagonal.CrossingImpliesPatch.assemblyStep` |
| T36 | `Transcendence.Tensor.Diagonal.CompressionImpliesPhaseA.assemblyStep` |
| T46 | `ABC.Assembly.assembly` |
| T55 | `ABC.Rational.forbidden` |
| T56 | `ABC.Rational.of_forbidden` |
| T57 | `ABC.Rational.probeLemma` |
| T65 | `ABC.Rational.integerObstruction_of_finiteObstruction` |
| T82 | `Transcendence.Tensor.Diagonal.Host.Sim.Session.diagonal` |
| T114 | `Transcendence.Tensor.WireGeometry.FieldLogPrice.laws` |
| T136 | `Transcendence.Tensor.WireGeometry.shifted` |
| T137 | `Transcendence.Shared.SpectralBooks.Fermion.laurentCrossingIdentity` |

</details>
