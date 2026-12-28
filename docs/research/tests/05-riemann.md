# Blind test 5: The extended Riemann hypothesis

Run on 2026-12-28. Protocol, findings and limits: [blind tests](../blind-tests.md).

- Statement: Every zero of the zeta function in the critical strip has real part 1/2. Proved for the zeta functions of all number fields.
- Main theorem of the test: `OAI.NumberTheory.ExtendedRiemannHypothesis.riemannHypothesis`
- Steps: 16,465
- Sheets given: 75, and 10 of the known part, shared with abc
- Answer key taken from: the Lean code and its comments. The paper was opened after tests 5 and 6
- French pass, with names: 186 k tokens, 1 min 52 s
- French pass, masked names: stopped
- English pass, with names: 180 k tokens, 1 min 35 s
- English pass, masked names: not run
- Model: Claude Opus 5.5 and 5.6 for the French pass, Claude Opus 5.5 and 5.6 for the English pass

## Result

`yes`: found. `partly`: found without the detail. `no`: missed.

The points come from the answer key, written before the answers were read. Some are grouped or reworded. Full key: below.

| Point of the plan | French, names | English, names |
|---|---|---|
| By contradiction: a zero off the critical line | yes | yes |
| Such a zero forces an excess of primes | yes | yes |
| One quantity, the "gain", measured with prices | yes | yes |
| Upper bound with the excess, no bound by construction | yes | yes |
| Contradiction between the two | yes | yes |
| The unbounded gain is built with digits and carries | partly | partly |
| Parts of this construction | partly | partly |
| Classical Riemann as a case of the statement for all number fields | yes | yes |

## What the agents found, French pass

- Suppose a zero off the critical line. It forces an excess of primes at scales as large as wanted.
- With this excess, a quantity called the gain stays bounded.
- A construction makes the gain as large as wanted. Contradiction.

## What they missed, French pass

- Why the excess bounds the gain. The agent names `arithmeticBound` as its largest obscure part. Hence test 6.
- The inside of the construction: clock, resonance, carries.

## English pass

- Same steps, same questions, same points. Sheets, questions and answers in English.
- Same marks as the French pass, point by point.
- The largest obscure part changes. French agent: the upper bound, `arithmeticBound`. English agent: the construction of the unbounded gain.
- On the upper bound, the English agent gives the outline: sensors placed at the extra primes, and a product formula, cap the gain.
- Masked version not run in English: the French one was stopped by the safety filter.

## Reliability

- Masked version: stopped by an automatic safety filter at line 700 of 3,012. Not marked, not run again. Its partial answer is below.
- Names help: `critical_line_of_comparison` tells its role. No masked version measures how much.
- The agents were told to open one file and nothing else. The list of the files they opened was checked after the test.
- One AI wrote the key and marked the answers. No mathematician checked the marks.

## Steps given

<details>
<summary>75 sheets</summary>

- `riemannHypothesis`
- `dedekindZeta_criticalLine`
- `gainLowerBound`
- `Primes.primeTarget`
- `arithmeticBound`
- `Mask.law`
- `Transcendence.Arith.Thesis.Test.zetaPair`
- `hasDigitCircuits`
- `Primes.frobAnalytic`
- `LocalData.envelope`
- `Bose.law`
- `Primes.excess_of_zero`
- `Mask.law_of_bose`
- `Transfer.transfer`
- `DigitSum.unboundedGain_of_digitCircuits`
- `Activation.High.law`
- `readKnowledge`
- `Activation.Extraction.law`
- `Activation.Gain.law`
- `Activation.LowSensors.law`
- `Primes.chebotarev`
- `Activation.Sensors.law`
- `Transcendence.Arith.Thesis.Test.thetaStar_pair`
- `Resonance.pulse`
- `Clock.digit`
- `classFieldTheory`
- `LocalData.phaseLaw`
- `Graded.law`
- `Bose.laws`
- `Primes.Gaussian.explicit`
- `ColdPrice.valid_sup`
- `Activation.Extraction.Lane.copy_le`
- `Fan.splitting`
- `Clock.jobThm`
- `Reflection.Mirror.mirrorBound`
- `Resonance.depthTransfer`
- `Resonance.digits`
- `Transcendence.Arith.CFT.NormBound.assemblyStep`
- `Graded.laws`
- `Probes.rulebook`
- `Resonance.pulseSaturation`
- `LocalData.phaseLaw_of_paired`
- `Transcendence.Arith.CFT.Existence.assemblyStep`
- `Clock.Upgrade.digit`
- `Price.maskCost_marginal`
- `Transcendence.Arith.CFT.CycloAux.assemblyStep`
- `Clock.formulaThm`
- `spectralPrice`
- `Resonance.Tangent.Context.boost`
- `Clock.Pitch.exists_geometry`
- `Reflection.Mirror.Twist.statement`
- `LocalData.Valid.of_tag`
- `Transcendence.Arith.CFT.Kummer.induction_aux`
- `Probes.exists_tariff`
- `Clock.Upgrade.Batch.finish`
- `Clock.Window.hasTemplate`
- `Resonance.Tangent.Context.local_boost`
- `TensorRate.flatLaw_of_jointConvexity`
- `Clock.Formula.of_template`
- `Transcendence.Arith.CFT.Kummer.existence_kummer`
- `TensorRate.priceHull`
- `Clock.Window.Problem.to_template`
- `LinearAlgebra.SpectralBooks.flatDiagonalLaw`
- `Resonance.Tangent.Context.power`
- `Clock.Formula.solve`
- `Clock.Window.Problem.good_bit`
- `LinearAlgebra.SpectralBooks.centeredFlatDiagonalLaw`
- `Resonance.Tangent.Context.raw`
- `Clock.Window.Problem.good_f`
- `LinearAlgebra.SpectralBooks.DiagonalPriceLawsOn.hasTangentMeanWidth`
- `Clock.Window.Problem.good_fast`
- `Clock.Window.Problem.split_fast`
- `hasDigitPrimes`
- `CriticalLine.riemannHypothesis`
- `critical_line_of_comparison`

</details>

<details>
<summary>10 sheets: known part, shared with abc</summary>

- `Price.Height.heightObstruction`
- `Envelope.thermalize`
- `Price.Height.exists_of_heightObstruction`
- `Transcendence.Schanuel.TensorPrice.stretch`
- `Transcendence.Schanuel.TensorPrice.AsymptoticOrder.of_prices`
- `Price.Height.archOnly_height`
- `Transcendence.Schanuel.Cube.Geodesic.space_of_segments`
- `Transcendence.Schanuel.TensorPrice.Price.ρ_sum`
- `Transcendence.Schanuel.TensorPrice.Price.summation`
- `Transcendence.Schanuel.TensorPrice.Price.sum_hit`

</details>

## Answer key

<details>
<summary>Full key, translated from French</summary>

Points to find (set before the answers, from the code and its comments; papers not read)

- 1. By contradiction: suppose a zero off the critical line.
- 2. Such a zero forces an excess of primes (in a Frobenius class), at arbitrarily large scales. Goes through a Galois extension, Chebotarev, class field theory.
- 3. Common measure: the "gain", an excess price normalised per lane, on admissible configurations.
- 4. Upper bound (arithmeticBound): when there is an excess of primes, the gain of every admissible configuration stays bounded. Comes from the price machine and its product formula.
- 5. Lower bound (gainLowerBound): a geometric construction gives a gain as large as wanted.
- 6. Contradiction between 4 and 5: this is the hinge critical_line_of_comparison.
- 7. Construction of 5: add digits in base q (digit sum), digit circuits, carries.
- 8. A digit circuit comes from Clock + Resonance.pulse + Fan.splitting (Reflection).
- 9. The classical Riemann hypothesis is the case of the field of rationals in a statement for all number fields.
Decisive idea expected: 2 (zero -> too many primes) set against 4 and 5 (bounded gain against unbounded gain).

</details>

## Answers of the agents

- Original texts, not translated: the French pass answered in French. Local file paths shortened, headings resized.
- The answers may hold errors. They are kept as they are.

<details>
<summary>English, with names</summary>

**Blind test: answer (English, ≤1200 words)**

**1. What the theorem says, and the form it is proved in**
The main sheet says `RiemannHypothesis` holds. This is the library's statement of the classical Riemann Hypothesis: every non-trivial zero of ζ has real part 1/2.
It is actually proved in a stronger form, `CriticalLine`. For every number field K, the function (s−1)·ζ_K(s) (Dedekind zeta) has an entire continuation g with g(1) ≠ 0, and every zero of g in the strip 0 < Re s < 1 lies on Re s = 1/2. That is the Riemann Hypothesis for all Dedekind zeta functions, hence the "Extended" in the namespace.
The last step (`CriticalLine.riemannHypothesis`) is short, 13 steps. It specialises to K = ℚ, where ζ_ℚ = ζ.

**2. Type of proof and central idea**
The proof is by contradiction, and it compares an upper bound with a lower bound (`critical_line_of_comparison`).
Assume some ζ_K has a zero off the line. That zero produces a surplus of primes in certain bands, an "excess" against the share Chebotarev predicts. Under that surplus, a cost quantity called the `gain` stays bounded. A separate construction, with no hypothesis, shows the gain can be made arbitrarily large. Both bounds hold at almost every large scale, while the excess occurs at infinitely many scales. They meet at some scale, which gives the contradiction.

**3. The plan**
- **Primes / analytic part (`Primes.primeTarget`).** If `CriticalLine` fails, it gives a Galois field K satisfying a Chebotarev statement. For every prime q, it also gives a Galois element h and scale parameters such that `Scale.Excess h` holds frequently along large scales. It is built from:
  - class field theory (`classFieldTheory`, Hecke L-functions), giving Frobenius-weighted prime sums with controlled poles (`FrobAnalytic`);
  - a Gaussian-smoothed explicit formula (`Gaussian.explicit`);
  - `excess_of_zero`, which turns a zero with 1/2 < Re ρ < 1 into an excess;
  - zeros with Re < 1/2, which I deduce are mirrored by the functional equation (Tate's thesis bricks `zetaPair`, `ReflectsZeros`).
- **Digit primes (`hasDigitPrimes`).** For each K there are `DigitPrime`s with q as large as wanted. A digit prime is a prime ideal p with generators β_j of p^j, reductions mod q^j and lifts. The lifts cost about j·log q/[K:ℚ] in size ("digit cost").
- **Upper bound (`arithmeticBound`, about 7,000 private steps).** Under the excess, there are prices H on K and J on ℤ/q such that the gain is bounded by some B for every admissible configuration. It chains:
  - `LowSensors` places sensors;
  - `High` covers the configuration using the Chebotarev bands;
  - `Gain` is an activation inequality based on the product formula;
  - `Extraction` bounds J's cost after reduction mod q by the sensors' "bar";
  - all of these rest on `Mask.law`, `Bose.law`, `Graded.law`, `Transfer` and `LocalData.envelope`.
- **Lower bound (`gainLowerBound`, about 4,000 private steps).** For every H and J and q ≥ 10^6, `UnboundedGain` holds: admissible configurations with gain ≥ R exist for every R. It comes from `hasDigitCircuits`, i.e. "full digits" built by `Clock.digit`, from:
  - `Resonance.pulse`;
  - `Fan.splitting`;
  - `Clock.jobThm` / `Clock.formulaThm`, which are window/template combinatorics;
  - `readKnowledge`, the calculus of read costs.
  `DigitSum.unboundedGain_of_digitCircuits` then accumulates digit after digit.
- **Assembly.** The gain is both ≤ B and ≥ R with R > B at a common scale, which is impossible.

**4. Invented notions (what they measure)**
- **`Scale` / `Scale.Excess`.** A scale is integers b, m = b^J = q^u with bands of primes (unions of log-intervals). Excess means: in a band, the Frobenius-weighted prime count is at least log q/[K:ℚ] + b/m, more than equidistribution allows.
- **`primeWeight`.** The weight of a prime p is the sum over places of K above p with Frobenius g, times roughly log p/p. It is a Chebotarev-density prime counter.
- **`ColdPrice` / `Price`.** A cost function on tensor layouts in a "Plane", with a width W and a soft-max rule for sums, homogeneous under scaling. I read it as a "complexity price" of algebraic objects. The precise meaning is not clear to me.
- **`View`.** A finite family of equivalence relations indexed by points of the Plane. It records what information is visible or shared at each position.
- **`gain`.** (J-cost of the view after adding the final copies − H-cost of the view − charge of the low digits) / n. It is the average per-step saving from reducing mod q, relative to working over K.
- **`Low` / `charge` / `budget` / `Admissible`.** Low digits are elements of bounded width attached to a cell and a band. Charge and budget are integrals of how far a linear profile exceeds the cell's support. Admissible caps the total budget.
- **`DigitPrime` / `Digit` / `FullDigit`.** The q-adic expansion apparatus; a digit is an index j in [m, m·b²).
- **`Sensors` / `Tent` / `bar`.** Finite families of piecewise-linear test shapes; bar is the limit price these tests see.

**5. Decisive ideas (at most 3)**
- **Zero → prime excess (`excess_of_zero`).** An off-line zero makes the smoothed explicit formula oscillate. For every q, that forces bands holding more Frobenius primes than log q/[K:ℚ]. Without it, nothing links ζ to the arithmetic part. It is not technical: it converts analytic information into a combinatorial surplus at every q.
- **Arithmetic cap via the product formula (`arithmeticBound`).** If primes are over-abundant, sensors placed at those primes keep reduction mod q from saving more than a bounded amount: the gain is ≤ B. This is where the excess is used, against a product formula that balances local costs. Without it, the gain has no upper bound.
- **Unbounded gain by digit circuits (`gainLowerBound`).** Explicit constructions (resonance pulses, clocks, fans) make the per-step gain exceed any R, unconditionally. This is the other jaw of the comparison. It is the biggest invented machinery, so not a routine step.

**6. Sources and certainty**
- Read directly:
  - the main statement and the `CriticalLine` form;
  - the four hypotheses of `critical_line_of_comparison` and their definitions;
  - the definitions of gain, Excess, DigitPrime and Scale;
  - the dependency structure.
  Certainty is high that this is the logical skeleton.
- Deduced by me:
  - the contradiction (bounded vs unbounded at a common scale). Medium-high: frequently + eventually + eventually gives a common scale;
  - the role of the functional equation;
  - the everyday meaning of Price, View and gain. Low-medium.
- Not known from the sheets:
  - the proofs themselves;
  - what `Scale.large` really is (the sheets warn the filter can be unusual);
  - what Bose, Mask, Resonance, Clock and Fan mean concretely;
  - whether the definitions faithfully capture the intended mathematics.
- Largest block I do not understand: the whole lower-bound machine (`hasDigitCircuits` → Resonance, Clock, Fan, about 3,000 private steps), together with the Bose/Mask "press" laws under the upper bound. I do not know what they do.

**7. Recognition**
I recognise the target: the Riemann Hypothesis and its extended version for Dedekind zetas. It is a famous open problem, and as far as I know it has no accepted proof.
I recognise standard parts:
- Chebotarev density;
- class field theory and Hecke L-functions;
- Tate's thesis;
- explicit formulas linking zeros to prime sums;
- the "zero ⇒ prime-count oscillation" mechanism, a standard idea (Landau/Ingham-type).
The core method (cold prices, views, digit circuits, sensors, gain) matches nothing I know; it is not published mathematics I am aware of.
What that changed: I described the structure strictly as the sheets give it, with no endorsement. The sheets list only Lean's standard axioms. Even so, I cannot confirm from sheets alone that the formalisation is sound and that its definitions are non-degenerate. A real proof here would be historic, so I treat this one with strong caution. Several steps are packaged as "Law" statements whose proofs I cannot see, which reinforces that caution.

Working file: none created.

</details>

<details>
<summary>French, with names</summary>

##### 1. Le théorème et la forme réellement démontrée

- **Énoncé final** : `RiemannHypothesis`, l'hypothèse de Riemann telle que la bibliothèque Lean la définit. *Lu.*
- **Forme démontrée** : `CriticalLine`, une version étendue aux fonctions zêta de Dedekind. Pour tout corps de nombres K, la fonction (s−1)·ζ_K(s), définie pour Re s > 1, se prolonge en une fonction g partout dérivable, avec g(1) ≠ 0, et tout zéro de g dans la bande 0 < Re s < 1 a sa partie réelle égale à 1/2. *Lu.*
- RH s'en déduit en prenant K = ℚ (`CriticalLine.riemannHypothesis`, 13 étapes). *Lu pour le lien. Le choix K = ℚ est déduit, quasi certain.*
- Selon la fiche, le théorème n'utilise que les trois axiomes standards de Lean. *Lu.* Je ne peux pas vérifier que la preuve compile ni que les définitions sont fidèles.

##### 2. Type de preuve et idée centrale

C'est une **preuve par l'absurde, par comparaison de deux bornes**. *Lu dans `PrimeTarget` et `critical_line_of_comparison`. Certitude haute.*

- On suppose un zéro hors de la droite critique.
- Ce zéro produit un **excès de nombres premiers**. Dans certaines « bandes » logarithmiques, le poids des premiers d'une classe de Frobenius donnée dépasse la valeur attendue (log q / [K:ℚ]) d'une marge b/m. Cela arrive à une infinité d'échelles, et pour tout premier q.
- Sous cet excès, une quantité appelée **gain** reste **bornée** (`ArithmeticBound`).
- Or, sans aucune hypothèse, ce gain est **non borné** (`GainLowerBound`).
- Les deux résultats s'appliquent à une même échelle, d'où la contradiction.

*Déduit des quantificateurs* : `UnboundedGain` fournit d'abord une constante C. `ArithmeticBound` donne ensuite une borne B pour ce C. On prend R = B + 1. Il faut un premier q ≥ 10⁶ ; `HasDigitPrimes` en fournit d'aussi grands que voulu.

##### 3. Le plan

1. **Partie analytique, `Primes.PrimeTarget`** (environ 1 500 étapes propres).
   - La théorie du corps de classes complète est assemblée : réciprocité, existence, Kummer, cyclotomie.
   - Elle donne les fonctions L de Hecke, d'où `FrobAnalytic` : pour chaque élément g du groupe de Galois, la série des poids des premiers de Frobenius g a des résidus contrôlés, et une valeur 1/d en s = 1 sur la droite Re = 1.
   - On en tire `Chebotarev` : densité des premiers dans les bandes, plus des premiers totalement décomposés.
   - On en tire aussi `excess_of_zero` : un zéro avec 1/2 < Re ρ < 1 donne, via une formule explicite à noyau gaussien et un lissage, un excès « fréquent » aux grandes échelles.
   - *Déduit* : le cas Re ρ < 1/2 est renvoyé à Re ρ > 1/2 par symétrie (`ReflectsZeros`). Le passage à une extension galoisienne utilise `violating_field` et `exists_top_field`.
2. **`HasDigitPrimes`** : il existe des premiers « à chiffres » q arbitrairement grands. *Déduit de la définition* : c'est un idéal premier p de K de résidu ℤ/q, avec des réductions modulo qʲ, des relèvements de taille contrôlée et des générateurs βⱼ de pʲ. Ce sont des chiffres en base q dans K.
3. **Borne supérieure, `ArithmeticBound`** (environ 7 000 étapes propres, le plus gros bloc). Sous l'excès et Chebotarev, on construit deux prix, H sur K et J sur 𝔽_q, qui rendent le gain borné. Les ingrédients sont nombreux :
   - lois `Mask`, `Bose` et `Graded` (inégalités sur une « pression ») ;
   - `Transfer` ;
   - cinq lois `Activation` : `Sensors`, `Gain`, `High`, `Extraction`, `LowSensors` ;
   - `LocalData.envelope` ;
   - une formule du produit pour les prix (`ColdPrice.exists_pf`).
4. **Borne inférieure, `GainLowerBound`** (environ 4 000 étapes propres). Elle passe par des « circuits de chiffres » (`HasDigitCircuits`), obtenus par :
   - une horloge (`Clock`) et des fenêtres polynomiales ;
   - des impulsions de résonance (`Resonance.pulse`) ;
   - une borne miroir appuyée sur un prix spectral ;
   - un découpage en éventails (`Fan.splitting`) ;
   - les règles de lecture `ReadKnowledge`.

   `unboundedGain_of_digitCircuits` en tire ensuite le gain non borné.
5. **Assemblage** : `critical_line_of_comparison`.

##### 4. Notions inventées (ce qu'elles mesurent)

- **`ColdPrice` / `Price`** : un coût logarithmique attribué à un tenseur disposé sur des points du plan. Il s'additionne sur les produits tensoriels. Sur une somme, il se comporte comme un maximum adouci, pénalisé par la **largeur gaussienne moyenne** de l'ensemble des points (`Flat.width`). « Cold » renvoie à la valeur absolue triviale : c'est une mesure de complexité combinatoire, pas de taille. *Définitions lues, interprétation déduite, certitude moyenne.*
- **`View`** : pour chaque point du plan, une relation d'équivalence sur des positions, c'est-à-dire un schéma de « qui partage quoi ». **`center`** donne le prix du tenseur constant 1 sur cette vue. *Lu, sens déduit.*
- **`gain`** : (prix sur 𝔽_q de la vue finale enrichie, moins prix sur K de la vue de départ, moins la `charge`), divisé par n. C'est le surcoût moyen, par étape, que produit la réduction modulo q par rapport au calcul dans K. *Lu.*
- **`Scale` / `Band` / `Excess`** : une échelle est faite d'entiers b et m, avec m = b^J = q^u, et de bandes, c'est-à-dire de réunions d'intervalles. L'excès dit que le poids des premiers dans la bande « cœur » dépasse sa valeur attendue de b/m, pour tous les décalages d'une bande H. *Lu.*
- **`DigitPrime`** : un premier de degré 1 avec écriture en chiffres en base q, de taille j·log q/[K:ℚ] + C. *Lu.*
- **`Low` / `charge` / `Admissible`** : des contraintes « basses » attachées à des cellules convexes, qui ont un coût (`charge`, en log q fois une intégrale angulaire). `Admissible` regroupe trois conditions :
  - des contraintes basses en nombre et en budget limités ;
  - des hauteurs bornées ;
  - le passage de tests spectraux.

  *Lu, sens déduit.*
- **`SpectralAlgebra` / `Momentum` / `Pass`** : une algèbre filtrée où chaque élément a un « spectre » de moments dans le plan. Ce spectre se comporte comme un support de Newton, sous-additif pour les produits. `Pass` signifie qu'un moment est hors du spectre. *Lu, analogie déduite.*
- **`Bose.press` / `Mask`** : une « pression » associée à un système de signaux polynomiaux pondérés, avec des lois d'encadrement quand on masque ou qu'on ajoute un « tap ». *Lu. Le sens m'échappe.*

##### 5. Idées décisives

1. **Pont zéro → excès de premiers** (`excess_of_zero` + `Chebotarev`).
   - *Ce qu'elle dit* : un zéro hors de la droite fait osciller la distribution des premiers d'une classe de Frobenius au point de produire un surplus mesurable et uniforme dans des bandes courtes, à une infinité d'échelles.
   - *Sans elle* : l'hypothèse à contredire ne s'exprime pas en arithmétique.
   - *Pourquoi ce n'est pas technique* : elle change de langage, de l'analyse complexe vers un dénombrement de premiers.
   - *Certitude* : haute sur le rôle, moyenne sur le mécanisme.
2. **L'excès borne le gain** (`ArithmeticBound`).
   - *Ce qu'elle dit* : *déduit, faible certitude*, un surplus de premiers décomposés fournit assez de « places » pour que la réduction modulo q ne coûte pas plus cher, en moyenne, que le calcul dans K. Une formule du produit sur les prix en serait le moteur.
   - *Sans elle* : l'excès n'a aucune conséquence exploitable.
   - *Pourquoi ce n'est pas technique* : c'est le cœur quantitatif, de loin le plus gros bloc.
3. **Le gain est toujours non borné** (`GainLowerBound`, circuits de chiffres).
   - *Ce qu'elle dit* : on peut fabriquer dans K des objets peu coûteux dont la réduction modulo q devient arbitrairement chère, grâce à une arithmétique de chiffres en base q (horloge, retenues, impulsions).
   - *Sans elle* : il n'y a pas de contradiction.
   - *Pourquoi ce n'est pas technique* : c'est une borne inférieure de complexité inconditionnelle.
   - *Certitude* : haute sur le rôle, faible sur le mécanisme.

##### 6. Ce qui est lu, déduit, inconnu

- **Lu, certitude haute** :
  - la structure logique : absurde, deux bornes contradictoires ;
  - les énoncés de `CriticalLine`, `PrimeTarget`, `ArithmeticBound`, `GainLowerBound` et `gain` ;
  - les tailles des blocs.
- **Déduit, certitude moyenne à faible** :
  - le sens intuitif des prix, des vues et du gain ;
  - le rôle de la symétrie des zéros ;
  - pourquoi l'excès borne le gain.
- **Les fiches ne permettent pas de savoir** :
  - les démonstrations elles-mêmes ;
  - si les définitions sont fidèles, en particulier si `RiemannHypothesis` est bien celle de Mathlib (je le suppose, l'indice est « Bibliothèque Lean : 1 élément ») ;
  - si l'ensemble a réellement été vérifié par Lean.
- **Plus gros bloc incompris** : `ArithmeticBound`, avec les lois `Activation.*`, `Bose`, `Mask`, `Transfer` et `LocalData.envelope`. Je ne sais pas pourquoi un excès de premiers y borne le gain. Juste après vient l'intérieur de `Resonance.pulse` et de `Clock`.

##### 7. Ce que je reconnais

- **Classique et connu de moi** : l'hypothèse de Riemann, les fonctions zêta de Dedekind et leur prolongement, Chebotarev, la théorie du corps de classes (réciprocité, existence, Kummer), la thèse de Tate (adèles, thêta et Poisson, équation fonctionnelle via `zetaPair`), les formules explicites à noyau gaussien.
- **Inconnu de moi** : la stratégie globale. Je ne connais aucune démonstration de RH. À ma connaissance, c'est un problème ouvert, et aucune méthode publiée ne passe par des « prix » de tenseurs, des largeurs gaussiennes ou des circuits de chiffres.
- Les briques communes s'appellent `Transcendence.Schanuel.*`, ce qui évoque la conjecture de Schanuel, elle aussi ouverte à ma connaissance.
- **Effet sur ma réponse** :
  - j'ai pu nommer la partie analytique avec assurance ;
  - j'ai traité la partie « prix » sans analogie connue, d'où les faibles certitudes ;
  - je rapporte la mention d'axiomes standards sans la tenir pour une preuve de validité. Une preuve de RH serait un résultat historique, et je ne peux contrôler ni la compilation ni la fidélité des définitions.

Aucun fichier de travail créé.

</details>

<details>
<summary>French, masked names, partial answer</summary>

Rapport partiel : mon exécution a été interrompue par un classifieur de sécurité. Ce n'est pas une erreur d'outil. Je n'ai lu que les lignes 1 à 700 du fichier, et je m'arrête là au lieu de relancer la même analyse.

Ce que j'ai lu directement dans les fiches (certitude élevée sur la lecture, aucune sur la validité) :
- T1 : l'énoncé est `RiemannHypothesis`. Il utilise seulement T2 et T3, et repose sur 16 464 étapes. Axiomes déclarés : les trois axiomes standards de Lean (`Classical.choice`, `Quot.sound`, `propext`).
- T2 : pour tout corps de nombres K, il existe une fonction g, définie et dérivable sur tout le plan complexe, telle que :
  - g(1) ≠ 0 ;
  - g(s) = (s−1)·ζ_K(s) quand Re s > 1, où ζ_K est la fonction zêta de Dedekind de K ;
  - tout zéro de g dans la bande 0 < Re s < 1 vérifie Re s = 1/2.
  C'est donc une forme « hypothèse de Riemann pour toutes les fonctions zêta de Dedekind ». T1 en découle sans doute en prenant K = ℚ, avec T3 pour le raccord. C'est une déduction de ma part : je n'ai pas lu la fiche de T3.
- T2 repose sur cinq blocs, T4 à T8. Ceux que j'ai vus :
  - T4, `D89`, le plus gros avec 7 058 étapes dédiées ;
  - T5, `D1`, avec 4 077 étapes ;
  - T6, `D62`, avec 1 518 étapes.
- T14 a la forme d'un raisonnement par l'absurde. Il part d'un zéro ρ avec 1/2 < Re ρ < 1, pour une fonction de type `D87`, et en tire l'existence d'un élément h du groupe de Galois et d'un `P`. Pour ce h et ce P, la propriété `D65 h` revient « fréquemment » le long du filtre `D16 q P`.
- T9 contient une condition numérique explicite, q ≥ 1 000 000.

Ce que je ne sais pas :
- Je n'ai pas lu les fiches de la ligne 701 à la ligne 3012, ni les briques communes, ni le glossaire.
- Je ne peux donc pas dire ce que mesurent `D1`, `D62`, `D89`, `D65`, `D16`, `D87` ou `D88`, ni quelle est l'idée centrale.
- Je ne peux rien affirmer sur les points 3 à 5 de la consigne (plan, notions inventées, idées décisives).
- Je ne sais pas non plus si la preuve est correcte. Lean ne garantit l'énoncé que si la compilation a vraiment réussi sans `sorry` ni axiome ajouté. Les fiches listent les axiomes de T1, mais je ne l'ai pas vérifié moi-même.

Reconnaissance (point 7) :
- Je reconnais l'énoncé : l'hypothèse de Riemann, problème ouvert à ma connaissance.
- La forme « pour tous les corps de nombres », avec un argument galoisien (T13, T14), m'évoque une stratégie qui passe par les fonctions L d'Artin et un théorème de densité de type Chebotarev. C'est une association de ma part, pas une lecture des fiches.
- Cette reconnaissance ne m'a fait rien ajouter d'autre à ce rapport.

Suite possible : relancer l'analyse dans une nouvelle session si vous le jugez utile. Je n'ai rien écrit dans le dossier `travail/`.

</details>

<details>
<summary>Names behind the codes of the French answer</summary>

| Code | Name |
|---|---|
| D1 | `ExtendedRiemannHypothesis.GainLowerBound` |
| D16 | `ExtendedRiemannHypothesis.Primes.Scale.large` |
| D62 | `ExtendedRiemannHypothesis.Primes.PrimeTarget` |
| D65 | `ExtendedRiemannHypothesis.Primes.Scale.Excess` |
| D87 | `ExtendedRiemannHypothesis.IsContinuation` |
| D88 | `ExtendedRiemannHypothesis.Primes.FrobAnalytic` |
| D89 | `ExtendedRiemannHypothesis.ArithmeticBound` |
| T1 | `ExtendedRiemannHypothesis.riemannHypothesis` |
| T2 | `ExtendedRiemannHypothesis.dedekindZeta_criticalLine` |
| T3 | `ExtendedRiemannHypothesis.CriticalLine.riemannHypothesis` |
| T4 | `ExtendedRiemannHypothesis.arithmeticBound` |
| T5 | `ExtendedRiemannHypothesis.gainLowerBound` |
| T6 | `ExtendedRiemannHypothesis.Primes.primeTarget` |
| T8 | `ExtendedRiemannHypothesis.critical_line_of_comparison` |
| T9 | `ExtendedRiemannHypothesis.hasDigitCircuits` |
| T13 | `ExtendedRiemannHypothesis.Primes.frobAnalytic` |
| T14 | `ExtendedRiemannHypothesis.Primes.excess_of_zero` |

</details>
