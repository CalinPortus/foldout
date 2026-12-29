# foldout

Explorer for giant Lean proofs: navigable graph, progressive unfolding, statements and proofs read in plain language.

Status: proof of concept.

![The main parts of the abc proof, largest first, and the sheet of one of them](docs/images/backbone.png)

<details>
<summary>More screenshots</summary>

A whole proof unfolded: "Covering a tetrahedron with cylinders", 200 steps.

![A proof of 200 steps, all unfolded](docs/images/unfolded.png)

A proof read step by step. Each blue name opens its sheet.

![A proof of abc, one sentence for each step of the author](docs/images/proof.png)

Search in the names, in the comments and in the texts of the files.

![A search that no name answers, found in the comments](docs/images/search.png)

A step and its sheet: the author's comment, the explanation of the file, the statement put into words.

![A step of the short edition of abc, with its sheet](docs/images/sheet.png)

</details>

| Read | To learn |
|---|---|
| [How it works](docs/architecture.md) | from the Lean proof to the sheet: compile, database, requests |
| [Blind tests](docs/research/blind-tests.md) | what the sheets alone tell about abc, Beal and Riemann |
| [Reading a proof from its map](docs/research/map-reading.md) | the main objects of Beal and Riemann, and the shape of two others, picked out by eye, then checked |
| [Object sheets](docs/objects/README.md) | one definition of a proof in plain words, and how to write such a sheet |
| [File formats](docs/format.md) | `graph.jsonl` and `atlas.db` |
| [Four days to read giant proofs](docs/four-days.md) | how foldout was made, what works, what does not, and last trials on two proofs never seen |
| [Changelog](CHANGELOG.md) | what each version brings |

## Problem

- The AI-generated proofs of December 2026 are checked by Lean, but nobody reads them.
- Lean guarantees the proof, not the meaning of the statement.
- A line-by-line translation is exact but unreadable: 250,000 pages for Riemann (Alpöge).

| Proof | Lean lines |
|---|---|
| Riemann, Alpöge + Claude | ~17 M |
| 41 statements, Alpöge (abc included) | 14.6 M |
| Resolution of singularities, anonymous | 4.5 M |
| Extended Riemann, OpenAI | ~200 k (1,081 modules) |
| Beal + Fermat, OpenAI | 176 k |
| abc, OpenAI | ~105 k (508 modules, shared modules included) |

- abc measured on 2026-12-26: import closure of `OAI.NumberTheory.ABC.Main` in `openai/math`.

## Proposal

- Input: a compiled Lean proof.
- Output: one `atlas.db` file (SQLite) per proof.
- Viewer: opens an `atlas.db`, unfolds the proof node by node, orders by structural importance.
- Never read everything: only the path you open.

## Try it on Windows

1. Download the zip from the [releases page](https://github.com/CalinPortus/foldout/releases).
2. Unzip the whole folder.
3. Double-click `foldout-viewer.exe`.
4. Pick a sample.

- No Lean, no installation, no network.
- The program is not signed: Windows may show a warning at the first launch.
- To build the folder yourself: see Build.

## Samples

| Sample | Origin | Statement |
|---|---|---|
| Infinitely many primes | Mathlib | for any whole number, some prime is at least as large |
| Seven colours for the plane | `openai/math` | seven colours suffice for the plane, two points at distance 1 never sharing a colour |
| Nine points on a circle | `openai/math` | nine points of a circle whose copies can be kept from having a single colour, in any dimension |
| Covering a tetrahedron with cylinders | `openai/math` | a covering whose bases have a total area below half the smallest shadow |
| The abc conjecture, OpenAI proof | `openai/math` | the abc conjecture, for all exponents above 1 |
| Beal's conjecture, OpenAI proof | `openai/math` | two powers that add up to a third, exponents at least 3: the three bases share a prime factor |
| The extended Riemann hypothesis, OpenAI proof | `openai/math` | the zeros of the zeta function, apart from -2, -4, -6 and so on, all have real part 1/2; shown first for a whole family of such functions |
| The abc conjecture, Alpöge and Claude proof, short edition | `lsernau/abc-lean` | the abc conjecture, with a constant for each exponent above 1 |
| The Riemann hypothesis, Alpöge and Claude proof, short edition | `lsernau/abc-lean` | the zeros of the zeta function, apart from -2, -4, -6 and so on, all have real part 1/2 |

- Mathlib, `openai/math` and `lsernau/abc-lean` are under Apache-2.0.
- The two short editions say that no person has read them in full.

## What foldout tells

| What | Comes from | How far to trust it |
|---|---|---|
| statement, links between steps, axioms used | Lean | exact |
| weight of a step, what uses it, what it rests on | computed from these links | exact |
| same statement already in the library | strict comparison | sure when found, some are missed |
| statement in plain words | fixed rules | the Lean statement is the reference |
| proof, step by step | fixed rules on the text of the author | tells what is done, not what is left to prove |
| comments, explanations of the files | the authors | not checked by Lean |

- Exact: faithful to what Lean checked. It does not say that the statement means what its name suggests.
- The plan of a proof, the "how", can be read there. Where an idea comes from, the "why", most often stays in the paper: see the [blind tests](docs/research/blind-tests.md).
- Any SQLite tool can ask the same questions: see [requests](docs/architecture.md#ask-the-database-yourself).

## Architecture

```mermaid
flowchart LR
    P[Lean proof + Mathlib] --> X[Extractor<br/>Lean metaprogram]
    X --> J[(graph.jsonl)]
    J --> I[foldout import<br/>Rust]
    I --> D[(atlas.db<br/>SQLite)]
    D --> V[foldout-viewer<br/>Rust, egui]
```

| Folder | Role |
|---|---|
| `extractor/` | Lean metaprogram, writes `graph.jsonl` |
| `crates/foldout-core` | import: folding, metrics, readings |
| `crates/foldout-cli` | `foldout` command: `import`, `stats`, `show` |
| `crates/foldout-viewer` | desktop viewer |
| `docs/architecture.md` | how the parts work together |
| `docs/format.md` | both file formats |
| `docs/research/` | blind tests: one page per test, and a summary |

- Two separate tools: extraction needs the Lean toolchain, reading does not.
- The extractor is the only part not in Rust: only the compiled environment knows the real dependencies.
- The `.db` file is the exchange format.
- No container, no server.

## Build

Windows folder, from Linux:

```sh
rustup target add x86_64-pc-windows-gnu
scripts/dist.sh
```

- Needs the mingw-w64 tools (`x86_64-w64-mingw32-gcc`, `x86_64-w64-mingw32-windres`).
- Writes `dist/`: programs, sample atlases, licences.
- `OPENAI_MATH`, `ABC_LEAN` and `MATHLIB`: folders of the Lean sources, optional. Without them, the atlases hold no source text.
- `scripts/sources.sh DIR` fetches these Lean files, and only those the samples use. Its header gives the command that follows.

Built by GitHub:

| File | When | Result |
|---|---|---|
| `.github/workflows/ci.yml` | each push on `main`, each pull request | format, warnings, tests |
| `.github/workflows/release.yml` | a tag `v` + the version of `Cargo.toml` | the same tests, then a draft release with the zip |
| the same, started by hand from the Actions page | on demand | the zip, kept with the run |

- A draft release is not public: read it, then publish it by hand.
- Its text is the section of the version in [CHANGELOG.md](CHANGELOG.md), then `scripts/release-notes.md`. Without that section, the build stops.
- The Lean proofs are not compiled again: their graphs are in `samples/`.

## From a Lean proof to the viewer

Example: "Seven colours for the plane", from [`openai/math`](https://github.com/openai/math).

1. Build the two tools, once, from the foldout folder:

```sh
cargo build --release -p foldout-cli
(cd extractor && lake build)
export FOLDOUT=$PWD
```

2. Go to the Lean project of the proof, and compile the proof:

```sh
cd path/to/proof
lake exe cache get      # Mathlib already compiled, when the project uses it
lake build OAI.Geometry.PlaneColoring.Main
```

3. Extract the graph of its steps:

```sh
lake env $FOLDOUT/extractor/.lake/build/bin/foldout-extract \
  --import OAI.Geometry.PlaneColoring.Main \
  --project OAI \
  --root OAI.Problem160.properColoring_seven \
  --out proof.jsonl
```

4. Make the atlas:

```sh
$FOLDOUT/target/release/foldout import proof.jsonl -o proof.db --src . \
  --title "My proof" --title "fr=Ma preuve" --about "What the proof shows."
```

5. Open `proof.db` in the viewer.

| To adapt | Meaning |
|---|---|
| `--import` | module that holds the main theorem |
| `--project` | first part of the module names of the proof: tells it apart from its libraries |
| `--root` | full name of the main theorem |

- The proof and the extractor must use the same version of Lean.
  - Read the version in the `lean-toolchain` file of the proof.
  - The extractor is set to v4.34.1. For another version: copy that file over `extractor/lean-toolchain`, then `lake build` again.

| Lean version | Proofs | Extractor |
|---|---|---|
| v4.33.1 | Riemann, Alpöge: original, ~17 M lines | builds unchanged, own tests pass |
| v4.34.1 | OpenAI; 41 statements, Alpöge | used for the samples |
| v4.35.0 | Riemann, Alpöge: [shorter edition](https://github.com/lsernau/grh-lean), ~300 k lines | builds unchanged, own tests pass |
| v4.36.0 | abc and Riemann, Alpöge: [shorter edition](https://github.com/lsernau/abc-lean) of the 41 statements | builds unchanged, own tests pass, both proofs extracted |

- v4.33.1 and v4.35.0: tried on the extractor's test file only, not on these proofs.

Time and memory:

| Step | Time | Memory |
|---|---|---|
| Lean compilation | abc: about 4 minutes. Extended Riemann: 53 minutes | 8 to 12 GB, of which 1 to 2 GB for Lean itself and the rest cache |
| extraction | abc: 2 to 6 minutes. Extended Riemann: 15 minutes | up to 8 GB, most of it compiled files mapped from disk |
| import | abc: 2 seconds | small |

- The Lean compilation takes most of the time. Lean, compilation and extraction, takes the memory: foldout itself needs little.
- Cache: the compiled files of Mathlib, which Linux keeps in memory to avoid reading them again from disk.
  - It grows when memory is free. Linux takes it back when another program needs it.
  - With less free memory, the compilation is slower.
- Memory of the compilation: measured on another proof of abc, 597 files, 6 threads, Lean v4.36.0.
- Measured on a 16-thread computer with 15 GB for Linux, memory of the other programs not counted.
- The 17 M lines are out of reach there: 175,187 files, more than 3 hours on a group of servers ([source](https://mrubinst.github.io/grh-lean-verification/)).
- All the options: `extractor/README.md` and `foldout import --help`.

## Analyses

| Query | Reveals |
|---|---|
| dominator tree of the main theorem | mandatory steps: the skeleton |
| theorems by number of steps of their own | the backbone: the main parts, largest first |
| theorem without a variable, whose conclusion and at least one hypothesis are named statements | "if A, then B": how the main parts follow one another |
| theorem that rests only on definitions and their conditions | bricks: the base of the others |
| high betweenness | key steps: the crossroads of the proof |
| project definitions by number of users | the notions the proof relies on most |
| local theorem whose statement exists in the library | noise, to fold |
| same statement hash in several proofs | candidate for Mathlib |

- Library declarations are leaves, folded by default.
- Backbone: the conditions of a structure are not counted as theorems. They are part of its definition.
- Bricks: directly or through a definition. A proved instance counts as a theorem.
- Hash limit: two equivalent statements written differently do not match.
- Lean's own expression hash has 32 bits: too short for Mathlib. foldout computes 64 bits and confirms every match.

## Readings

- A reading puts a statement into French or English with fixed rules, offline.
- Only the logical structure and the variables are put into words. Formulas stay in Lean notation.
- The Lean statement is the reference.
- A name in a reading opens its declaration. Two possible declarations, or a name written before `:=`: no link.
- Statements first: short, named, and the weak link of the verification.

What foldout puts into words today:

| Part of a step | Example in Lean | Put into words |
|---|---|---|
| statement: what is given, what is claimed | arguments, hypotheses, conclusion | yes |
| definition: what an object means | `def`, `structure` | yes |
| proof: what the author does | the text after `:= by` | yes, one sentence for each step that a rule knows |

- For a proof, a sheet also lists the steps it uses.
- The sentences about a proof need its source text. They come from this text alone: they do not tell what is left to prove after a step.
- A step that no rule knows stays in Lean: 1,294 of 212,837 lines in the five large samples.
- Not read: proofs written as an equation by cases (`| 0 => …`).
- A proof of one line can be followed to the step it names, three steps at most.
- When the file of a step starts with an explanation, the sheet shows it.
  - It is the text that comes with the proof, not written by foldout. Lean does not check it.
  - `foldout import --src` reads it.

What could be added for the steps where Lean works by itself. Not started, not decided:

| Command in a proof | What it does | What foldout could show |
|---|---|---|
| `simp`, `aesop` | Lean searches by itself | the theorems it found |
| `ring`, `linarith` | Lean calculates by itself | the calculation |
| `omega` | Lean solves a problem on whole numbers by itself | nothing useful: its trace is unreadable |

## Milestones

From the smallest proof to the largest:

| Proof | Lines of Lean | Steps | Imported into foldout | In the samples |
|---|---|---|---|---|
| four small proofs | under 3 k each | under 1 k each | yes | yes |
| abc, OpenAI | ~105 k | 9,833 | yes | yes |
| Beal, OpenAI | ~176 k | 19,805 | yes | yes |
| extended Riemann, OpenAI | ~200 k | 16,465 | yes | yes |
| abc, Alpöge, shorter edition | ~131 k | 7,848 | yes | yes |
| Riemann, Alpöge, shorter edition | ~118 k | 6,748 | yes | yes |
| resolution of singularities, anonymous: characteristic zero only | ~150 k | 8,475 | yes | no: no licence found |
| resolution of singularities, anonymous: positive characteristic, over perfect fields | ~589 k | 43,687 | yes | no: no licence found |
| resolution of singularities, anonymous: the whole | ~4.5 M | unknown | not tried | no |
| Riemann, Alpöge, original | ~17 M | unknown | not tried | no |

- Shorter editions: [`lsernau/abc-lean`](https://github.com/lsernau/abc-lean), rewritten from the 41 statements. Its Riemann proof is not the one of 17 M lines.
- They were compiled, imported and opened in the Windows viewer on 2026-12-28.

## Prior work

| Tool | Gap |
|---|---|
| Riemann Proof Atlas (arXiv 2612.08225) | split by file for human review; no queryable base, no unfolding |
| doc-gen4 | documents a library, does not follow a proof |
| leanblueprint (Massot) | written by hand, before the proof |
| LeanDojo | extraction to train models, not to read |
| Verbose Lean (Massot) | controlled natural language, FR and EN; handwritten proofs |

- The Atlas publishes its extractor and its graph under MIT.
- foldout adapts that extractor and reads that graph.

## Risks

- Versions: each proof pins its Lean and Mathlib versions. One extractor build per Lean version.
- Compilation: Sutherland used 192 cores for the largest proofs. The 17 M lines do not fit on a workstation.

## Decisions

| Question | Decision | Date |
|---|---|---|
| Is the Atlas extractor published? | yes, MIT, adapted here | 2026-12-26 |
| Export format | JSON Lines from Lean, converted to SQLite in Rust | 2026-12-26 |
| Tauri or egui | egui, full Rust | 2026-12-26 |
| Interface language | translatable, English by default, French shipped with the proof of concept | 2026-12-26 |
| Documentation language | English | 2026-12-26 |
| Licence | Apache-2.0 | 2026-12-26 |

## Licence

- foldout: Apache-2.0, see `LICENSE`.
- Third-party parts: see `THIRD_PARTY.md`.

## Sources

- [The Riemann Proof Atlas, arXiv 2612.08225](https://arxiv.org/abs/2612.08225)
- [Riemann Proof Atlas, code and data](https://github.com/ahmadhassant/riemann-proof-atlas)
- [OpenAI, math](https://github.com/openai/math)
- [Sutherland, alpoge-anon-claude](https://github.com/AndrewVSutherland/alpoge-anon-claude)
- [Sernau, abc-lean: shorter edition of the 41 statements](https://github.com/lsernau/abc-lean)
- [Rubinstein, the 41 Alpöge files](https://www.math.uwaterloo.ca/~mrubinst/alpoge_41_statements/)
- [OpenAI, extended Riemann: Lean checks](https://dev.to/paullovelace/openai-claims-the-extended-riemann-hypothesis-two-outside-lean-checks-pass-and-what-that-does-not-2o08)
- [OpenAI, Beal: Lean check](https://www.vlsi.kr/en/openai-beal-conjecture-proof-claim-lean-verification-en/)
- [MACCUS, abc: checks and obfuscation](https://maccus.fr/en/abc-conjecture-lean-checks/)
