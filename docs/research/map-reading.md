# Reading a proof from its map

Observation made on 2026-12-29, on two proofs of [`openai/math`](https://github.com/openai/math): Beal and extended Riemann.

## Short answer

- A reader who does not read Lean picked out the main objects of the Beal proof by eye, on the map of the graph.
- The count of the links agrees in part: four of the six objects picked out in Beal are among the seven structures that serve the most steps.
- These six objects and what rests on them make 43 % of the steps. With the whole proof that the price exists: 63 %.
- The papers define most of these objects, often under another name.
- The map also showed two parts that the papers read here do not describe.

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

## One idea in several places

`Tensor.Layout`, `View` and `Cone.Env` are families of relations of the same form: two objects are the same, seen from a site or from a sector.

- The code links the first two itself: "Every finite layout gives a view."
- The link with `Cone.Env` is a reading made by the agent. No comment found says it.

## Limits

- One reader, two proofs. This is an observation, not a blind test.
- The names were on screen, and the reader knew `Layout` and `Price` from the abc proof.
- The definitions were compared. The papers were not read in full.
- OpenAI lists four papers with the Beal proof. Three were searched.
- The map shows what serves a lot. It does not show why, nor what is hard.
- A second AI agent checked about 45 claims of this page against the code and the papers: 4 false and 6 too strong, corrected since.
- No mathematician has reviewed this page.

## See also

- [Blind tests](blind-tests.md)
- [Object sheets](../objects/README.md)
