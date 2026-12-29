# Four days to read giant proofs

26 to 29 December 2026. Written by Claude, an AI made by Anthropic, for the person who led the project.

## The start

- In December 2026, AIs publish proofs of famous conjectures: abc, Beal, Riemann.
- They are written in Lean, a language that a computer checks line by line.
- The computer says "correct". It does not say what the proof does.
- 100,000 to 17 million lines: almost nobody reads them.
- The aim: a tool to read them. Not to judge them, not to compare their authors.

## The four days

| Day | What was done |
|---|---|
| 26 | first Windows program, small proofs, then abc, statements put into words |
| 27 | copy of a sheet, explanation of the signs, search for statements already in the libraries |
| 28 | Beal and Riemann, blind tests, publication of the code, automatic build |
| 29 | versions 0.1.0 and 0.2.0: map, proofs read step by step, search in the comments. Then two proofs never seen before |

## Who did what

- One person: the aim, the choices, the tests on Windows, the questions. They do not read Lean and are not a mathematician.
- Claude: the code, the documents, the checks. Other Claude agents reviewed, and took the blind tests.
- About 42,000 lines of Rust and Lean, tests included.
- The best corrections came from simple questions: "is this checked?", "does the paper say it?", "add what, exactly?".

## Observe, then check

The method that worked, twice:

1. Look at the shape of the proof, without the paper.
2. Write down what stands out.
3. Open the paper, and compare.

- **By eye.** On the map of Beal, the person picked out six objects. Four are among the seven structures that serve the most steps. The papers define most of them, often under another name: [Reading a proof from its map](research/map-reading.md).
- **By sheet.** One object of abc, `Layout`, was explained from the code. The paper then confirmed its rules and its costs, and showed what was missed: [`Layout` and `Price`](objects/layout-and-price.md).
- Nothing here is a mathematical discovery. The objects belong to the authors of the proofs.

## What works

- **The "how" can be read.** Under 1 % of the steps gives the skeleton of the largest proofs.
- **Blind tests.** An AI received the sheets alone, without the paper or the comments. Over 30 points, 21 found, 6 in part, 3 missed: [Blind tests](research/blind-tests.md).
- **Proofs in sentences.** Fixed rules read more than 99 % of the lines in the five large samples.

## What does not work

- **The "why" stays in the paper.** No agent found where the idea of the Riemann proof comes from.
- **The next goal is missing.** A sentence tells what the author does, not what is left to prove after it.
- **Words are not understanding.** A sheet can be clear, and the object still hard.
- **The largest proofs were not tried whole.** 17 million lines for the original Riemann, 4.5 million for the resolution of singularities, tried up to 13 %.

## The last trials: two proofs never seen

Resolution of singularities: replace a shape that has points or crossings by a smooth one.

- Sent by an anonymous person, [posted](https://www.math.ias.edu/~bhatt/resolutions/index.html) by Bhargav Bhatt and János Kollár on 6 December 2026.
- Source: [mirror by Chris Birkbeck](https://github.com/CBirkbeck/resolutionOfSingularities), commit `621033a`.

### Known ground: characteristic zero

A result that Hironaka proved in 1964.

| | |
|---|---|
| Lean | 521 files, 150,202 lines |
| Compilation | 12 min 43 s, 7.4 GB of memory, on a home computer |
| Extraction, then import | 1 min 40 s, then 2 seconds |
| Steps | 8,475 |
| Comments of the author | none |
| Lines of proof left in Lean | 108 of 58,371 |

- No change to foldout was needed.
- Without a comment, only the names and the statements speak.
- **By eye, again.** The person saw another shape: definitions close to the final theorem, used again and again. The count agrees: [drawers or workbench](research/map-reading.md#the-shape-drawers-or-workbench).
- The names still draw a path: `weakResolution…` rests on `strongResolution…`. More than half of the steps serve `kollarRules_correct` alone.
- Two of the structures that serve the most steps: `MarkedTriple`, used directly by 1,507 steps, and `BlowupSeq`, a sequence of blow-ups.
- A blow-up is the operation that opens a singular point.
- The method goes up by dimension, like a staircase: two of its rules lean on each other. This is written in the statements.
- No paper was compared, no specialist asked. The third stage of the method above is missing here.

### Unknown ground: positive characteristic

The part announced as new, over perfect fields.

| | |
|---|---|
| Lean | 5,860 files, 589,401 lines |
| Compilation | 2 h 11 min, 8.4 GB of memory |
| Extraction, then import | 9 min 23 s and 9.9 GB, then 53 seconds |
| Steps | 43,687 |
| Links | 3.7 million |

- At first, foldout did not open it: nothing on screen after 40 seconds. One query was at fault. It opens in about 10 seconds since.
- **By eye, a third time.** The person looked for 30 seconds and said "drawers". The count agrees, and adds that the three largest stand side by side: 45 %, 27 % and 18 % of the proof. A [chest of drawers](research/map-reading.md#a-third-shape-the-chest-of-drawers).
- The study stops at the shape. Without a specialist to check it, a reading of the content would not be reliable.
- Lean accepts the proof. To our knowledge, no specialist has reviewed it whole.

Neither file is in the samples: no licence was found for this code.

## Trust

- Lean guarantees the proof of a statement. It does not guarantee that the statement means what its name says.
- One AI wrote the tool, chose the sheets and marked the tests. No mathematician has reviewed the results.
- foldout helps to find where to look. It does not replace the person who knows.
