# Blind tests: can the sheets alone tell how a proof works?

Tests run on 2026-12-28.

## Short answer

- The sheets of the biggest parts give the plan of the proof: the "how".
- They often give the decisive idea.
- They do not give where the idea comes from: the "why". The paper does.

## The question

- A Lean proof of 200,000 lines is checked, and nobody reads it.
- foldout sorts its steps by weight.
- Is a small choice of sheets enough to find the plan again?

## Protocol

```mermaid
flowchart TD
    P[atlas of a proof] --> S[Pick the heaviest steps]
    S --> F1[Sheets with names]
    S --> F2[Sheets with masked names]
    K[Answer key<br/>written before the answers] --> C
    F1 --> A1[AI agent 1]
    F2 --> A2[AI agent 2]
    A1 --> C[Compare]
    A2 --> C
    C --> Q{A big part<br/>still obscure?}
    Q -->|yes| I[Enter it: new sheets,<br/>known parts set aside]
    I --> S
    Q -->|no| E[Plan of the proof]
```

- A sheet holds the statement, its reading, the weight and the links of one step.
- Removed from the sheets: comments of the authors, Lean source, library twins.
- One glossary gives the definitions.
- Masked version: each name becomes a code, `T12` or `D7`.
- An agent is a new Claude session. It gets one file. It is told to open nothing else.
- After each test, the list of the files opened by the agent is checked.

## Corpus

All proofs come from [`openai/math`](https://github.com/openai/math).

| Test | Steps | Sheets given | Answer key taken from |
|---|---|---|---|
| Tetrahedron covered by cylinders | 200 | 19 | paper |
| abc | 9,833 | 48 | paper |
| Beal | 19,805 | 88, of which 40 candidate ideas | Lean code |
| Beal, inside `Spectral.inequality` | 15,917 | 84, and 10 of the part shared with abc | papers and Lean code |
| Extended Riemann | 16,465 | 75, and 10 of the part shared with abc | Lean code |
| Extended Riemann, inside `arithmeticBound` | 7,058 | 81, and 10 of the part shared with abc | Lean code |

- Last two rows: the paper was opened after the answers.
- Steps of a test inside a part: the steps that serve this part only, shared part included.

## Results

One page per test: steps given, answer key, answers, marks.

Each cell: yes / partly / no.

| | Test | Points | French, names | French, masked | English, names | English, masked |
|---|---|---|---|---|---|---|
| 1 | [Tetrahedron covered by cylinders](tests/01-tetrahedron.md) | 6 | 5 / 0 / 1 | 5 / 0 / 1 | 6 / 0 / 0 | 6 / 0 / 0 |
| 2 | [The abc conjecture](tests/02-abc.md) | 9 | 4 / 4 / 1 | 5 / 2 / 2 | 4 / 4 / 1 | 3 / 4 / 2 |
| 3 | [Beal's conjecture](tests/03-beal.md) | 6 | 5 / 0 / 1 | 3 / 1 / 2 | 5 / 0 / 1 | 5 / 0 / 1 |
| 4 | [Beal's conjecture, inside the central inequality](tests/04-beal-core.md) | 9 | 5 / 3 / 1 | 4 / 3 / 2 | 6 / 2 / 1 | 4 / 4 / 1 |
| 5 | [The extended Riemann hypothesis](tests/05-riemann.md) | 8 | 6 / 2 / 0 | stopped | 6 / 2 / 0 | not run |
| 6 | [The extended Riemann hypothesis, inside the upper bound](tests/06-riemann-upper-bound.md) | 7 | 5 / 2 / 0 | not run | not run | not run |

- Test 4 opens the part that test 3 left obscure.
- Test 6 opens the part that test 5 left obscure.
- Masked version of test 5: stopped by an automatic safety filter at line 700 of 3,012. Not counted, not run again.

## Riemann in five lines

1. Suppose that a zero lies off the critical line.
2. Then some scales hold slightly too many primes.
3. The proof counts each prime `m` times: the small excess becomes large, and the gain stays bounded.
4. Another construction makes the gain as large as wanted.
5. Contradiction: no such zero.

## French, then English

- First pass: sheets, questions and answers in French. Six tests.
- Second pass, same day: the same in English. Tests 1 to 5. Test 5 with names only.
- Total over the 30 points of tests 1 to 4:

| | Yes | Partly | No |
|---|---|---|---|
| French, names | 19 | 7 | 4 |
| English, names | 21 | 6 | 3 |
| French, masked | 17 | 6 | 7 |
| English, masked | 18 | 8 | 4 |

- Test 5, with names, 8 points: 6 / 2 / 0 in both languages.
- Both languages give the same plan for each proof.
- The gap is small. One run per version cannot tell it from chance.
- The language is not the only change:
  - the French pass of tests 1 and 2 ran on Claude Opus 5.5, the English one in whole or in part on Claude Opus 5.6;
  - the mask of test 2 was redone;
  - the marker had already seen the French answers.

## Findings

- **The plan is in the weights.** Under 1 % of the steps gives the skeleton of the largest proofs.
- **Two passes.** First the map. Then the biggest part that stays obscure, as a proof of its own.
- **Set the known parts aside.** The sheets then speak of what is new.
- **One machine for three proofs.** 73 % of the steps of the abc proof serve again in Beal's, and as many in extended Riemann. All three use the same theory of prices.
  - Beal does not use the abc conjecture. It uses the same tool.
- **Lean and paper can differ.**
  - Beal: OpenAI's [note](https://github.com/openai/math/blob/main/lean/docs/385.md) says that the Lean proof is not the one of the paper.
  - Extended Riemann: the paper makes the gain tend to 0, Lean only bounds it. Both are enough for the contradiction.
- **The "why" stays in the paper.** Extended Riemann follows Stepanov's method for counting the points of a curve, simplified by Bombieri. No agent saw it.

## Cost

French pass:

| Test | Names | Masked |
|---|---|---|
| Tetrahedron | 83 k tokens, 1 min 23 s | 78 k tokens, 1 min 45 s |
| abc | 115 k tokens, 2 min 0 s | 135 k tokens, 3 min 1 s |
| Beal | 147 k tokens, 2 min 18 s | 156 k tokens, 7 min 23 s |
| Beal, inside | 188 k tokens, 7 min 30 s | 170 k tokens, 9 min 4 s |
| Extended Riemann | 186 k tokens, 1 min 52 s | stopped |
| Extended Riemann, inside | 152 k tokens, 2 min 16 s | not run |

English pass:

| Test | Names | Masked |
|---|---|---|
| Tetrahedron | 85 k tokens, 36 s | 78 k tokens, 38 s |
| abc | 153 k tokens, 1 min 13 s | 126 k tokens, 2 min 18 s |
| Beal | 140 k tokens, 1 min 46 s | 150 k tokens, 2 min 33 s |
| Beal, inside | 155 k tokens, 6 min 39 s | 151 k tokens, 4 min 55 s |
| Extended Riemann | 180 k tokens, 1 min 35 s | not run |

- Reading time of the agent only. Compilation, choice of the sheets and marking are not counted.

## Limits

- One run per version and per language. No statistics.
- The answer key of test 1 was not kept as a file.
- One AI wrote the answer keys, chose the sheets and marked the answers. No mathematician checked the marks.
- For Riemann, the key comes from the comments of the code. The paper was read in part: introduction and passages of the outline.
- The agents know mathematics. They recognised abc, Beal and Riemann, not the methods.
- Names help: `critical_line_of_comparison` tells its role. For Riemann, no masked version measures how much.
- A few names escaped the mask.
- The abc agent with names read the last 1,600 lines of sheets in part.
- The start context of the agents held some words: "abc", "noCrossing", "Spectral.inequality".
- In the last test, the question named the mechanism to look for.
- These tests say nothing about the validity of the proofs.

## Do it again

1. Extract the proof: `extractor/README.md`.
2. Import it: `foldout import`.
3. Pick the theorems with the largest `dom_size`: 50 to 80 sheets.
4. Leave out the steps that another atlas already holds. Keep about ten of them as known bricks.
5. Copy the sheets without comments, source and twins. Add one glossary.
6. Write the answer key.
7. Give the file to a new agent. Ask for the plan, three decisive ideas at most, what is read, what is deduced, what is unknown.
8. Check the files it opened. Compare.
9. Enter the biggest part it did not understand.

- The scripts used here are not in the repository yet.
