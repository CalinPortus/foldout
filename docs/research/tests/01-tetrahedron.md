# Blind test 1: Tetrahedron covered by cylinders

Run on 2026-12-28. Protocol, findings and limits: [blind tests](../blind-tests.md).

- Statement: A regular tetrahedron can be covered by finitely many triangular cylinders whose bases have a total area below half its smallest shadow.
- Main theorem of the test: `OAI.TriangularCovering.main`
- Steps: 200
- Sheets given: 19
- Answer key taken from: the paper
- French pass, with names: 83 k tokens, 1 min 23 s
- French pass, masked names: 78 k tokens, 1 min 45 s
- English pass, with names: 85 k tokens, 36 s
- English pass, masked names: 78 k tokens, 38 s
- Model: Claude Opus 5.5 for the French pass, Claude Opus 5.6 for the English pass

## Result

`yes`: found. `partly`: found without the detail. `no`: missed.

The points come from the paper. The key of this test was not kept as a file.

| Point of the plan | French, names | French, masked | English, names | English, masked |
|---|---|---|---|---|
| Goal: cover with less than half the smallest shadow | yes | yes | yes | yes |
| Start: two cylinders give exactly half | yes | yes | yes | yes |
| Idea: cut into thin slices and tilt them | yes | yes | yes | yes |
| Cost: widen each slice to leave no gap | yes | yes | yes | yes |
| Three parts: smallest shadow, covering, area | yes | yes | yes | yes |
| Why no gap is left | no | no | yes | yes |

## What the agents found, French pass

- Two cylinders give exactly half. Cut the lower and the upper half into thin slices, and tilt each slice a little.
- The tilt saves an area of order ε². Each slice must then be a little higher to leave no gap. The balance is −13/6000 · ε².
- Both agents checked this balance with their own computation.

## What they missed, French pass

- Why no point escapes. The agents name the step, `selected_cuts`, and not its argument: the paper supposes that a point escapes both families.

## English pass

- Same steps, same questions, same points. Sheets, questions and answers in English.
- Both English agents find why no gap is left, which both French agents missed: they redo the second-order computation. The masked agent calls it a check, not a proof.
- The model changed too: the gain cannot be put down to the language.
- Both English agents recognised the problem, from Bang. Neither knew this result.

## Reliability

- No sheet states the start with two cylinders. Both agents deduced it.
- Neither agent recognised the result. Both knew this kind of problem.
- Small proof: 19 sheets are 10 % of the steps.
- The agents were told to open one file and nothing else. The list of the files they opened was checked after the test.
- One AI wrote the key and marked the answers. No mathematician checked the marks.

## Steps given

<details>
<summary>19 sheets</summary>

- `main`
- `normalized_counterexample`
- `main_asymptotic`
- `projection_minimum`
- `finiteFamily_covers`
- `finiteFamily_expansion`
- `shadowArea_formula`
- `shadowArea_abs_sum`
- `shadowArea_positive_sum`
- `shadow_measure`
- `finite_coordinate_cover_ceil`
- `uniform_scalar_sum`
- `finite_coordinate_cover`
- `projection_triangle_measure`
- `perpendicular_triangle_measure`
- `subspace_triangle_measure`
- `volume_triangle_basis`
- `coefficientSum_error`
- `selected_cuts`

</details>

## Answers of the agents

- Original texts, not translated: the French pass answered in French. Local file paths shortened, headings resized.
- The answers may hold errors. They are kept as they are.

<details>
<summary>English, with names</summary>

**1. What is established**

*Everyday language.* Cover a regular tetrahedron with infinitely long triangular beams and add up the areas of their cross-sections. One might expect the total never to fall below half the tetrahedron's smallest shadow. The proof shows it can, very slightly, using very many beams.

*Precisely.* K = {(x, y, √2·t) : 0≤t≤1, |x|≤1−t, |y|≤t}.
- The minimum orthogonal-projection area of K is A_min = √2.
- For all small ε > 0, 2⌈2/ε²⌉ triangular cylinders cover K, with total base area /√2 = 1/2 − (13/6000)ε² + O(ε⁴), strictly below A_min/2.
- Some finite cover also has Σ area(baseᵢ)/shadow(K, axisᵢ) < 1/2.

This **refutes** a lower bound of 1/2, in both absolute and normalised form. The sheets say "counterexample" but never state the conjecture.

**2. Central idea**

At ε = 0, two cylinders suffice. One runs along x and covers t≤1/2; the other runs along y and covers t≥1/2. Each has base area √2/4, so the total is exactly half the minimum shadow.

Cut each triangular base into thin sectors from its apex, with slopes q in [−1,1]. Tilt each sector's axis separately, by order ε:
- lower axes ∝ (1, εα, √2εβ)
- upper axes ∝ (−εα, 1, √2εβ)
- α≈(1+q²)/4, β≈q/2

Tilting foreshortens the triangles, a gain of order ε². Coverage then requires raising the cutoff from 1/2 to 1/2 + ε²(η + d(q)), with d(q) = q²(1+q²)/16 and η = 1/1000. The gain wins:

∫₋₁¹ [η + d − (α²+2β²)/8] dq = 1/500 − 1/240 = −13/6000.

**3. Plan**

- **A. Minimum shadow.** A triangle-area formula (planar, then in a subspace, then projected via the cross product) gives the shadow as the sum over front-facing faces. This becomes half the sum of |⟨normal, u⟩|, then max(√2|u₀|,|u₂|) + max(√2|u₁|,|u₂|). Its minimum √2 is attained along x.
- **B. Coverage.** Sliding a point along a tilted axis turns membership into planar conditions: lie in a sector and below its cutoff. `angular_sector` apparently finds a sector in each family; `selected_cuts` shows at least one of the two cutoffs holds. `finiteFamily_covers` transfers this to actual cylinders.
- **C. Cost.** The total becomes Σ(b−a)·cutoff²/√(1+ε²(α²+2β²)). Expansion in ε plus a Riemann-sum estimate gives the −13/6000 coefficient, with error ≤14ε⁴.
- **D. Assembly.** B + C give the asymptotic statement, and A turns it into "< A_min/2". Every shadow is at least √2, so relative cost ≤ total area/√2, which gives the normalised version.

**4. Type of proof**

Explicit, perturbative construction with quantitative error bounds. The minimum is a direct computation. The cutoff alternative is probably proved by contradiction. I see no essential induction.

**5. Read or deduced**

*Read directly:* all statements, definitions, constants, cylinder counts, dependencies, and ε ≤ 1/2000 in the key lemmas.

*Deduced and checked by hand:*
- K is regular, with edge 2.
- The ε = 0 picture, and the integral above.
- Why d has that form. If both cutoffs failed, r+s would exceed 1+ε²(2η+d(p)+d(q)). To second order, the identity for r+s allows only 1+ε²(p²+q²+2p²q²)/16, and 2p²q² ≤ p⁴+q⁴ forbids this. First-order terms cancel.
- α−qβ = (1−q²)/4 vanishes at q=±1, which plausibly keeps the outer sectors from leaving gaps.

*Inferred from names or links only:* the contents of `angular_sector`, `radial_exclusion`, `mesh_term_remainder`, `relativeCost_le_totalArea`, `finiteFamily_strict` and `finiteFamily_ratio_lt`.

*Not knowable from the sheets:* the actual proofs, how α, β were found, the best possible constant, whether fewer beams suffice, and who posed the problem.

**6. Recognition**

I recognise the setting: Bang's question (1950s) on covering a convex body by cylinders, asking whether total base area is at least half the minimal projection area. From memory, the tetrahedron was the example showing 1/2 would be sharp, and Bezdek and Litvak proved a lower bound of 1/3. I did not know this counterexample. Recognition supplied the historical framing and my confidence in saying "refutes"; the mechanism and plan come from the sheets and my calculations.

</details>

<details>
<summary>English, masked names</summary>

**1. What is established**

*Everyday language.* Drill straight tunnels through a regular tetrahedron until every point of it lies in some tunnel. How small can the total cross-section area be? A natural guess is: never less than half the area of the solid's smallest shadow. The proof shows one can do slightly better.

*Precisely.* K is the tetrahedron with vertices (±1,0,0), (0,±1,√2). It is regular, with edge 2. The main theorem (T70) has three parts:
- The minimum shadow area of K is √2.
- For all small ε > 0, 2⌈2/ε²⌉ cylinders with triangular bases cover K. Their total base area is √2·(1/2 − (13/6000)ε² + O(ε⁴)), strictly below half the minimum shadow.
- Some finite cover has Σ(base area / shadow area of K in that cylinder's direction) < 1/2.

It therefore refutes the lower bound "1/2", in both absolute and relative form.

**2. Central idea**

Start from a cover with exactly half. Cut K at mid-height. Cover the lower half by a cylinder along x and the upper half by one along y. Each has base area √2/4.

Then perturb:
- Split each triangular base into thin sectors fanning from the midpoint of an edge of K, with slopes q from −1 to 1.
- Tilt each sector's axis by order ε, depending on q: (1, ε(1+q²)/4, √2·ε·q/2) in the first family, and a rotated analogue in the second.
- Extend each sector's height from 1/2 to 1/2 + ε²(1/1000 + q²(1+q²)/16), to close the gaps.

Tilting shrinks the areas at order ε²; extending enlarges them at order ε². The shrinkage wins: −1/240 + 1/500 = −13/6000.

**3. Plan**

- **Areas.** The area of a projected triangle is |⟨u, (b−a)×(c−a)⟩|/2 (T139 → T117 → T83 → T98).
- **Shadows.** Summing the faces oriented towards u gives the shadow area (T113 → T111 → T108). T109 gives the closed form max(√2|u₀|,|u₂|) + max(√2|u₁|,|u₂|). T96 deduces the minimum √2.
- **Covering.** T107 is the key inequality. If a point lies in the angular sector of one cylinder from each family, at least one of its two radial heights is within the allowed limit. T55 and T56 find the sectors, and T50 concludes that K is covered.
- **Cost.** T27 estimates the second-order sum. T129 controls the full sum, with error 14ε⁴. T51 transfers this to actual areas.
- **Assembly.** T50 + T51 + the minimum shadow give the absolute result (T71). T50, an area bound and probably "every shadow is at least √2" give the relative one (T82). T70 combines them.

**4. Type of proof**

An explicit construction of a counterexample family by second-order perturbation, with quantitative estimates and Riemann sums. No induction or global contradiction is visible. T107 may be proved by local contradiction, but this is not shown.

**5. Read, deduced, unknown**

*Read directly:* the statements, constants, cylinder definitions, formulas and links.

*Deduced by me:*
- The regularity of K, the half-and-half starting cover, and the geometric interpretation.
- The coefficient −13/6000, which I recomputed by hand from the integral.
- Why T107 works. Near r = s = 1/2, first-order terms cancel. The second-order term is (p²+q²+2p²q²)/16, bounded by the two extensions because 2p²q² ≤ p⁴+q⁴. The 1/1000 presumably absorbs the errors. This is a heuristic check, not a proof.

*Not known from the sheets:*
- The proofs themselves, and the content of steps without sheets (T52, T53, T103, T110, T141, T142…). Their roles are inferred from links.
- The best possible constant. No lower bound for covers is given, and nothing is said about other bodies.
- The origin of the problem, which is never named.

**6. Recognition**

I recognise the question: Bang's problem (1950s) on covering a convex body by cylinders, asking whether total base area can fall below half the minimum projection. From memory, Bezdek and Litvak studied the relative version and proved a lower bound of 1/3 in dimension 3. I do not recall this particular counterexample.

This helped me name the "1/2" threshold and say "refutes"; the sheets state only the inequalities. The construction and plan come from the sheets and my calculations.

</details>

<details>
<summary>Names behind the codes of the English answer</summary>

| Code | Name |
|---|---|
| T27 | `coefficientSum_error` |
| T50 | `finiteFamily_covers` |
| T51 | `finiteFamily_expansion` |
| T52 | `finiteFamily_ratio_lt` |
| T53 | `finiteFamily_strict` |
| T55 | `finite_coordinate_cover` |
| T56 | `finite_coordinate_cover_ceil` |
| T70 | `main` |
| T71 | `main_asymptotic` |
| T82 | `normalized_counterexample` |
| T83 | `perpendicular_triangle_measure` |
| T96 | `projection_minimum` |
| T98 | `projection_triangle_measure` |
| T103 | `relativeCost_le_totalArea` |
| T107 | `selected_cuts` |
| T108 | `shadowArea_abs_sum` |
| T109 | `shadowArea_formula` |
| T110 | `shadowArea_ge_H` |
| T111 | `shadowArea_positive_sum` |
| T113 | `shadow_measure` |
| T117 | `subspace_triangle_measure` |
| T129 | `uniform_scalar_sum` |
| T139 | `volume_triangle_basis` |
| T141 | `xAxis_shadow` |
| T142 | `xAxis_unit` |

</details>

<details>
<summary>French, with names</summary>

J'ai lu les 19 fiches en entier, et je n'ai ouvert aucun autre fichier. J'ai fait quelques calculs à la main. Repères : [L] = lu dans les fiches, [D] = déduit par moi.

**1. Ce que la preuve établit**
En langage courant : on peut recouvrir un tétraèdre par des « tubes » infinis à section triangulaire dont les sections cumulent moins de la moitié de la plus petite ombre du tétraèdre.

Précisément :
- K a pour sommets (±1,0,0) et (0,±1,√2) [L]. C'est un tétraèdre régulier d'arête 2 [D, calcul].
- Sa plus petite ombre (projection orthogonale) vaut √2 : `A_min = H` [L]. Elle s'obtient en projetant le long d'une arête (axe x) [D, via `xAxis_shadow`].
- Une ombre se calcule par la formule max(√2|u₀|,|u₂|) + max(√2|u₁|,|u₂|) [L].
- Pour chaque ε petit, 2n tubes (n = ⌈2/ε²⌉) recouvrent K. Leur aire totale vaut √2·(1/2 − 13/6000·ε²) + O(ε⁴), donc moins que A_min/2 [L].
- Coût relatif (chaque section divisée par l'ombre de K dans la direction de son tube) : il passe strictement sous 1/2 [L].

Le nom `NormalizedCounterexample` indique une réfutation [L]. La conjecture visée n'est pas nommée. Point important [D] : deux tubes suffisent déjà pour atteindre exactement 1/2. On coupe K à mi-hauteur. On projette la moitié basse le long de x et la moitié haute le long de y. Chaque ombre est un triangle d'aire √2/4. Le seuil « ≥ 1 » tomberait donc trivialement. La difficulté réelle est de passer strictement sous 1/2. J'en déduis que la conjecture réfutée porte sur une borne inférieure de 1/2, mais c'est une hypothèse de ma part.

**2. Idée centrale** [D, appuyée sur les définitions]
Partir de la coupe à mi-hauteur et la perturber au second ordre.
- La moitié basse est découpée en n fines tranches en éventail, autour du milieu de l'arête du bas : des secteurs de pente q = y/t ∈ [a,b].
- Chaque tranche est projetée selon un axe légèrement incliné, (1, εα, √2εβ), avec α ≈ (1+q²)/4 et β ≈ q/2. Même principe en haut avec l'axe (−εα, 1, √2εβ).
- L'inclinaison réduit l'aire projetée d'environ ε²·speedSq/8.
- En contrepartie, il faut remonter la hauteur de coupe de ε²(η + d(q)) pour garder le recouvrement.
- Bilan : ∫₋₁¹ areaDensity = 0,002 + 1/15 − 17/240 = −13/6000. J'ai vérifié ce calcul à la main, il est cohérent avec `coefficientSum_error`.

**3. Plan**
- **Ombres** [L] : aire d'un triangle projeté via le produit vectoriel, chaîne `volume_triangle_basis` → `projection_triangle_measure`. Ombre de K = somme sur les faces visibles (`shadow_measure`), puis formule close. Le minimum √2 en découle (`projection_minimum`).
- **Recouvrement** [L] : tout point de K tombe dans le secteur d'un pas du maillage (`angular_sector`). `selected_cuts` montre que l'une des deux coordonnées de coupe, basse ou haute, reste sous le seuil. On en tire `finiteFamily_covers`.
- **Aire** [L] : la somme des aires est une somme de Riemann. `uniform_scalar_sum` et `coefficientSum_error` donnent le développement à 14ε⁴ près (`finiteFamily_expansion`).
- **Assemblage** :
  - ombre minimale + développement ⟹ aire < A_min/2 [L, via `finiteFamily_strict`] ;
  - coût relatif ≤ aire totale/√2, car chaque ombre vaut au moins √2 [D, nom de `relativeCost_le_totalArea`] ;
  - donc coût relatif < 1/2.

**4. Type de preuve**
Construction explicite d'un contre-exemple, avec estimations quantitatives (développement asymptotique, contrôle d'erreur). Pas d'absurde visible. Le minimum se prouve par une borne inférieure et un témoin qui l'atteint [D].

**5. Ce que les fiches ne disent pas**
- L'énoncé de la conjecture et sa source.
- Les démonstrations de `angular_sector`, `radial_exclusion`, `shadowArea_ge_H` et `relativeCost_le_totalArea`.
- La valeur de ε retenue. Le coût relatif obtenu est sans doute à peine sous 1/2 (gain ≈ 2·10⁻³·ε², avec ε ≤ 1/2000).
- Lire « tétraèdre régulier », « coupe à mi-hauteur » et « éventail » est mon interprétation géométrique. Les définitions la soutiennent fortement.

**6. Reconnaissance**
Le cadre m'est connu : la famille du problème des planches de Tarski et Bang, et leurs variantes « recouvrement par cylindres » (Bezdek). Je ne reconnais pas ce résultat précis, ni le préfixe `OAI` comme une référence que je saurais situer. Cela m'a poussé à chercher pourquoi le seuil est 1/2 plutôt que 1, d'où le calcul de la construction triviale à deux tubes. Tout le reste vient des fiches et de mes calculs.

</details>

<details>
<summary>French, masked names</summary>

##### 1. Ce que la preuve établit

**En langage courant.** On prend un tétraèdre régulier. On le recouvre avec des « tubes » : des prismes infinis à base triangulaire. Pour chaque tube, on divise l'aire de sa section par l'aire de l'ombre du tétraèdre dans la direction du tube. La somme de ces rapports peut être rendue strictement inférieure à 1/2.

**Précisément.**
- K est l'enveloppe convexe des points (±1,0,0) et (0,±1,√2). J'ai vérifié par calcul que les six arêtes mesurent 2 : c'est un tétraèdre régulier.
- D44 u est l'aire de l'ombre de K sur le plan orthogonal à u.
- T70 démontre trois choses :
  - `D1 = √2` : la plus petite ombre vaut √2.
  - `D4` : pour tout ε petit, il existe 2·⌈2/ε²⌉ prismes qui recouvrent K. La somme de leurs sections vaut √2·(1/2 − 13/6000·ε²), à une erreur près d'au plus Cε⁴, donc moins de D1/2.
  - `D5` : il existe un recouvrement fini avec Σ section/ombre < 1/2.

**Réfute ou confirme ?** La preuve exhibe un contre-exemple : elle réfute donc une borne inférieure de 1/2 pour cette somme. Les fiches ne nomment aucune conjecture (déduit).

##### 2. Idée centrale

- Deux prismes suffisent pour atteindre exactement 1/2. L'un suit l'axe x et couvre la moitié basse (t ≤ 1/2), l'autre suit l'axe y et couvre la moitié haute. Chaque rapport vaut 1/4 (mon calcul).
- La preuve découpe chaque moitié en N tranches en éventail, de pente [a,b] avec un pas d'au plus ε² :
  - famille 1 : sommet à l'origine (D33, D35) ;
  - famille 2 : sommet en (0,0,√2) (D53, D55).
- Chaque prisme est légèrement incliné : direction (1, εA, √2εB), avec A = (1+ab)/4 et B = (a+b)/4.
- L'inclinaison réduit l'aire projetée d'un facteur 1/√(1+ε²D45).
- En contrepartie, il faut monter la hauteur couverte jusqu'à T = 1/2 + ε²(η + d).
- Le bilan net est la somme D22, qui tend vers ∫(D25 − D45/8) = −13/6000. J'ai vérifié numériquement cette intégrale : −0,0021667. On gagne donc de l'ordre de ε² sous 1/2.

##### 3. Plan

1. **Ombres (T96 ← T109 ← T108 ← T111 ← T113).**
   - L'ombre vaut la demi-somme des |⟨nᵢ,u⟩|, où les nᵢ (D28) sont les normales des faces, de norme √3.
   - Forme fermée : max(√2|u₀|,|u₂|) + max(√2|u₁|,|u₂|).
   - Le minimum √2 est atteint dans la direction d'une arête.
2. **Aires de triangles (T98, T83, T117, T139).** Aire d'un triangle projeté = |⟨u, produit vectoriel⟩|/2. C'est la partie technique côté Lean (mesure de Hausdorff, sous-espaces de dimension 2).
3. **Recouvrement (T50 ← T56 ← T55 ← T107).**
   - Tout point de K tombe dans une tranche de l'une des deux familles (D3 ou D17).
   - T107 est le lemme clé : pour un point, l'une des deux hauteurs r ou s reste sous T.
4. **Calcul de la somme (T51 ← T129 ← T27).** La somme de Riemann D22 approche −13/6000, avec une erreur d'au plus 4·(2/N).
5. **Assemblage.**
   - T71 obtient D4 à partir de T50, T51 et T53. T53 utilise T96 pour comparer à D1/2.
   - T82 obtient D5 : chaque ombre vaut au moins √2, donc Σ section/ombre ≤ D49/√2 < 1/2. Cette étape passe probablement par T52, sans fiche.

##### 4. Type de preuve

C'est une construction explicite (contre-exemple), avec :
- une analyse asymptotique (développement en ε², erreur en ε⁴) ;
- une minimisation exacte de l'ombre.

Les grandes étapes ne procèdent ni par l'absurde ni par récurrence.

##### 5. Lu dans les fiches ou déduit

- **Lu :**
  - les énoncés et les définitions ;
  - les constantes : η = 1/1000, C = 14, ε ≤ η/2 ;
  - la formule de l'ombre et le graphe des dépendances.
- **Déduit par moi :**
  - K est un tétraèdre régulier ;
  - le recouvrement naïf à 1/2 ;
  - l'interprétation « inclinaison contre hauteur » ;
  - le rôle de T52 et T53 ;
  - la valeur de l'intégrale.
- **Inconnu :**
  - les démonstrations elles-mêmes ;
  - le contenu de T52, T53, T103, T110, T141 et T142 ;
  - le nom et l'auteur de la conjecture visée ;
  - la façon dont la construction a été trouvée.

##### 6. Reconnaissance

Je n'ai pas reconnu de résultat précis. Le cadre ressemble à un analogue du problème des planches de Bang (Bang's plank problem), avec des cylindres à la place des planches. Je soupçonne une conjecture du type « somme ≥ 1/2 » sur ces recouvrements, mais je n'en suis pas sûr. Je n'ai rien pris dans ma mémoire pour le plan : je l'ai reconstruit à partir des fiches et de calculs. Ce soupçon a seulement guidé la formulation « réfute une borne 1/2 », que je présente comme une déduction.

</details>

<details>
<summary>Names behind the codes of the French answer</summary>

| Code | Name |
|---|---|
| D1 | `A_min` |
| D3 | `LowerHit` |
| D4 | `MainAsymptotic` |
| D5 | `NormalizedCounterexample` |
| D17 | `UpperHit` |
| D22 | `coefficientSum` |
| D25 | `cutoffCoeff` |
| D28 | `faceNormal` |
| D33 | `lowerCylinder` |
| D35 | `lowerVertices` |
| D44 | `shadowArea` |
| D45 | `speedSq` |
| D49 | `totalArea` |
| D53 | `upperCylinder` |
| D55 | `upperVertices` |
| T27 | `coefficientSum_error` |
| T50 | `finiteFamily_covers` |
| T51 | `finiteFamily_expansion` |
| T52 | `finiteFamily_ratio_lt` |
| T53 | `finiteFamily_strict` |
| T55 | `finite_coordinate_cover` |
| T56 | `finite_coordinate_cover_ceil` |
| T70 | `main` |
| T71 | `main_asymptotic` |
| T82 | `normalized_counterexample` |
| T83 | `perpendicular_triangle_measure` |
| T96 | `projection_minimum` |
| T98 | `projection_triangle_measure` |
| T103 | `relativeCost_le_totalArea` |
| T107 | `selected_cuts` |
| T108 | `shadowArea_abs_sum` |
| T109 | `shadowArea_formula` |
| T110 | `shadowArea_ge_H` |
| T111 | `shadowArea_positive_sum` |
| T113 | `shadow_measure` |
| T117 | `subspace_triangle_measure` |
| T129 | `uniform_scalar_sum` |
| T139 | `volume_triangle_basis` |
| T141 | `xAxis_shadow` |
| T142 | `xAxis_unit` |

</details>
