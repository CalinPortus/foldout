# Reading a proof from its map

Observations made on 2026-12-29:

- main objects, on two proofs of [`openai/math`](https://github.com/openai/math): Beal and extended Riemann;
- shape of the whole, on [resolution of singularities](#the-shape-drawers-or-workbench): characteristic zero, then [positive characteristic](#a-third-shape-the-chest-of-drawers).

## Short answer

- A reader who does not read Lean picked out the main objects of the Beal proof by eye, on the map of the graph.
- The count of the links agrees in part: four of the six objects picked out in Beal are among the seven structures that serve the most steps.
- These six objects and what rests on them make 43 % of the steps. With the whole proof that the price exists: 63 %.
- The papers define most of these objects, often under another name.
- The map also showed two parts that the papers read here do not describe.
- Proofs can have different shapes, and the shape shows on the map before any reading.

## What was done

1. Open the proof and press **Unfold all**.
2. Look at the map: its shape, its large marks, its clusters.
3. Select a step: its cluster stands out, the rest turns pale.
4. Read the sheet of the step.
5. Afterwards: count the links in the database, then search the papers.

Steps 1 to 4 were done by the reader. Step 5 was done by an AI agent, Claude Opus 5.6.

![The map of the Beal proof, with the cluster of Cone.Env](../images/map-beal.png)

## Beal

19,805 steps. *Rest on it*: steps that use the object, directly or not. The shares overlap.

| Object | What it is | Rest on it | Share |
|---|---|---|---|
| `Tensor.Layout` | one equivalence relation for each site: "the same, seen from here" | 6,134 | 31 % |
| `Cone.Sector` | a closed interval of slopes | 4,554 | 23 % |
| `Price` | a measure of a table placed on sites | 4,320 | 22 % |
| `Cone.Env` | variables, each one with its sector | 3,939 | 20 % |
| `Tensor.Diagonal.Scale` | the sizes on which all the budgets depend | 1,089 | 6 % |
| `ScaledModel` | a family of zooms, with the limit of the product scale × zoom | 999 | 5 % |

- All that rests on `Cone.Env` rests on `Cone.Sector`.
- All that rests on `ScaledModel` rests on `Tensor.Layout`.
- `Tensor.Diagonal.Scale` serves `noCrossing` only: 1,081 of its 1,089 steps are `noCrossing` or serve it, the 8 others rest on `noCrossing`.
- It is small by this count, and so is `ScaledModel`: about 40 structures serve more steps.
- These objects and the steps that rest on them: 43 % of the proof.
- With all the steps that prove that the price exists: 63 %.
- Set apart by the reader: `Beal.Mordell` (1,224 steps) and `Beal.Klein` (979 steps), counted by name.

## Extended Riemann

16,465 steps.

| Object | What it is | Rest on it | Share |
|---|---|---|---|
| `Tensor.Plane` | the ordinary plane: it holds the sites, and the momenta too | 4,379 | 27 % |
| `Tensor.Layout` | as above | 3,394 | 21 % |
| `View` | a family of equivalence relations: without two of the rules of `Layout`, but with finitely many active sites | 1,882 | 11 % |
| `PL` | functions made of flat pieces, on the plane of momenta | 1,638 | 10 % |

- The reader picked out `Tensor.Plane` and `PL`. The count then brought out `View`, and `Pair`: a site with a number, 2,100 steps.
- `PL` does not serve the proof that the price exists.

## In the papers

| Object | In the paper | Match |
|---|---|---|
| `Cone.Sector` | "sector": a closed arc, which "corresponds to a closed interval of slopes" | same notion |
| `Price` | "tensor functional" | same rules, more general in the code: any sites, any width |
| `Tensor.Layout` | "format" of a "placed tensor": the points and the sizes of its indices | the placement without the entries, more abstract in the code |
| `Cone.Env` | "context": finitely many variables with their sectors, and a tensor | the variables only |
| `ScaledModel` | "rescaled limit system" | same construction, with a more general index in the code |
| `PL` | "piecewise linear (PL) function" | same notion |
| `Tensor.Diagonal.Scale` | not searched | |
| `Beal.Mordell`, `Beal.Klein` | not found. One paper only cites the Mordell–Weil theorem | |

- The comments of the code place `Beal.Klein` in the exclusion of the exponents (3, 4, 7).
- OpenAI says that the Lean proof of Beal is not the one of the paper: [note](https://github.com/openai/math/blob/main/lean/docs/385.md).

## The shape: drawers or workbench

Third proof: [resolution of singularities](https://github.com/CBirkbeck/resolutionOfSingularities), characteristic zero, 8,475 steps. Its code holds no comment.

What the reader saw, from the marks, their proportion and their place:

- the shape differs from the other proofs, which look like drawers, one inside the other;
- the definitions and the structures are close to the final theorem, and serve again several times.

The count agrees. For each proof, the 20 definitions or structures that serve the most steps. Depth: number of links from the final theorem, by the shortest way. Middle value each time.

| Proof | Depth of these 20 | Depth of a step | The 20 used the most directly: steps that use each one |
|---|---|---|---|
| singularities | 3 | 10 | 10 % |
| Beal, OpenAI | 4.5 | 7 | 4 % |
| extended Riemann, OpenAI | 5 | 10 | 5 % |
| Riemann, shorter edition | 9 | 13 | 9 % |
| abc, OpenAI | 9 | 11 | 3 % |
| abc, shorter edition | 14 | 21 | 7 % |

- **Drawers**: abc. One step holds 87 % of the proof, inside it another holds 76 %, then 69 %, 59 %, 35 %. The vocabulary lies deep.
- **Workbench**: singularities. The tools lie on top, and each part comes to use them. 1,507 steps use `MarkedTriple` directly.
- The two shapes mix: singularities has drawers too, 53 %, 33 %, then 17 %.

The theorems that the reader picked out give the plan:

| Theorem | Steps of its own | Role, from its statement |
|---|---|---|
| `strongResolution…_holds` | 8,441 | the full result |
| `strongResolution…_of_princAlg` | 808 | from the method to the result |
| `correct_kollarRules` | 4,476 | the method is correct |
| `OrderRedBody.isOrderRedSpec_mainFunctor` | 1,410 | rule `orderRed` |
| `MaxOrderRed.isMaxOrderRedSpec_orderRedAlg` | 790 | rule `maxOrderRed` |

The last two lean on each other, like the steps of a staircase:

- `orderRed` up to dimension n uses `maxOrderRed` in the dimensions below n;
- `maxOrderRed` up to dimension n uses `orderRed` up to n.

- This is written in the statements. The third rule, `divisorRed`, takes part in it too.
- That the staircase explains why the same tools come back is a reading made by the agent, not a count.

## A third shape: the chest of drawers

Fourth proof: the same code, positive characteristic, over perfect fields. 43,687 steps. This part was announced as new in December 2026.

Before opening it, reader and agent each made a bet: a workbench for the reader, many small drawers for the agent. The reader then looked at the map, before any count, for about 30 seconds:

- "drawers";
- it does not look like the workbench;
- two landmarks: `localRefinementUpToDim_of_existsStableChart`, then a drawer down to `woundDatumDichotomy`.

The count, made after:

| Drawer | Steps of its own | Share of the proof |
|---|---|---|
| `strong_embedded_local_uniformization` | 19,767 | 45 % |
| `localRefinementUpToDim` | 11,604 | 27 % |
| `existsStableChartAdaptedToAxesInAllAmbients` | 7,656 | 18 % |

- **Side by side.** In abc the large drawers are one inside the other. Here three stand next to each other, like a chest of drawers.
- **Small pieces inside.** In the first drawer, one theorem holds 41 % of the proof. Its largest part holds 8 %.
- **Not a workbench.** The 20 definitions that serve the most steps lie at depth 7, for a step at depth 12. They serve 11 % of the steps, against 29 % in characteristic zero.
- **The landmarks hold.** The first is almost all of the second drawer: 11,603 steps. The second ends the path that always takes the largest part: 45 %, 41 %, 8 %, 7 %.
- **The bets.** The workbench is wrong. The small drawers are half right: true inside, false at the top.

The study stops at the shape. What these theorems say was not studied: without a specialist to check it, a reading would not be reliable.

## One idea in several places

`Tensor.Layout`, `View` and `Cone.Env` are families of relations of the same form: two objects are the same, seen from a site or from a sector.

- The code links the first two itself: "Every finite layout gives a view."
- The link with `Cone.Env` is a reading made by the agent. No comment found says it.

## Limits

- One reader, four proofs. These are observations, not a blind test.
- For Beal and Riemann, the names were on screen, and the reader knew `Layout` and `Price` from the abc proof.
- The definitions were compared. The papers were not read in full.
- OpenAI lists four papers with the Beal proof. Three were searched.
- Singularities, characteristic zero: no paper was compared. Only the atlas and the statements were read.
- Singularities, positive characteristic: only the shape was looked at. The bets had put shapes in the reader's mind before the map.
- "Drawers", "workbench" and "chest of drawers" are images, not classes with a limit.
- The map shows what serves a lot. It does not show why, nor what is hard.
- A second AI agent checked about 45 claims on Beal and Riemann against the code and the papers: 4 false and 6 too strong, corrected since. The part on singularities did not get this check.
- No mathematician has reviewed this page.

## See also

- [Blind tests](blind-tests.md)
- [Object sheets](../objects/README.md)
