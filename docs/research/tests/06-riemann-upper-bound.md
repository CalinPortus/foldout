# Blind test 6: The extended Riemann hypothesis, inside the upper bound

Run on 2026-12-28. Protocol, findings and limits: [blind tests](../blind-tests.md).

- Statement: When a scale holds an excess of primes, the gain of every admissible configuration stays bounded.
- Main theorem of the test: `OAI.NumberTheory.ExtendedRiemannHypothesis.arithmeticBound`
- Steps: 7,058
- Sheets given: 81, and 10 of the known part, shared with abc
- Answer key taken from: the Lean code and its comments. The paper was opened after the answer
- French pass, with names: 152 k tokens, 2 min 16 s
- French pass, masked names: not run
- Run in French only

## Result

`yes`: found. `partly`: found without the detail. `no`: missed.

The points come from the answer key, written before the answers were read. Some are grouped or reworded. Full key: below.

| Point of the plan | Names |
|---|---|
| Two prices from one machine | yes |
| Sensors are added, each one has a cost | yes |
| The cost is compared with the local gains | yes |
| The excess of primes, counted `m` times, pays for the sensors | yes |
| Sensors added step by step at bounded cost | partly |
| The gain stays under 5 | yes |
| Role of the inner tools | partly |

## What the agents found

- The proof counts each prime `m` times: the small excess becomes larger than the size of the numbers studied.
- This surplus pays for "sensors" placed on the outputs.
- The sensors cover the outputs at a bounded cost: the gain stays under 5.

## What they missed

- The propagation from one batch of sensors to the next: seen in part.
- The exact role of the inner tools, `Bose`, `Mask`, `press`.
- The origin of the idea, which the paper gives: Stepanov's method for counting the points of a curve, simplified by Bombieri.

## Reliability

- No masked version.
- The question given to the agent named the mechanism to look for: why does the excess bound the gain?
- Lean bounds the gain by a constant. The paper makes it tend to 0. Both are enough for the contradiction.
- The agents were told to open one file and nothing else. The list of the files they opened was checked after the test.
- One AI wrote the key and marked the answers. No mathematician checked the marks.

## Steps given

<details>
<summary>81 sheets</summary>

- `arithmeticBound`
- `Mask.law`
- `LocalData.envelope`
- `Transfer.transfer`
- `Activation.High.law`
- `Activation.Extraction.law`
- `Activation.LowSensors.law`
- `Activation.Gain.law`
- `Activation.Sensors.law`
- `Activation.residue`
- `ColdPrice.exists_pf`
- `Bose.law`
- `Mask.law_of_bose`
- `LocalData.phaseLaw`
- `Activation.Extraction.Lane.copy_le`
- `Activation.Gain.law_of_thermal`
- `Transfer.compactness`
- `Activation.High.eventually_schedules`
- `Transfer.stage`
- `Activation.Sensors.pf_bar`
- `LocalData.envelopeLaw`
- `Transfer.build_chain`
- `Activation.LowSensors.eligible`
- `ColdPrice.ProductFormulaAt.exists_reduction`
- `Activation.High.step`
- `Price.LocalProductFormula.global`
- `Graded.law`
- `LocalData.phaseLaw_of_paired`
- `Bose.laws`
- `Activation.Extraction.Lane.amplify`
- `BoseInsertion.Setup.scalar_eq`
- `Activation.Sensors.pf_price`
- `Activation.Gain.design`
- `LocalData.relative_to_base`
- `Price.exists_residue`
- `Activation.LowSensors.pass`
- `Transfer.Resolution.product`
- `Activation.High.seed`
- `Transfer.resolve_pool`
- `BoseInsertion.Setup.cost_boxed`
- `Graded.laws`
- `LocalData.Valid.of_tag`
- `eq_integral_bose`
- `Transfer.resolve_one`
- `Activation.Gain.perturb`
- `Activation.Arch.pf_sensor`
- `Bose.press_mono`
- `Transfer.Localized.locate`
- `BoseMeasure.Market.result`
- `Graded.Transform.pick`
- `LocalData.Valid.frob`
- `LocalData.Valid.mul_add`
- `LocalData.Valid.paired`
- `LocalData.integral_phase_frob`
- `BoseMeasure.Market.identify`
- `LocalData.dwork_integral`
- `LocalData.balanced_of_separated`
- `BoseMeasure.unique`
- `LocalData.press_separated`
- `Activation.estimate`
- `Activation.Gain.thermal`
- `Activation.Extraction.exists_box`
- `Activation.LowSensors.Resolution.charged`
- `Activation.LowSensors.Resolution.cost`
- `Activation.Sensors.convex_bar`
- `Activation.Sensors.charged_generic`
- `Activation.LowSensors.Resolution.reaches`
- `Activation.Sensors.tendsto_price`
- `View.price_join_le_add`
- `Activation.LowSensors.Reaches.covers`
- `Activation.High.shape_small`
- `Primes.Scale.tendsto_b_real`
- `Activation.LowSensors.Resolution.Tuned.large`
- `Activation.High.Covers.install_covers`
- `Activation.Extraction.lows_le`
- `Activation.High.install_has_old`
- `Activation.LowSensors.ample`
- `DigitPrime.instFactPrimeQ`
- `Admissible.low`
- `Primes.Chebotarev.band`
- `View.withLows_sup`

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

Second pass: arithmeticBound. Why does an excess of primes bound the gain? (set before the answer, from the code)

- 1. Two prices H (over K) and J (reduction modulo q) come from one price with a product formula.
- 2. Sensors are added to the configuration: first low sensors, then high sensors on the outputs.
- 3. Each addition has a cost; the product formula compares it with the gains available at the finite places (Gain law, by differentiation).
- 4. The excess of primes gives a surplus: the places of two bands, with Frobenius, supply more gain than the cost. This is the step High.step.
- 5. Propagation: one installed batch of sensors supports the next, hence a complete covering at bounded cost per lane.
- 6. Extraction: this covering allows the outputs to be copied to the centre, at bounded cost. So gain <= 5.
- 7. Tools: Bose/Mask/Graded compute the pressure; LocalData.envelope bounds the local side; Transfer moves to a finite situation.
Decisive idea expected: 4 and 5 (the excess pays for the sensors, one after the other).

</details>

## Answers of the agents

- Original texts, not translated: the French pass answered in French. Local file paths shortened, headings resized.
- The answers may hold errors. They are kept as they are.

<details>
<summary>French, with names</summary>

**Lecture faite** : les 81 fiches (énoncés ; les listes « Utilise » survolées), les 10 briques, et environ 60 définitions du glossaire. Aucun autre fichier ouvert.

##### 1. Ce que dit le théorème

**En langage courant.** On prend un corps de nombres galoisien qui vérifie une forme de Chebotarev. On fixe un premier « chiffre » q. Il existe alors deux « prix » : H, global, et J, sa réduction modulo q. Ces prix vérifient la propriété suivante. À toute échelle assez grande où les premiers de Frobenius g sont en excès, le gain moyen d'une configuration admissible reste borné par une constante B.

**Précisément** (glossaire, `ArithmeticBound`) :
- Hypothèses : `NumberField K`, `IsGalois ℚ K`, `Primes.Chebotarev K`, et un `Q : DigitPrime K`.
- Conclusion : il existe H (un `ColdPrice K`) et J (un `ColdPrice (ZMod q)`) tels que, pour tous sa, g, C, il existe B avec la propriété suivante. Pour presque toute échelle s (filtre `large`), si `s.Excess g`, alors `gain H J V lows y ≤ B` pour tout (V, lows, y) `Admissible`.
- `gain = (J.center(V.withFinal lows y) − H.center V − charge lows) / n`. C'est le surcoût moyen, par cible y_j, du prix réduit mod q de la vue enrichie, par rapport au prix global de départ et aux charges des contraintes basses.
- `Excess g` : pour tout s dans la bande H, `core.weight(s/Xval) ≥ log q/d + b/m`. Le poids est `mass·dLog`, sommé sur les places de Frobenius g. Ici d = [K:ℚ] et `log q/d = digitCost`.
- `Activation.estimate` donne en fait B = 5.

##### 2. Pourquoi l'excès borne le gain

L'excès dit que les premiers de Frobenius g d'une bande portent plus de poids logarithmique que le coût d'un chiffre q-adique (log q/d), avec une marge b/m. Multiplié par m niveaux, ce poids dépasse la hauteur des cibles : `height = m·log q/d + C√log m`, et `C√log m + gain ≤ b` (fiche `seed`). L'écart est d'au moins `gain ≥ 2` (`Surplus.enough : h + gain ≤ m·core.weight + boost.weight`).

Chaque premier de Frobenius v fournit une congruence locale : `g•x ≡ x^p mod v` (`IsFrob`), ce qui donne des « tags » sur y_j. Par la formule du produit, des contraintes locales dont le poids dépasse la taille archimédienne coûtent très peu. L'erreur de chaque bloc est en `8·e^{−gain/2}`.

On peut donc installer, à coût total ≤ 3n, des capteurs qui couvrent les cibles à un grand premier auxiliaire. La réduction modulaire borne ensuite le prix réduit par ce coût. Sans excès, la marge disparaît et rien ne contrôle le coût.

##### 3. Plan

L'assemblage, lu dans `estimate`, donne gain ≤ 1 + 3 + ε ≤ 5 :
1. **LowSensors** (avec Transfer). On construit des capteurs S avec `S.bar ≤ H.center + charge + n`. Ils sont chargés à `n·m²b⁶⁰` (`budget`), couvrent les contraintes basses et rendent les cibles `Eligible`. Transfer passe des tags locaux aux algèbres spectrales par un argument de compacité, ou ultralimite (`Transfer.compactness`). Il convertit la condition `tag` d'`Admissible` en éligibilité.
2. **High** (Excess + Chebotarev + Gain). On étend S en T, qui couvre chaque z_j au premier ℓ avec `T.bar ≤ S.bar + 3n`. On procède par pas (`Step`, `Schedules`, `seed`). Chaque bloc coûte `hi·U + 8e^{−gain/2}·…`. Chebotarev fournit la `Density` des premiers de Frobenius, et `auxPrime` un premier totalement décomposé avec log p ∈ [m², 2m²].
3. **Gain/Thermal**. Ajouter des capteurs dont le poids premier dépasse h + r relève le bar d'au plus `peak·(U + 4e^{−r/2}Σ1/d)·2/r`. Thermal compare les prix locaux en v et le bar global. Il repose sur EnvelopeLaw ← PhaseLaw ← LocalData, où l'on trouve `dwork_integral` et `integral_phase_frob`.
4. **Extraction**. Si S couvre les contraintes basses et les z_j au grand premier p, alors `J.center(V.withFinal) ≤ S.bar + nε`. Cela passe par `exists_box` : la réduction mod p est injective sur une boîte, avec m² ≤ log p.
5. **Socle**. Mask/Bose fournissent la « pression » (`press`) et la mesure `bose`. `ColdPrice.exists_pf` fournit un prix H qui vérifie la formule du produit. C'est la plus grosse partie : 5 739 étapes dédiées. Ce prix vient des briques communes (`heightObstruction` → `ArchOnly` → `height` → `thermalize`), puis d'un passage à la limite par une tour de corps.

##### 4. Notions clés

- **ColdPrice / ProductFormulaAt** : un coût logarithmique des tenseurs, homogène. La formule du produit dit que la somme pondérée des prix locaux, plus le terme archimédien, est ≥ 0. C'est la version « prix » de Σ log|x|_v = 0.
- **Excess / BandExcess / primeWeight** : le poids des premiers de Frobenius g dans une bande. On le compare au coût d'un chiffre q-adique.
- **height** : la taille archimédienne admise pour les cibles, soit environ m chiffres.
- **Sensors, bar, Charged** : des capteurs (« tentes ») posés sur des éléments. `bar` est la limite du prix de masque sur un ultrafiltre. `Charged U` borne ce que coûte l'abaissement des tentes : c'est un budget.
- **Gains / Surplus** : le poids premier disponible au-delà de la hauteur, avec une marge `gain`.
- **Covers / CoversSmall** : les capteurs « voient » un élément à toutes les échelles q^n.
- **IsReduction / Extraction** : le prix réduit mod p est majoré par le prix global.
- **gain** : le surcoût moyen par cible, la quantité bornée.

##### 5. Idées décisives

**a. L'excès de premiers bat la hauteur (marge `Surplus.enough`).**
- *Ce qu'elle dit* : m fois le poids de Frobenius dépasse la hauteur d'au moins 2. Les erreurs sont alors amorties en e^{−gain/2}.
- *Sans elle* : le coût des pas de High n'est plus sommable. L'hypothèse Excess n'interviendrait nulle part.
- *Pourquoi ce n'est pas technique* : c'est le seul endroit où l'hypothèse arithmétique se change en borne.

**b. La formule du produit pour un prix global (`exists_pf`, `Sensors.Law.pf`).**
- *Ce qu'elle dit* : des contraintes locales en des premiers bornent le prix global.
- *Sans elle* : les congruences de Frobenius ne disent rien sur `bar`.
- *Pourquoi ce n'est pas technique* : c'est la plus grosse partie, et elle s'appuie sur une « obstruction de hauteur » externe.

**c. Le passage par un grand premier auxiliaire décomposé (Extraction + auxPrime).**
- *Ce qu'elle dit* : couvrir les cibles à un premier ℓ avec log ℓ ≈ m² rend la réduction injective. On peut alors comparer J, mod q, au bar global.
- *Sans elle* : on ne relie pas J.center à H.
- *Mon avis* : c'est plus structurel que la compacité de Transfer, mais je suis moins sûr que ce soit décisif.

##### 6. Ce qui est lu, déduit ou inconnu

- **Lu directement** : les énoncés, les définitions, et l'assemblage numérique 1 + 3 + ε ≤ 5. Les termes sont dans `LowSensors.Law`, `High.Law` et `Extraction.Law`. Certitude forte.
- **Déduit** : le calcul « m·(log q/d + b/m) ≥ height + gain » (assemblé à partir de `seed`, `height`, `Surplus`). Certitude moyenne à forte.
- **Déduit** : que les tags de Frobenius jouent le rôle de divisibilités locales. Certitude moyenne : `Tag` a des constructeurs `frob`, `dvd`, `mul`, mais leur contenu n'est pas donné.
- **Je ne sais pas** :
  - le sens précis de `Tent`, `Bose`, `press` et `Mask`, au-delà de leurs lois ;
  - pourquoi `dLog = (p−1)/p²·log p` ;
  - le rôle exact de Dwork dans PhaseLaw ;
  - comment `dedekindZeta_criticalLine` tire HRG d'ArithmeticBound (sans doute : un zéro hors de la droite critique forcerait un excès non borné ; c'est une supposition) ;
  - si la preuve contient des axiomes ou des `sorry` ;
  - ce que les briques importées (`HeightObstruction`, « Schanuel ») établissent vraiment.

##### 7. Ce que je reconnais

- **Le nom.** Le préfixe `ExtendedRiemannHypothesis` et la fiche `dedekindZeta_criticalLine` indiquent une preuve annoncée de l'hypothèse de Riemann généralisée pour les fonctions zêta de Dedekind. C'est un problème ouvert à ma connaissance. Je ne peux donc rien garantir sur la validité, et les fiches ne permettent pas de la vérifier.
- **Les outils.** Je reconnais des outils classiques : formule du produit, densité de Chebotarev, congruence de Frobenius, série de Dwork exp(π(X − X^p)) (`dwork_integral`), compacité par ultrafiltres. Je reconnais aussi l'idée de type Liouville : un entier algébrique non nul, petit en beaucoup de premiers, doit être grand à l'infini.
- **Ce que cela a changé.** Ces souvenirs ont guidé ma lecture de l'idée (a) et de la formule du produit. Le mécanisme précis, lui, vient des fiches. L'architecture « prix, capteurs, tentes » ne me rappelle aucune méthode connue.

Fichier lu : fiches.md. Aucun fichier de travail créé.

</details>
