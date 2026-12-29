# `Layout` and `Price`: the grid and the measure

- Proof: the abc conjecture, OpenAI. Sample `abc`.
- Both objects come from OpenAI: they are in its Lean code, and in its paper [Arithmetic tensor geometry](https://github.com/openai/math/blob/main/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf) under other names.
- This sheet discovers nothing. It was written from the Lean code and its comments alone, then compared with the paper: see [With the paper](#with-the-paper).
- Search the names in `code` in the viewer, with Ctrl+F.
- The menu is an image chosen for this sheet. It is not in the proof.
- How to make such a sheet: [Object sheets](README.md).

In one sentence: `Layout` says how a thing is cut into places, `Price` measures what a table of numbers laid on this cutting costs, and the distance between the places counts.

## 1. `Layout`, the grid

### What it is

A restaurant menu: starter, main course, dessert.

| In the proof | In the image |
|---|---|
| a place | starter, main course or dessert |
| a case | a full menu |
| a table | one number for each menu |

### Its rules

1. At each place, "to have the same choice" behaves like an equality: `equivalence`.
2. Two menus with the same choice at every place are the same menu: `separate`.
3. Menus can be mixed: the starter of one, the main course of another, and the result is still a menu: `glue`.

The definition takes 5 lines. It rests on no other step of the proof.

### The vocabulary

| Name | In plain words |
|---|---|
| `Layout.atom` | everything is at a single place |
| `Layout.prod`, `Layout.pi`, `Layout.pow` | lay two grids together, several, or n times the same |
| `Layout.map` | rename, move or merge places |
| `Layout.comap` | rename the menus |
| `Layout.supp` | the places where there is a real choice |
| `Layout.Leg` | the list of choices of a place |
| `Layout.wire` | the grid of a wire: two places with the same list of choices. The table `wire` laid on it ties them: 1 when the two choices are equal, 0 otherwise |
| `Layout.At` | depends on one place only |
| `Layout.Local` | a transformation where each place works alone |
| `Layout.Pure` | a table that is a simple product: one factor per place |
| `Layout.Res` | make a table from another one, each place working alone |
| `Layout.IRes` | the same, with coefficients taken in a chosen set of numbers |

### What is obvious

Most of these are true by unfolding the definitions. The others are short checks. A few rest on points 6 and 8 below.

- **Same choice at a place.** A menu agrees with itself, in both directions, and from one to the next: `refl`, `symm`, `trans`. Two grids with the same comparisons are the same grid: `ext`.
- **Read a built grid.** The comparisons of a built grid are read on its pieces: `rel_atom`, `rel_prod`, `rel_pi`, `rel_comap`, `rel_map`. Outside the useful places, all menus agree: `rel_of_notMem`.
- **Useful places.** Those of an assembly come from the pieces: `supp_atom`, `supp_prod`, `supp_pi`, `supp_pow`, `supp_comap`, `supp_map`.
- **Move the places.** Moving nothing changes nothing: `map_id`. Two moves in a row are replaced by a single one that does both: `map_comp`. To move an assembly is to move each piece: `map_atom`, `map_prod`, `map_pi`, `map_comap`. Only the path of the useful places counts: `map_congr`. Gathering all places in one gives the grid with a single place: `map_const`.
- **Transformations place by place.** Do nothing, replace everything by a fixed menu, or keep a piece: `local_id`, `local_const`, `local_fst`, `local_snd`, `local_eval`, `local_comap`. They can be chained, laid side by side, and they follow a move: `Local.comp`, `Local.prod`, `local_pi`, `Local.map`.
- **Depend on a single place.** This survives the same operations: `local_atom_iff`, `at_atom`, `At.local_atom`, `At.pull`, `At.then_apply`, `At.map`.
- **Choices of a place.** Read the choice of a menu, find a menu with this choice: `coord_eq_iff`, `coord_surjective`, `at_coord`, `coord_out`, `instNonemptyLeg`, `local_legEquiv`.
- **Simple products.** A fixed number is one, and so is a table that depends on one place only: `pure_const`, `At.pure`, `Pure.congr`. To multiply, assemble, move or transform place by place keeps a simple product: `Pure.mul`, `pure_prod`, `Pure.pull`, `Pure.tmul`, `pure_tpi`, `Pure.map`. So does applying to the numbers an operation that respects multiplication: `Pure.hom`.
- **Direct makings.** Simple cases of the toolbox of point 8, rewritings, or a use of point 6 (`IRes.pull`): `res_iff`, `res_kernel`, `res_pull_mul`, `res_pull`, `res_refl`, `res_contract`, `res_mul`, `Res.map`, `Res.hom`, `ires_iff`.
- **No cost.** A simple product costs nothing, each place makes it alone: `Pure.supply`, `Pure.tp`, `At.tp`.

### What is less obvious

1. **A menu is exactly one choice per place**: `legEquiv`.
   - As soon as one menu exists, to give a menu is to give a choice at each place, with no constraint between them.
   - This is the meaning of the definition. Rule 2 says "no two menus for the same choices". Rule 3 says "all mixes exist".
2. **A place can be set apart**: `exists_split`.
   - With finitely many menus, and at least one, pick any place and cut the grid in two: this place on one side, the rest on the other.
3. **Few menus, few useful places**: `injOn_rel`, `finite_supp`.
   - With finitely many menus, the number of useful places is finite, even when the grid has infinitely many places.
   - Reason: by mixing, two different useful places can always be told apart.
4. **To lose nothing overall is to lose nothing anywhere**: `Local.rel_iff`, `Local.symm`, `local_equiv_iff`.
   - When a transformation place by place never confuses two menus, it never confuses two choices at a place.
   - Consequence: when it can be undone, it can be undone place by place.
5. **A simple product needs the useful places only**: `Pure.factor`, `Pure.factor_nonempty`, `Pure.factor_all`.
6. **"Is it the same menu?" is checked place by place**: `pure_eq`.
   - The table worth 1 when they are equal and 0 otherwise is a simple product.
7. **Adding up over a part of the menu leaves a simple product**: `sum_factor`, `Pure.contract`.
   - To add up, over all the menus, a product with one factor per place is to add up place by place, then multiply.
   - It is (a + b) × (c + d) = ac + ad + bc + bd, on a large scale.
   - Beware: the sum of two different simple products is not always a simple product.
8. **The toolbox**: `res_pull_contract`.
   - Rename place by place, multiply by a simple product, add up over a part: the whole is still an allowed making.
9. **Makings can be chained and done in parallel**: `Res.trans`, `Res.tmul`, `res_tpi`, `Res.tpow`.
10. **The shared instruction**: `res_sum_shared`, `IRes.sum_shared`, `sum_shared_mul`.
    - Each of the tables U₁, U₂, …, Uₙ can be made from the same table T.
    - To make their **sum**, add a shared instruction: the same number, readable at the useful places, that says which one to make.
    - This is the longest result on `Layout` alone: 43 lines.
    - It announces the price: to share information between distant places is what costs.

## 2. `Price`, the measure

### What it is

A price for each table laid on a grid. The places are **points of a plane**. The more information distant points must share, the higher the price.

The proof holds several versions of the price. This sheet describes the one used at the end: `ColdPrice`, built on `Price` and `FlexPrice`.

### Its rules

| Rule | In plain words | Name |
|---|---|---|
| Zero | only the table full of zeros has no price ("minus infinity") | `val_eq_bot` |
| Side by side | two tables laid together cost the sum of both | `val_tmul` |
| Work on the spot | a making place by place never raises the price, when its coefficients are not too large | `mono_kernel` |
| Multiply | multiplying by a number adds to the price the logarithm of the size of this number | `val_smul` |
| Add | for pieces that every useful place can tell apart, the price of the sum is computed exactly: the price of the most expensive one, plus a supplement. It depends on the extent of the places, on the number of pieces and on their prices | `direct` |
| Extent | a single point: 0. Two points: their distance. Three points: half the way around the triangle | `width_singleton`, `width_pair`, `width_triangle` |
| Zoom | a plane twice as large gives a price twice as large | `hom` |

- In `ColdPrice`, the size of the numbers is ignored: multiplying the whole table by a non-zero number does not change the price.
- The values count all the same: two tables without any zero can have different prices.
- One more technical condition, on the way to measure the size of numbers: `ultra`.

### What follows quickly

- A table that is not zero has a price of at least 0 in `ColdPrice`: `entry_le_val`.
- A simple product that is not zero costs 0 there: `val_pure`.
- The same table n times costs n times the price: `val_tpow`.
- Renaming the menus does not change the price: `val_equiv`, `val_comap`.
- The sum of n tables costs at most the price of the most expensive one, plus the extent × log(n): `val_sum_le`.
- **The price of a wire is its length × log(number of choices)**: `val_wire`. The sentence to remember: the distance makes the price.
- One piece of information shared between several points costs their extent × log(number of choices): `val_shared`.

### What is less obvious

1. **Moving a place changes the price little**: `move_one`, `move`.
   - The difference is at most the distance covered × log(number of choices of this place).
2. **No surprise halfway**: `real_between`, `convexOn_real`.
   - When all the places slide in a straight line, the price on the way never exceeds the weighted mean of the prices at both ends.
   - Consequence: sliding the whole plane at once changes nothing, `translation`.
3. **Two wires that cross cannot be simplified**: `noCrossing`.
   - A crossing cannot be replaced by a sum of few terms without a crossing, as precisely as one wants, when no place may carry more than a single wire.
   - Without this limit, going around would be enough.
   - It is an impossibility, and a very large block: 3,473 steps serve nothing else.
4. **Such a price exists, with two more properties**: `exists_price`.
   - The rules above are a wish list. Nothing says in advance that an object obeys them all.
   - The same price must also withstand the tables that are "almost cheap" (`Menu`) and be tied to the prime numbers (`ProductFormulaAt`, point 5).
   - Chain: `noCrossing`, then `heightObstruction`, then `exists_of_heightObstruction`, then `exists_price`.
   - 6,769 steps serve nothing else, point 5 included: 69 % of the proof.
5. **The price sees the prime numbers**: `archOnly_height`, `thermalize`.
   - Take a table of whole numbers that is not zero, and a finite list of prime numbers.
   - There is then another price for each of these primes, which takes into account the divisibility by this prime. These prices can change with the table.
   - An inequality ties the first price, these new prices and the ordinary size of the numbers of the table. It is the bridge between the geometry of the plane and arithmetic.
   - In the proof, "prime number" and "whole number" have a wider meaning, the one of number fields.

### What it serves

1. The price gives two properties, gathered in `Cost.prices`.
2. With them, and with other computations, `Cost.no_transport` shows that a certain object cannot have three qualities at once.
3. `finite_obstruction` deduces that a certain construction is impossible.
4. Too many exceptional triples would allow this construction: `Rational.reduction`. So there are finitely many of them, and this is what `abc` says.

## 3. How many theorems?

Stored under the name `Layout`: 93.

| Kind | Number |
|---|---|
| the three rules of the definition | 3 |
| obvious | 70 |
| less obvious | 20, in 9 ideas |

- The definition `legEquiv` carries the tenth idea, the first of the list.
- Half of these 93 theorems take 3 lines or less.
- This sheet names them all.
- Three already speak of price: `Pure.supply`, `Pure.tp`, `At.tp`.
- The Lean files hold a few more, which abc does not use.

Whose statement names `Layout`: 579.

- 89 of the 93 above. The 4 others do not name `Layout` in their statement.
- 490 others, where `Layout` is the setting and the subject is something else:

| Subject, from the folder of the file | Number |
|---|---|
| build and handle the prices | 208 |
| steps towards the existence of the price (`Score`, `Robust`, `Tropical`, `TensorHeight`) | 177 |
| geometry of the points and wires (`Flat`, `WireGeometry`) | 54 |
| final use in abc (`ABC.Cost`) | 49 |
| other | 2 |

Whose statement names the price described here: 179.

- Half take 7 lines or less. A single one exceeds 50 lines.
- This sheet names only a part of them.

## With the paper

Order of the work:

1. Observe: pick `Layout` in the atlas, read its rules and its theorems. The paper was not opened.
2. Write the sheet, then a longer one with the formulas, in French, not published here.
3. Check: compare the longer one with [the paper](https://github.com/openai/math/blob/main/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf) of 11 December 2026, part by part.

| In the code | In the paper | Match |
|---|---|---|
| `Layout` | "format" of a "placed tensor" | the placement without the entries, more abstract in the code |
| `Price` | "tensor functional" | same rules, more general in the code |

Found from the code, and present in the paper:

- the rules of the price, the cost of a wire and of a label, up to the choice of the logarithm;
- the formula of the width;
- the end of the argument for the existence of the price: compress twice, then reach a contradiction.

Missed, and explained by the paper:

- why the existence is hard: the rule of sums, not the cost of the wires;
- one of the prices, the "cold" one, gives a notion already known: a spectral point of Strassen;
- there are two families of prices, exact and modular.

Different: the paper and the code do not prove the existence by the same route. The sheet follows the code.

- The comparison was made by AI agents, then checked by others. No specialist has reviewed it.
- The appendices of the paper were only skimmed.

## Reliability

- The rules, the names and the numbers come from the sample `abc`.
- The plain words are a reading of the statements by Claude, an AI. No specialist has reviewed them.
- "Obvious" is a judgement, not a measure.
- Two other AI agents compared the French original with the Lean code. Their 16 remarks are corrected.
- The long proofs were not followed line by line.
