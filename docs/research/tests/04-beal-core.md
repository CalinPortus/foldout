# Blind test 4: Beal's conjecture, inside the central inequality

Run on 2026-12-28. Protocol, findings and limits: [blind tests](../blind-tests.md).

- Statement: An algebraic point cannot be too close to rational targets at many primes at once. Its size bounds the total.
- Main theorem of the test: `OAI.NumberTheory.Beal.Spectral.inequality`
- Steps: 15,917
- Sheets given: 84, and 10 of the known part, shared with abc
- Answer key taken from: the introductions of two papers on this inequality, and the Lean code
- French pass, with names: 188 k tokens, 7 min 30 s
- French pass, masked names: 170 k tokens, 9 min 4 s
- English pass, with names: 155 k tokens, 6 min 39 s
- English pass, masked names: 151 k tokens, 4 min 55 s
- Model: Claude Opus 5.5 and 5.6 for the French pass, Claude Opus 5.5 and 5.6 for the English pass

## Result

`yes`: found. `partly`: found without the detail. `no`: missed.

The points come from the answer key, written before the answers were read. Some are grouped or reworded. Full key: below.

| Point of the plan | French, names | French, masked | English, names | English, masked |
|---|---|---|---|---|
| Meaning of the inequality | yes | yes | yes | yes |
| Price: local gains are paid globally | yes | yes | yes | yes |
| Finer measures at each prime, "jets" | yes | yes | yes | yes |
| Targets replaced by well-chosen auxiliary elements | yes | yes | yes | partly |
| Final comparison of the costs | yes | partly | yes | yes |
| A system whose cost is known, `calibrate` | partly | no | yes | partly |
| Limit that keeps some directions only | partly | partly | partly | partly |
| Cut by frequencies | partly | partly | partly | partly |
| Cost of a multiplication | no | no | no | no |

## What the agents found, French pass

- Each measure has a price. What is saved at each prime is paid globally, by a product formula.
- A point too close to its targets would save too much: impossible.
- Both agents give this idea first.

## What they missed, French pass

- The masked agent missed `calibrate`: build a system whose cost is known.
- Neither gives the exact cost of a multiplication.

## English pass

- Same steps, same questions, same points. Sheets, questions and answers in English.
- The English agent with names gives `calibrate` as a decisive idea: the key expected it.
- That agent also reread one of its own outputs, saved by the tool outside its folder. It held only text from its sheets.

## Reliability

- The start context of the agents held the words "abc", "noCrossing" and "Spectral.inequality". Both say so in their answer.
- The papers prove a more general inequality than the code: the key is approximate.
- The agents were told to open one file and nothing else. The list of the files they opened was checked after the test.
- One AI wrote the key and marked the answers. No mathematician checked the marks.

## Steps given

<details>
<summary>84 sheets</summary>

- `Spectral.inequality`
- `Calibration.calibrate`
- `Jets.jets`
- `NeutralSubstitution.rule`
- `WindowPrice.sensorFormula`
- `profiles`
- `WindowPrice.from_inputs`
- `Degree.Trial.gain`
- `Gauss.existence`
- `Cone.costs`
- `SpectralBound.source`
- `PrimeEstimate.result`
- `SpectralBound.bound`
- `Beal.bose`
- `Width.of_saturated`
- `Jets.lower`
- `Jets.prisms`
- `NeutralSubstitution.selection`
- `Calibration.Tree.calibrate`
- `Calibration.sweepUpper`
- `Jets.flagOverlap`
- `Segre.saturated`
- `Gauss.Zoom.sheet`
- `Degree.Scene.Good.gain`
- `SpectralBound.record`
- `WindowPrice.exists_system_of_sheet`
- `Gauss.exists_core`
- `LocalModel.raster_laws`
- `WindowPrice.Mux.Schedule.Run.bracket_of_cost`
- `Gauss.valid`
- `Calibration.movesAPI`
- `WindowPrice.Mux.formula_limit`
- `PrimeEstimate.pnt`
- `Calibration.taper`
- `NeutralSubstitution.auxiliary`
- `Width.pricing`
- `Calibration.Tree.selection`
- `Segre.thermal`
- `Gauss.Zoom.page`
- `Width.Pricing.eventual`
- `Jets.FlagOverlap.eventually_gain`
- `PrimeEstimate.theta_estimate`
- `Calibration.SweepData.sweepUpper_of_estimates`
- `Jets.Build.place`
- `SpectralBound.exchange_lab`
- `NeutralSubstitution.hasBasis_often`
- `Width.Run.step`
- `Calibration.Tree.Run.exists_sharp`
- `Segre.compare`
- `WindowPrice.Mux.transmit`
- `Jets.eventually_priced`
- `Width.exists_setup`
- `PrimeEstimate.psi_estimate`
- `Calibration.SweepData.cold_bound`
- `NeutralSubstitution.admits_one`
- `Calibration.Tree.Run.Chosen.sharp`
- `PrimeEstimate.smooth_bound`
- `Calibration.SweepData.warm_bound`
- `WindowPrice.Mux.passage`
- `NeutralSubstitution.one_box_bound`
- `NeutralSubstitution.Box.minkowski`
- `NeutralSubstitution.small`
- `Calibration.polar`
- `SpectralBound.eventually_balanced`
- `Jets.taper`
- `ScaledModel.Zooming.has_view_bilin_mixed`
- `WindowPrice.Mux.Schedule.Run.cost_full`
- `Jets.sweep`
- `SpectralBound.Settled.bound`
- `ScaledModel.Zooming.at_of_win`
- `PrimeEstimate.mertens`
- `NeutralSubstitution.gap`
- `Degree.penaltyTheory`
- `Degree.segreTheory`
- `univBose`
- `Gauss.exists_zoom`
- `NeutralSubstitution.cooled`
- `ScaledModel.Zooming.interp_view`
- `SpectralBound.exists_prepared`
- `Jets.covers`
- `NeutralSubstitution.flagged`
- `ScaledModel.Zooming.win_inf`
- `ScaledModel.Zooming.has_win_frob`
- `Rate.Ladder.Fits.le`

</details>

<details>
<summary>10 sheets: known part, shared with abc</summary>

- `ExtendedRiemannHypothesis.Price.Height.heightObstruction`
- `ExtendedRiemannHypothesis.Envelope.thermalize`
- `ExtendedRiemannHypothesis.Price.Height.exists_of_heightObstruction`
- `ExtendedRiemannHypothesis.Price.Height.archOnly_height`
- `ExtendedRiemannHypothesis.Price.translation`
- `ExtendedRiemannHypothesis.Price.convexOn_real`
- `ExtendedRiemannHypothesis.ColdPrice.ProductFormulaAt.from_subfield`
- `Transcendence.Arith.FinPlace.instNonemptyAbove`
- `Transcendence.Arith.Place.sum_weight_above`
- `Transcendence.Arith.Gauge.instLawsPlace`

</details>

## Answer key

<details>
<summary>Full key, translated from French</summary>

Points to find (set before the answers, from the introductions of the two papers on the inequality and the code)

- 1. What the inequality says: an algebraic point cannot be too close to rational targets at many primes at once; bounded by its height.
- 2. Engine: translate closeness into a measuring cost (the "price" from abc), with a product formula between a global cost and the local costs.
- 3. Keep some directions only (angular sectors) and pass to the limit.
- 4. Reading powers gives a capacity per frequency (Bose law), hence frequency windows.
- 5. Exact cost of a reading through a multiplication / a polynomial (Width, Degree, Segre).
- 6. Jets: readings at a higher p-adic order (Witt), overlap through Frobenius.
- 7. Calibration: a system built as a tree of multiplications, whose cost is known asymptotically.
- 8. Substitution: replace the targets locally by auxiliary lines, found by a lattice argument (Minkowski) and the prime number theorem.
- 9. Conclusion: the exact cost (calibration) compared with the local gain (source) gives the inequality.
Decisive idea expected: 2 and 7 (measure by a cost, then compute it exactly).

</details>

## Answers of the agents

- Original texts, not translated: the French pass answered in French. Local file paths shortened, headings resized.
- The answers may hold errors. They are kept as they are.

<details>
<summary>English, with names</summary>

**1. What the inequality says**

In everyday terms: take a nonzero pair x of algebraic integers, which is a point on a projective line over a number field K. At finitely many primes, mark a "target line" given by an integer matrix of determinant 1. Then x cannot be very close to many targets at once. The total closeness, weighted and integrated over a scale band, is bounded by archimedean data: the size of the Galois conjugates of x, the width of the band, and explicit constants.

Precisely (`SpectralInequality`, `Input`, `Input.Bound`):
- K is Galois over ℚ and totally complex.
- `s` holds a nonzero x ∈ O_K², a band [lo, hi], one `Flag` per finite place v (an SL₂(ℤ) matrix with weights w, c, d ≥ 0, d ≤ c, all zero except at finitely many places), and a matrix L whose rows include the Galois conjugates of x.
- `fits`: the local coordinate `slope` = `cross`/`pivot` of x has v-adic size ≤ e^{-c}, and every "jet" (approximate derivation) of it has size ≤ e^{-d}.
- `Stable`: for every nonzero direction z, Σ_v weight_v·(±w_v/2) > band width, with sign − where z lies on the flag line. In words, no single direction carries too much flag weight.
- Conclusion: Σ_v weight_v·(ψ_v + 2·width·δ_v − w_v·S_v) ≤ width·(j + 2·len + 4θ). Here:
  - ψ_v = ∫_band min(w, 2c/u − w, d/u) du/u;
  - δ_v = −log max|x_i|_v;
  - S_v and j are averages over complex embeddings of log-determinants of Gram matrices 1 + TᴴT;
  - width = 1/lo − 1/hi and len = log(hi/lo);
  - θ is an explicit constant.

**2. Central idea**

Define a "price" (cost) for formal test objects: a global one, C, and one per place, W_v. They obey a product-formula inequality, and each local price is a limit of rescaled local fields. Evaluate one well-chosen family of tests twice:
- from above, through the product formula, where the places close to x yield local savings ("warm" side);
- from below, through a direct global computation of C ("cold" side).

Comparing the two gives the inequality up to ε, and ε → 0 finishes.

**3. Plan**

- **Final step** (`SpectralBound.bound`): `Source` (warm) + `Calibrated` (cold) + prime estimate ⟹ `Settled`, which gives targetL ≤ targetR + penalty·ε, equivalent to `Bound`.
- **Price system** (`WindowPrice.from_inputs`): builds a `System`: C, W_v, the `pf` product formula, domination W_v ≤ C, homogeneity. Inputs:
  - `Gauss.existence`, the largest block (6,911 own steps out of 15,917). It produces a "cold" price with a product formula, using the borrowed `ColdPrice.exists_pf` / height-obstruction bricks.
  - `SensorFormula`: an asymptotic formula for the local costs.
- **Local foundations** (`Cone.costs`, `bose`, `profiles`, `univBose`, `Degree.*`): cost axioms, limit laws of measures, window laws, penalty/Segre lower bounds.
- **Neutral substitution** (`NeutralSubstitution.rule`), which turns `pf` into the `Rule`:
  - the prime estimate picks a large prime p;
  - Minkowski (`Box.minkowski`, `one_box_bound`) builds small auxiliary rows on log-bands;
  - swapping the auxiliary test for the flag test changes global cost by ≤ ε/log p (`gap`) and is "cooled" locally (`cooled`, `flagged`).
- **Jets** (`Jets.jets`, via Fontaine-type prisms with Witt/Teichmüller lifts): supply `JetAPI`. It realises the profiles and the Frobenius compatibility that give the local gain at flagged places (`flagOverlap`).
- **Warm side** (`SpectralBound.source`/`record`): from `Rule`, a `Record`:
  - `neutral` (product formula on the small places);
  - `exchange`, where W_v(flag) + gain_v ≤ W_v(mix) + …, and gain_v contains n·(ψ_v + 2·width·δ_v) minus a discriminant term.
- **Cold side** (`Calibration.calibrate`):
  - `Width.of_saturated` + `Segre.saturated` give sharp lower bounds of C on taps;
  - `sweepUpper`, `taper`, `polar` and `movesAPI` give upper bounds;
  - result, `State.Good`: shifting the pure test by the width lowers C by ≈ width·(2b − n(j+2len)), and the mixed test costs ≤ n(2·len·t + w_v·S_v).

Deduced assembly: summing the exchange over small places and bounding by `neutral`, `Good.pure`, `Good.mixed` and `Balanced.fee` makes ψ and δ appear on the left, and j, len and θ on the right. The discriminant terms cancel, since targetL and targetR carry the same 2·width·n·logRootDisc.

**4. Invented notions**

- `Spectral.Flag` and `Fits`: a target line at v, and how close x is to it, in value (c) and in derivative (d).
- `Stable`: the balance condition. No direction captures more than half the flag weight.
- `TestPrice` / `System` (C, W_v): a cost functional on multisets of "tap"/"win" commands. C is global, W_v local, tied by `pf`.
- `ScaledModel`: an ultraproduct of local fields where |·|_v is raised to a power t → 0 (b·t → κ). It is a zoom on place v, and `testPrice` is the standard part of its cost.
- `Signals`/`Aux`/`star`: auxiliary tests built from small rows (Minkowski) at a chosen prime.
- `Calibration.State` / `Good`: a packet of tests with certified global cost estimates (the cold side).
- `Segre.Saturated`: a lower bound on tap costs of order 2n(1−10η) − √(2n).

**5. Decisive ideas**

1. **Global/local price with a product formula** (`System.pf`, from `Gauss.existence`).
   - What it says: global cost minus the weighted sum of local costs is controlled.
   - Without it, local closeness never becomes a global constraint, and `Rule` and `Record.neutral` vanish.
   - Not a mere technical step: it is the arithmetic core and the largest block, and it rests on borrowed bricks.
2. **Neutral substitution** (`Rule`).
   - What it says: replace the auxiliary (Minkowski) test by the flag test at negligible global cost, using a prime chosen by the prime number theorem.
   - Without it, no test sees all the flagged places at once.
   - Not a mere technical step: it converts existence of small vectors into a comparison of prices.
3. **Sharp cold calibration** (`Calibrated`, `Segre.Saturated` + `sweepUpper`).
   - What it says: global costs are computed exactly enough that the constants j, len and θ emerge.
   - Without it, the warm upper bound has nothing to contradict.
   - Not a mere technical step: it fixes the right-hand side of the inequality.

**6. Certainty**

- Read directly in the sheets: the statement, hypotheses and definitions; the dependency structure; the step counts; the definitions of `Rule`, `Record`, `Good` and `gain`. High certainty.
- Deduced by me:
  - the everyday reading of the inequality (medium-high);
  - the warm/cold assembly and the cancellation of the discriminant terms (medium);
  - the choice of decisive ideas (medium);
  - the role of jets as the mechanism of the local gain, not as an independent idea (medium-low).
- I do not know:
  - how the borrowed `HeightObstruction`/`ColdPrice` bricks are justified, although the whole proof rests on them;
  - what `Gauss.exists_core`'s 6,766 steps actually do;
  - how `Beal.conjecture` uses the inequality (no glossary entry);
  - whether the framework is mathematically sound.

**7. Recognition**

These are pieces I recognise:
- the prime number theorem with error e^{x−c√x} and a Mertens-type sum;
- Minkowski / Siegel-type small vectors;
- Witt vectors and Teichmüller lifts;
- the product formula;
- a stability condition with ±w/2 weights, reminiscent of Faltings–Wüstholz / Evertse–Ferretti semistability;
- a Roth/Ridout-type p-adic approximation statement, with an auxiliary construction, a zero estimate and a height comparison (the Thue–Siegel–Roth or Bost "slope" pattern).

I do not recognise this inequality, with its ψ, θ and jets, as a known theorem. Recognition shaped my warm/cold reading, not any claimed fact.

---
Test notes for the caller:
- Answer saved at answer.md (1,200 words by `wc -w`). The per-sheet dependency list is in deps.txt.
- Rule breach: one large tool output was saved automatically by the harness to a file under ~/.claude/projects/…/tool-results/, outside the work directory. I read that file once. It contained only sheet text that I had extracted myself.
- I took no other files, searches or memory as input.

</details>

<details>
<summary>English, masked names</summary>

I read the whole first part (84 sheets), the 10 shared bricks, and the main glossary definitions, following them from D1/D2/D3 down to D49–D61, D112–D141, D208–D210 and D327–D341. I do not recognise the specific theorem. Below, "read" means read directly in the sheets and "deduced" means inferred by me.

**1. What the inequality says**

In everyday language: a nonzero pair of algebraic integers cannot be extremely close, at too many primes at once, to the special directions prescribed there. "Close" is measured both by the size of the value and by the size of its "derivatives". The total amount of closeness allowed is capped by the archimedean (ordinary) size of the pair and of its Galois conjugates.

Precisely (read; T1 : D1, and D3):
- Take K, a Galois number field that is totally complex (no real embedding).
- Take a data package s : D2 K, made of:
  - an interval I = [lo, hi] with 0 < lo < hi;
  - a nonzero vector x ∈ O_K²;
  - for each finite place v, a matrix in SL₂(ℤ) and three numbers w ≥ 0 and c ≥ d ≥ 0, all of them trivial for all but finitely many v;
  - a matrix L whose rows include the Galois conjugates τ(x) (and whose last two rows are zero).
- Conditions on s:
  - at v, the "slope" of x after the matrix, embedded v-adically, has norm ≤ e^(−c), and its images under every "p-derivation" (D32) have norm ≤ e^(−d) (D7, D20);
  - stability condition (D8): there is ρ > 1/lo − 1/hi such that every nonzero z ∈ K² gets, as the sum over v of (local weight) × (±w_v/2), a total of at least ρ.
- Conclusion:
  Σ_v (e_v f_v/[K:ℚ]) · [ψ_v + 2·A19·δ_v − w_v·S_v] ≤ A19·(j + 2·log(hi/lo) + 4·θ(I)).
- Terms:
  - A19 = 1/lo − 1/hi.
  - ψ_v = ∫_lo^hi min(w, 2c/u − w, d/u) du/u.
  - δ_v = −log max|x_i|_v.
  - S_v and j are averages over the complex embeddings σ of log-determinants and quadratic forms of Ξ_σ = 1 + σ(L)*σ(L).
  - θ(I) is an explicit constant involving Euler's constant γ and log(2πe).
- The definitions of ψ, δ, S, j, θ are matched to D12, D14/D27, D15/D28/D29, D16 and D18 by their "in …" tags. That matching is deduced, with high confidence.

**2. Central idea, in everyday language**

1. Build one global "measuring device" C. It assigns a real number to formal weighted combinations of integral objects, in the style of a log-count or entropy.
2. C has local versions W_v at each prime, and a product-formula inequality: the sum of the local losses is at most a global shift.
3. Feed it auxiliary objects made from x, its conjugates and auxiliary primes p.
4. Compare a lower estimate (through the local W_v) with an upper estimate (through explicit constructions). The gap between them is exactly the inequality.

**3. Plan**

- **Foundations (read):**
  - T9 proves the axiom package D49: products add up, monotonicity, convexity/interpolation, the uniform value equals width × log|X|, log-sum-exp bounds. 1,950 steps rest on it.
  - T13 (D49 ⇒ D50), T6 (D50 ⇒ D51), and T14, T15, T24 (D55, D56, D94) derive analytic properties: equidistribution limits of measures, behaviour along ultrafilters.
- **Local analysis at each prime (read):**
  - T4 proves D54 K: local objects exist and survive raising to p-th powers and Galois conjugation.
  - It goes through T25 (a Witt-vector/Teichmüller lifting structure for every prime, D399/D401), then T26–T30.
- **Global device (read):**
  - T2 proves D208. For every embedding there is a global adelic structure S with a product-formula bound (D209/D210/D327). It is the largest part (6,911 own steps, mostly T106) and rests on bricks of the form "Σ_v (local − global) + t·(archimedean log-size) ≥ 0 for nonzero integral T" (D1151).
  - T7 proves D141, an asymptotic evaluation as T → ∞ with error ε.
  - T8 assembles these into P : D52 K = (C, W_v, v₀): C is homogeneous, W_v ≤ C, and the product-formula inequality `pf` holds.
- **Arithmetic input (read):** T11 proves D112: the prime number theorem with error exp(x − c√x), Mertens-type sums Σ log p/p over windows, and primes in short intervals.
- **Specialisation to s (read for the statements, deduced for the role):**
  - T5 proves D113 P s, the product formula instantiated at objects built from x shifted by ±w_v/2. It uses T33 (an auxiliary prime p with log p ≥ R, small bases, weights 2/(lo·δ)·log p/p per prime in a log-window), T34 (error ≤ ε), and T35/T36 (convexity bounds at v ∉ S and v ∈ S).
  - T10 turns this into D57, the local lower bounds.
  - T3 proves D58, upper bounds via constructions at a hierarchy of scales g (powers of a base ≥ e^(10³⁰)), through T17–T23.
  - T12 combines D57, D58 and D112 into D3.

**4. Invented notions (deduced unless marked)**

- **D2, the data s:** a "configuration of approximations" of x. The structure is read; the interpretation is deduced.
- **ψ_v (D12):** how much v-adic closeness (value and derivatives) is available, averaged over the log-scale interval I.
- **Stability condition (D8):** no single direction z captures more than half the weight, with a margin.
- **D59/D52, C and W_v:** a global log-counting functional with local comparisons, linked by a product-formula inequality.
- **D61 v κ:** an ultraproduct model of the v-adic field with absolute values raised to powers t_i → 0, scaled by b_i → ∞ with b_i·t_i → κ. An asymptotic, "tropical" local limit.
- **D49 objects (A37/A9):** entropy or log-cardinality of reductions into finite residue rings (D76: kernels are "|x| ≤ |p|ⁿ"). Medium certainty.
- **D72, the scale g:** a huge base with all its integer powers, used to separate orders of magnitude.
- **D113 / D57 / D58:** the instantiated product formula, and the lower and upper estimates.

**5. Decisive ideas (deduced)**

1. **Product-formula inequality for C (D52.pf, then D113).**
   - What it says: local losses at all primes add up to at most one global, archimedean-controlled shift.
   - Without it: nothing links the p-adic closeness to the size of x.
   - Why not technical: it is the arithmetic heart, imported through the "nonzero algebraic integer" bricks.
2. **Auxiliary primes in log-windows plus the prime number theorem.**
   - What it says: weighted sums Σ log p/p over primes with log p in a window behave like Lebesgue measure. That is how the integral ψ = ∫ … du/u and the factor 1/lo − 1/hi arise.
   - Without it: the continuous interval I has no arithmetic realisation.
   - Why not technical: it shapes the very form of the inequality.
3. **Two-sided comparison through constructions (D57 versus D58, T12).**
   - What it says: an object is built whose C-value is bounded above by explicit constructions and below by the local W_v.
   - Without it: there is no contradiction or estimate to extract.
   - Why not technical: it is the auxiliary-construction strategy itself.

**6. Certainty**

- Read, high certainty: all statements and the dependency graph, D3's formula, the PNT content of D112, the shape of the product formula, the ultraproduct models.
- Deduced, medium certainty: the readings "entropy/counting functional", "stability condition" and "p-derivation smallness", and the identification of the three decisive ideas.
- Not given by the sheets: no proof is shown, so I do not know:
  - how the totally complex hypothesis is used (perhaps to adjoin i, as brick T863 requires i ∈ K);
  - what A37/A9 compute concretely;
  - where exactly γ and log(2πe) come from;
  - why the 1/2 weights and the factor 4 appear.

**7. Recognition**

The overall shape is the classical method of Diophantine approximation and transcendence: auxiliary objects, a Siegel/Minkowski lemma (T689, T705), local estimates summed through the product formula, smallness of a function and its derivatives, and a namespace `Transcendence.Arith.Gauge`. The functionals also look like Arakelov "slope" or theta-invariant methods. I do not recognise the precise theorem; arithmetic holonomy bounds in the style of Calegari–Dimitrov–Tang are only a weak guess. This shaped my vocabulary ("product formula", "auxiliary construction") but not the claims I made about the content of the sheets.

My only working file is the helper script d.py, which prints glossary entries.

</details>

<details>
<summary>Names behind the codes of the English answer</summary>

| Code | Name |
|---|---|
| A9 | `cost` |
| A19 | `width` |
| A37 | `ord` |
| D1 | `Beal.Spectral.SpectralInequality` |
| D2 | `Beal.Spectral.Input` |
| D3 | `Beal.Spectral.Input.Bound` |
| D7 | `Beal.Spectral.Flag.Fits` |
| D8 | `Beal.Spectral.Stable` |
| D12 | `Beal.Spectral.Flag.psi` |
| D14 | `Beal.Spectral.Input.δ` |
| D15 | `Beal.Spectral.Input.S` |
| D16 | `Beal.Spectral.Input.j` |
| D18 | `Beal.Spectral.theta` |
| D20 | `Beal.JBound` |
| D27 | `Beal.Spectral.delta` |
| D28 | `Beal.Spectral.Flag.fee` |
| D29 | `Beal.Spectral.Input.Xi` |
| D32 | `Beal.Jet` |
| D49 | `Beal.Cone.Costs` |
| D50 | `Beal.Bose` |
| D51 | `Beal.Profiles` |
| D52 | `Beal.WindowPrice.System` |
| D54 | `Beal.JetAPI` |
| D55 | `Beal.Degree.PenaltyTheory` |
| D56 | `Beal.UnivBose` |
| D57 | `Beal.SpectralBound.Source` |
| D58 | `Beal.Calibration.Calibrated` |
| D59 | `Beal.WindowPrice.TestPrice` |
| D61 | `Beal.ScaledModel` |
| D72 | `Beal.Rate` |
| D76 | `Beal.LocalModel` |
| D94 | `Beal.Degree.SegreTheory` |
| D112 | `Beal.PrimeEstimate.Result` |
| D113 | `Beal.NeutralSubstitution.Rule` |
| D141 | `Beal.WindowPrice.SensorFormula` |
| D208 | `Beal.Gauss.Existence` |
| D209 | `Beal.Gauss.System` |
| D210 | `Beal.Gauss.System.Valid` |
| D327 | `Beal.Gauss.Core` |
| D341 | `Beal.SpectralBound.Prepared` |
| D399 | `Beal.Jets.Prisms` |
| D401 | `Beal.Jets.Prism.Lifts` |
| D1151 | `ExtendedRiemannHypothesis.ColdPrice.ProductFormulaAt` |
| T1 | `Beal.Spectral.inequality` |
| T2 | `Beal.Gauss.existence` |
| T3 | `Beal.Calibration.calibrate` |
| T4 | `Beal.Jets.jets` |
| T5 | `Beal.NeutralSubstitution.rule` |
| T6 | `Beal.profiles` |
| T7 | `Beal.WindowPrice.sensorFormula` |
| T8 | `Beal.WindowPrice.from_inputs` |
| T9 | `Beal.Cone.costs` |
| T10 | `Beal.SpectralBound.source` |
| T11 | `Beal.PrimeEstimate.result` |
| T12 | `Beal.SpectralBound.bound` |
| T13 | `Beal.bose` |
| T14 | `Beal.Degree.penaltyTheory` |
| T15 | `Beal.univBose` |
| T17 | `Beal.Width.of_saturated` |
| T23 | `Beal.Calibration.polar` |
| T24 | `Beal.Degree.segreTheory` |
| T25 | `Beal.Jets.prisms` |
| T26 | `Beal.Jets.lower` |
| T30 | `Beal.Jets.covers` |
| T33 | `Beal.NeutralSubstitution.selection` |
| T34 | `Beal.NeutralSubstitution.gap` |
| T35 | `Beal.NeutralSubstitution.cooled` |
| T36 | `Beal.NeutralSubstitution.flagged` |
| T106 | `Beal.Gauss.exists_core` |
| T689 | `Beal.NeutralSubstitution.Box.minkowski` |
| T705 | `Beal.NeutralSubstitution.small` |
| T863 | `ExtendedRiemannHypothesis.Price.Height.exists_of_heightObstruction` |

</details>

<details>
<summary>French, with names</summary>

Je n'ai ouvert que fiches.md. Mes extraits de travail, des copies filtrées de ce fichier, sont dans lect.txt et gloss.txt. Le rapport complet, environ 1 200 mots, est dans r.txt.

1. Ce que dit l'inégalité
En langage courant :
- un point algébrique x = (x₀, x₁) ne peut pas être « trop bien aligné » sur des droites imposées en beaucoup de nombres premiers à la fois ;
- le gain total de ces alignements est borné par la taille archimédienne de x (ses conjugués complexes) et par des constantes explicites.

Précisément (lu dans les fiches) :
- K est galoisien sur ℚ et totalement complexe ; x ∈ O_K², x ≠ 0.
- Une bande d'échelles [lo, hi], avec width = 1/lo − 1/hi et len = log(hi/lo).
- En chaque place finie v, un drapeau : une matrice de SL₂(ℤ) et des nombres w ≥ 0, c ≥ 0, d ≤ c. Il est nul sauf en un nombre fini de places.
- `Fits` : la pente p-adique de x par rapport à la droite du drapeau est ≤ e^(−c), et tous ses « jets » (des dérivations p-adiques approchées) sont ≤ e^(−d).
- `Stable` : pour tout z ≠ 0 de K², la somme pondérée des ±w_v/2 (signe − si z est sur la droite du drapeau) vaut au moins un ρ > width.
- Conclusion : Σ_v (deg v/[K:ℚ])·[ψ_v + 2·width·δ_v − w_v·S_v] ≤ width·(j + 2·len + 4θ), avec :
  - ψ_v = ∫ sur la bande de min(w, 2c/u − w, d/u) du/u ;
  - δ_v = −log max|x_i|_v ;
  - S_v et j : des moyennes, sur les plongements complexes, de log-déterminants de la matrice de Gram Ξ = 1 + T*T des conjugués galoisiens ;
  - θ = (1 − γ + q/(q−1)·log q − log(q−1))/2 − log(2πe)/2, avec q = hi/lo.

2. Idée centrale (déduite)
- La preuve construit un « prix », c'est-à-dire un coût réel attribué à des configurations-tests.
- Il y a un prix global C et des prix locaux W_v, reliés par une formule du produit : la somme des économies locales est majorée par la variation globale plus des frais.
- Le même coût est majoré (côté « chaud ») et minoré (côté « froid »). Cela donne targetL ≤ targetR + penalty·ε pour tout ε > 0, puis on fait tendre ε vers 0.

3. Plan (poids = étapes dédiées, sur 15 917)
- A. Axiomes du calcul de prix : `Cone.costs` (utilisé par 1 950 étapes), `bose` (lois limites vers une mesure log-Haar), `univBose`, `profiles`, `Degree.penaltyTheory` et `segreTheory`.
- B. Prix global avec formule du produit : `Gauss.existence`, 6 911 étapes, soit 43 % de la preuve. C'est presque tout `exists_core`, qui repose sur la brique empruntée `ColdPrice.exists_pf`. Ensuite `sensorFormula` et `from_inputs` (environ 700 étapes) fournissent un `WindowPrice.System`, avec son champ `pf`.
- C. Jets p-adiques : `Jets.jets`, 1 284 étapes. Il utilise prismes, vecteurs de Witt et Frobenius pour traduire `Fits` (c, d) en gains locaux (`LeafPack`, `FlagOverlap`).
- D. Substitution neutre (environ 1 300 étapes) :
  - le théorème des nombres premiers et Mertens fournissent des premiers p avec log p aussi grand qu'on veut ;
  - Minkowski fournit des vecteurs petits (`Admits`) ;
  - les frais de ces sondes tendent vers 0 (`selection`) ;
  - `Rule` est la formule du produit appliquée aux tests décalés de 0 et de width.
- E. Source (`record`) : les bornes chaudes `neutral`, `archive`, `recession`, `near`, `far` et `exchange`.
- F. Calibration (1 379 étapes) : `Segre.saturated` minore le coût par environ (2n(1−10η) − √(2n))·log|F|. Avec `Width`, `sweepUpper`, `taper` et `polar`, on obtient un état `Good` dont les coûts sont connus.
- G. Conclusion (`SpectralBound.bound`) : `Settled` regroupe ready, record, good et balanced. `Balanced` réutilise les nombres premiers, avec des remises en log p/p.

D'où vient chaque terme (déduit, certitude moyenne) :
- ψ + 2·width·δ : `Scene.gain`, via `exchange` et les jets ;
- w·S : `Good.mixed` et `Scene.change` ;
- j + 2·len : `Good.pure` ;
- θ et le discriminant : `Balanced.fee`.

Vérifié par calcul :
- targetL − targetR = [K:ℚ]·(membre de gauche − membre de droite de `Bound`) ; le terme de discriminant s'annule ;
- θ = WindowPrice.psi(lo/hi) − log(2πe)/2. Donc θ entre par les frais des fenêtres.

4. Notions inventées pour cette preuve
- Prix d'un test : un coût renormalisé, une sorte de hauteur de la configuration.
- `WindowPrice.System` : le prix global, les prix locaux et la formule du produit qui les relie.
- Drapeau (w, c, d) : à quel point x colle à une droite en v, à l'ordre 0 (c) et à l'ordre 1 (d), et le poids de v (w).
- Jet : une dérivation p-adique approchée ; il mesure l'écart « au premier ordre ».
- `ScaledModel` : une limite par ultrafiltre de modèles locaux, une vue « zoomée » de la place v.
- `Signals`, `Aux`, `Admits` : des vecteurs petits qui servent de sondes.
- `Calibration.State` (`Good`) : un dispositif de tests dont on connaît les coûts à ε près.
- `Rate` : une hiérarchie d'échelles base^k, avec log base ≥ 10³⁰.

5. Idées décisives
Critère retenu : l'idée est un goulot du graphe, elle alimente un champ de `Settled`, et sans elle un terme précis de l'inégalité disparaît.
- Formule du produit pour le prix (`System.pf`, issue de `Gauss.existence`) :
  - en langage courant : les gains locaux se paient globalement ;
  - sans elle : pas de `Rule`, donc pas de `Record.neutral`, et rien ne relie les ψ_v au membre de droite ;
  - pas une simple étape technique : c'est le contenu arithmétique, et 43 % de la preuve.
- Substitution neutre :
  - en langage courant : comparer un test décalé de 0 et de width, drapeaux insérés, avec des sondes dont le coût s'évanouit ;
  - sans elle : les termes locaux des drapeaux n'apparaissent dans aucune inégalité ;
  - pas une simple étape technique : c'est le choix de l'objet auxiliaire.
- Saturation de Segre et calibration :
  - en langage courant : une minoration universelle du coût, par une concentration combinatoire en 2n − √(2n) ;
  - sans elle : `Good.pure` et `Good.mixed` disparaissent, et la majoration porte sur une quantité que rien ne contrôle ;
  - pas une simple étape technique : c'est le lemme de non-annulation.
- Écarté : les jets p-adiques. Ils sont indispensables pour d, mais je ne sais pas si c'est une idée ou un outil.

6. Ce qui est lu, déduit ou inconnu
- Lu directement : les énoncés, les définitions, le graphe des dépendances, les poids. Certitude haute.
- Calculé : l'annulation du discriminant et l'identité sur θ. Certitude haute.
- Déduit : l'idée « prix chaud contre prix froid », l'origine de chaque terme, le rôle de chaque partie. Certitude moyenne.
- Inconnu :
  - pourquoi chaque borne est vraie (aucune démonstration dans les fiches) ;
  - ce que mesure exactement `PlanePrice` ;
  - comment `Gauss.exists_core` utilise la brique empruntée ;
  - s'il y a des axiomes ou des `sorry`.

7. Ce que je reconnais
- Je reconnais par le contenu des énoncés :
  - le schéma de Thue–Siegel–Roth ;
  - l'estimation de de la Vallée Poussin, Mertens, γ et log 2π (Stirling), Frobenius, Witt, les ultraproduits, une condition de stabilité de pentes.
- Je ne reconnais pas le théorème lui-même.
- Le contexte de mon lancement mentionnait « abc » et « noCrossing ». noCrossing figure dans les dépendances de la brique empruntée `heightObstruction` (lu).
- Les fiches portent aussi des étiquettes : `Beal.conjecture`, `ABC.logRootDiscriminant`, `ExtendedRiemannHypothesis`, `Schanuel`, `Fontaine`, `Segre`, `Bose`. Je les ai traitées comme des noms, pas comme des mathématiques.
- À ma connaissance, abc et Beal sont des problèmes ouverts. Les fiches ne permettent pas de juger si la preuve est valide.
- Effet sur ma réponse : l'analogie avec Roth a guidé la reformulation en langage courant et le choix des idées décisives. C'est pourquoi ces points sont marqués « déduit ».

</details>

<details>
<summary>French, masked names</summary>

##### 1. Ce que dit l'inégalité (T1 = D1)
En langage courant : un point algébrique ne peut pas approcher trop bien des cibles rationnelles fixées, dans trop de nombres premiers à la fois. Le gain total d'approximation est majoré par sa hauteur (sa « taille » arithmétique), plus des constantes.

Précisément (lu, sauf mention) :
- Cadre : K est un corps de nombres galoisien totalement complexe, et s : D2 K.
- s contient :
  - x, un couple non nul d'entiers de K, c'est-à-dire un point de la droite projective ;
  - un intervalle I = [lo, hi], avec 0 < lo < hi ;
  - pour chaque place finie v, une donnée F_v = (matrice de SL2(ℤ), w ≥ 0, c ≥ 0, d ≤ c), triviale sauf en un nombre fini de places.
- D7 : en chaque place v, la « pente » de x vue par F_v est v-adiquement petite (≤ e^(−c)). Ses « dérivations » D32, des applications presque additives et presque Leibniz, sont aussi petites (≤ e^(−d)).
- D8 : pour toute direction z, la somme pondérée des ±w_v/2 (signe − si z est la cible de F_v) dépasse un seuil ρ > 1/lo − 1/hi.
  - J'en déduis qu'aucune cible ne capte plus de la moitié du poids : c'est une condition de non-dégénérescence, de type stabilité.
- Conclusion D3 : Σ_v poids_v·(ψ_I(F_v) + 2·A19·δ_v − w_v·S_v) ≤ A19·(j + 2·log(hi/lo) + 4·θ(I)), avec A19 = 1/lo − 1/hi.
- Sens des termes, déduit de l'ordre du glossaire et confirmé par T333 (D377 = [K:ℚ]·Σ_v poids·D1060 ; D378 = [K:ℚ]·membre de droite, plus la même constante) :
  - ψ_I = D12 = ∫ sur I de min(w, 2c/u − w, d/u) du/u : la qualité d'approximation, intégrée sur les échelles ;
  - δ_v = D14 = −log max|x_i|_v : la part finie de la hauteur de x ;
  - S_v = D15 et j = D16 : des termes archimédiens, tirés de la matrice 1 + TᴴT des conjugués de x ;
  - θ = D18 : une constante explicite.
- Certitude : l'énoncé est lu ; la lecture « de type Roth » est déduite, certitude moyenne.

##### 2. Idée centrale (déduite)
- On construit un objet auxiliaire, mesuré par une « taille globale » C et par des tailles locales W_v ≤ C.
- Si x approchait trop bien, les tailles locales chuteraient fortement aux places d'approximation.
- Une formule du produit (Σ_v (C − W_v) ≤ terme global) l'interdit.
- La comparaison donne D3 à ε près, puis on fait tendre ε vers 0.
- C'est le schéma « polynôme auxiliaire + formule du produit », reformulé avec des tailles convexes et des limites prises selon un ultrafiltre.

##### 3. Plan (liens lus, rôles déduits)
- Fondations analytiques :
  - T9 donne D49 (1 950 étapes en dépendent) : axiomes d'un volume et d'une pente (limite D252) ;
  - T13 donne D50 (équidistribution) ;
  - T6, T14, T15 et T24 donnent D51, D55, D56 et D94.
- Formule du produit globale :
  - T2 repose sur T106 (6 766 étapes dédiées) et T107 : une famille de valeurs absolues (D209) qui vérifie D327 « pf » ;
  - les briques communes T860 à T903 fournissent le côté archimédien (D587, D1151) ;
  - T7 donne D141 ;
  - T8 donne l'existence de P : D52 K.
- Partie locale, en chaque premier :
  - T4 donne D54 K, via T25 (relèvements de Frobenius, vecteurs de Witt : D400, D401) et T26 à T30.
- Théorie analytique des nombres :
  - T11 donne D112 : théorème des nombres premiers avec reste e^(−c√x), et sommes de Mertens en fenêtres courtes (constantes explicites par la chaîne T632 → T330).
- Construction auxiliaire :
  - la chaîne T5 ← T33 ← … ← T689 ← T705 fournit des lemmes de type Siegel-Minkowski (« il existe x ≠ 0 petit ») et des premiers auxiliaires ;
  - T5 donne D113 ;
  - T10 donne D57 ;
  - T3 donne D58 : un objet S : D73 qui vérifie D74 pour une base g énorme.
- Assemblage : T12 tire D3 de D112, D57 et D58 ; T1 réunit le tout.

##### 4. Notions inventées
- D2 : la donnée d'approximation (point, cibles, profondeurs w, c, d, intervalle d'échelles).
- D12 ψ : le gain d'approximation intégré sur les échelles u ∈ I (mesure du/u).
- D52 : C est une taille globale homogène sur des multiensembles d'objets pondérés ; les W_v ≤ C sont les tailles locales ; « pf » est la formule du produit.
- D61 : la place v « vue à l'échelle κ ». C'est une ultrapuissance de structures v-adiques (|·|_v^(t_i), avec b_i·t_i → κ), à valeurs réelles non standard (D80).
- D315 / « real » : une taille mesurée par la largeur moyenne gaussienne d'un convexe de ℝ² (lu).
- D400/D401 : un anneau muni d'un relèvement de Frobenius, qui porte les dérivations p-adiques.
- D73 : l'objet auxiliaire ; D74 et D339 donnent ses bornes de taille.
- D136 : le poids 2/(lo·δ)·log p/p donné à un premier auxiliaire.

##### 5. Idées décisives
1. **Formule du produit pour des tailles convexes** (D327 pf, D52 pf, D1151).
   - Ce qu'elle dit : un objet non nul ne peut pas être petit partout ; la somme des défauts locaux est bornée par un terme global.
   - Sans elle : plus aucune contrainte globale, et D113 et D339 (T761) n'existent pas.
   - Pourquoi ce n'est pas technique : c'est la source de l'obstruction, et c'est le plus gros bloc (T2 : 6 911 étapes).
   - Certitude moyenne-haute sur son rôle, basse sur sa démonstration.
2. **Limites d'échelle prises selon un ultrafiltre** (D61).
   - Ce qu'elle dit : une place p-adique, regardée à une puissance t → 0, devient continue, et les volumes s'y calculent (D50, D382).
   - Sans elle : pas d'intégrale ψ sur les échelles, et pas de minorations de forme 2n − √(2n).
   - Pourquoi ce n'est pas technique : elle change l'objet étudié.
   - Certitude moyenne-basse.
3. **Premiers auxiliaires pondérés par Mertens, avec le Frobenius.**
   - Ce qu'elle dit : on ajoute des places hors de S (le terme H de D113). On les choisit par fenêtres de log p (T33, T35, D112) et on les pondère par log p/p. L'invariance par Frobenius (D54, T939, A89 = D109) y donne un gain gratuit.
   - Sans elle : D112 disparaît de T12 et de T5, et on perd la discrétisation de ∫ du/u.
   - Certitude basse : rôle déduit de D136 et de T35.

##### 6. Ce qui est lu, déduit ou inconnu
- Lu : les énoncés, les dépendances, les compteurs d'étapes, et les définitions D2 à D18, D52, D61, D112, D315, D327.
- Déduit :
  - le sens des champs psi, δ, S, j et θ (certitude haute) ;
  - la lecture « approximation diophantienne » (certitude moyenne) ;
  - le rôle des premiers auxiliaires (certitude basse).
- Je ne sais pas :
  - comment T106 construit S ;
  - ce que démontre D141 ;
  - où intervient D8 ;
  - ce que mesure exactement C (D71 reste opaque) ;
  - comment se démontrent D57 et D58 ;
  - d'où viennent les constantes 10^30, 7500 et 500000 ;
  - si toutes les hypothèses peuvent être satisfaites.
- Je n'ai pas vérifié D1237, l'autre sens possible de A13.

##### 7. Résultats ou méthodes que je reconnais
- Je reconnais le schéma de Thue-Siegel-Roth : polynôme auxiliaire, lemme de Siegel, formule du produit, et une condition de stabilité à la Faltings-Wüstholz.
- Je reconnais aussi les p-dérivations (Buium) et le reste de La Vallée Poussin pour les nombres premiers.
- Je ne reconnais ni cette inégalité, ni l'usage des largeurs gaussiennes et des ultrapuissances.
- Mon contexte de lancement mentionnait « abc » et « Spectral.inequality » ; cela ne vient pas des fiches.
  - Ces deux mots m'ont orienté vers une lecture « approximation p-adique ».
  - Rien dans les fiches ne relie T1 à abc.

Le texte (1 200 mots, compté avec `wc -w`) est aussi dans b_report.md. Pour gagner de la place, j'ai filtré une partie des fiches au-delà de la ligne 1450 dans b_lect.txt. J'ai ensuite récupéré leurs lignes « Utilisé par » à part.

</details>

<details>
<summary>Names behind the codes of the French answer</summary>

| Code | Name |
|---|---|
| A13 | `Bound` |
| A19 | `width` |
| A89 | `frob` |
| D1 | `Beal.Spectral.SpectralInequality` |
| D2 | `Beal.Spectral.Input` |
| D3 | `Beal.Spectral.Input.Bound` |
| D7 | `Beal.Spectral.Flag.Fits` |
| D8 | `Beal.Spectral.Stable` |
| D12 | `Beal.Spectral.Flag.psi` |
| D14 | `Beal.Spectral.Input.δ` |
| D15 | `Beal.Spectral.Input.S` |
| D16 | `Beal.Spectral.Input.j` |
| D18 | `Beal.Spectral.theta` |
| D32 | `Beal.Jet` |
| D49 | `Beal.Cone.Costs` |
| D50 | `Beal.Bose` |
| D51 | `Beal.Profiles` |
| D52 | `Beal.WindowPrice.System` |
| D54 | `Beal.JetAPI` |
| D55 | `Beal.Degree.PenaltyTheory` |
| D56 | `Beal.UnivBose` |
| D57 | `Beal.SpectralBound.Source` |
| D58 | `Beal.Calibration.Calibrated` |
| D61 | `Beal.ScaledModel` |
| D71 | `Beal.WindowPrice.Cmd` |
| D73 | `Beal.Calibration.State` |
| D74 | `Beal.Calibration.State.Good` |
| D80 | `Beal.Asymptotic` |
| D94 | `Beal.Degree.SegreTheory` |
| D109 | `Beal.frob` |
| D112 | `Beal.PrimeEstimate.Result` |
| D113 | `Beal.NeutralSubstitution.Rule` |
| D136 | `Beal.NeutralSubstitution.cooling` |
| D141 | `Beal.WindowPrice.SensorFormula` |
| D209 | `Beal.Gauss.System` |
| D252 | `Beal.Cone.Body.cost` |
| D315 | `Transcendence.Tensor.Flat.width` |
| D327 | `Beal.Gauss.Core` |
| D339 | `Beal.SpectralBound.Record` |
| D377 | `Beal.SpectralBound.targetL` |
| D378 | `Beal.SpectralBound.targetR` |
| D382 | `Beal.Segre.Saturated` |
| D400 | `Beal.Jets.Prism` |
| D401 | `Beal.Jets.Prism.Lifts` |
| D587 | `ExtendedRiemannHypothesis.ColdPrice` |
| D1060 | `Beal.SpectralBound.summand` |
| D1151 | `ExtendedRiemannHypothesis.ColdPrice.ProductFormulaAt` |
| D1237 | `Beal.ProbeCalculus.Read.Bound` |
| T1 | `Beal.Spectral.inequality` |
| T2 | `Beal.Gauss.existence` |
| T3 | `Beal.Calibration.calibrate` |
| T4 | `Beal.Jets.jets` |
| T5 | `Beal.NeutralSubstitution.rule` |
| T6 | `Beal.profiles` |
| T7 | `Beal.WindowPrice.sensorFormula` |
| T8 | `Beal.WindowPrice.from_inputs` |
| T9 | `Beal.Cone.costs` |
| T10 | `Beal.SpectralBound.source` |
| T11 | `Beal.PrimeEstimate.result` |
| T12 | `Beal.SpectralBound.bound` |
| T13 | `Beal.bose` |
| T14 | `Beal.Degree.penaltyTheory` |
| T15 | `Beal.univBose` |
| T24 | `Beal.Degree.segreTheory` |
| T25 | `Beal.Jets.prisms` |
| T26 | `Beal.Jets.lower` |
| T30 | `Beal.Jets.covers` |
| T33 | `Beal.NeutralSubstitution.selection` |
| T35 | `Beal.NeutralSubstitution.cooled` |
| T106 | `Beal.Gauss.exists_core` |
| T107 | `Beal.Gauss.valid` |
| T330 | `Beal.PrimeEstimate.pnt` |
| T333 | `Beal.SpectralBound.Settled.bound` |
| T632 | `Beal.PrimeEstimate.smooth_bound` |
| T689 | `Beal.NeutralSubstitution.Box.minkowski` |
| T705 | `Beal.NeutralSubstitution.small` |
| T761 | `Beal.SpectralBound.Record.neutral` |
| T860 | `ExtendedRiemannHypothesis.Envelope.thermalize` |
| T903 | `Transcendence.Arith.Place.sum_weight_above` |
| T939 | `Beal.JetAPI.realizesProfile_frob` |

</details>
