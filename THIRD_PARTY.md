# Third-party parts

## In the programs

| Part | Used in | Licence | Origin | Text in the repository | Text in `dist/licences` |
|---|---|---|---|---|---|
| `DepGraph.lean`, `graph.py`, adapted | `extractor/`, folding rules of `crates/foldout-core` | MIT, © 2026 Ahmad Hassanat | <https://github.com/ahmadhassant/riemann-proof-atlas> | `extractor/LICENSE-ATLAS` | `riemann-proof-atlas-MIT.txt` |
| JuliaMono Regular | font of the viewer | SIL OFL 1.1, © cormullion | <https://github.com/cormullion/juliamono> | `crates/foldout-viewer/assets/JuliaMono-LICENSE.txt` | `JuliaMono-OFL.txt` |
| Hack Regular | font of the viewer, brought by egui | MIT and Bitstream Vera, © Source Foundry Authors | <https://github.com/source-foundry/Hack> | none | `rust-crates.txt`, `epaint_default_fonts` |
| Ubuntu Light | font of the viewer, brought by egui | Ubuntu font licence 1.0, © Canonical | <https://design.ubuntu.com/font> | none | `rust-crates.txt`, `epaint_default_fonts` |
| egui-icons, from emoji-icon-font | font of the viewer, brought by egui | MIT, © John Slegers | <https://github.com/jslegers/emoji-icon-font> | none | `rust-crates.txt`, `epaint_default_fonts` |
| Rust crates | both programs | see each entry | `Cargo.lock` | `scripts/licences/` for the crates published without a text | `rust-crates.txt` |
| Rust standard library | both programs | MIT or Apache-2.0, with exceptions | <https://github.com/rust-lang/rust> | none | `rust-standard-library.html` |
| mingw-w64 runtime | both programs | ZPL 2.1 and others | <https://www.mingw-w64.org> | none | `mingw-w64.txt` |

## In the samples

The samples hold statements, comments and source lines of these projects. All are under Apache-2.0: `LICENSE` here, `foldout-Apache-2.0.txt` in `dist/licences`.

| Project | Samples | Origin |
|---|---|---|
| Lean 4 (`Init`, `Std`) | all | <https://github.com/leanprover/lean4> |
| Batteries | `abc`, `abc-short`, `beal`, `riemann`, `riemann-short`, `infinite-primes`, `nine-circle`, `triangular-covering` | <https://github.com/leanprover-community/batteries> |
| Mathlib | all | <https://github.com/leanprover-community/mathlib4> |
| Aesop | `abc-short`, `riemann-short` | <https://github.com/leanprover-community/aesop> |
| `lsernau/abc-lean`, © 2026 Anthropic, PBC, rewritten from the release of Alpöge et al.; some declarations adapted from Mathlib. Texts: `scripts/licences/abc-lean-NOTICE.txt` and `abc-lean-ATTRIBUTION.md`, same names in `dist/licences` | `abc-short`, `riemann-short` | <https://github.com/lsernau/abc-lean> |
| `openai/math` | `abc`, `beal`, `riemann`, `seven-colours`, `nine-circle`, `triangular-covering` | <https://github.com/openai/math> |
| Formal Conjectures, modified by OpenAI: statements of `OAI.NumberTheory.ABC.Main`, © 2025 The Formal Conjectures Authors | `abc` | <https://github.com/google-deepmind/formal-conjectures> |
| Mathlib, modified by OpenAI: `optionEquivRight_monomial` in `OAI.NumberTheory.ABC.Decoder.PacketOption`, © 2017 Johannes Hölzl, authors Johannes Hölzl, Johan Commelin, Mario Carneiro, Elias Judin | `abc` | <https://github.com/leanprover-community/mathlib4> |
| Parts of Mathlib in `OAI.NumberTheory.Transcendence.Arith.CFT.Lower`, modified by OpenAI, © 2021 Thomas Browning, authors Thomas Browning | `riemann` | <https://github.com/leanprover-community/mathlib4> |
| Patterns of Mathlib (`Mathlib.Analysis.Convex.Body`) in `OAI.NumberTheory.ExtendedRiemannHypothesis.Price.Geometry.Base`, © 2022 Paul A. Reichert, authors Paul A. Reichert | `riemann` | <https://github.com/leanprover-community/mathlib4> |
| Fragments of Lean or Mathlib in `OAI.NumberTheory.Beal.Klein.Linear`, © 2026 Sophie Morel, authors Sophie Morel | `beal` | <https://github.com/leanprover-community/mathlib4> |
| Fragments of Lean or Mathlib in `OAI.NumberTheory.Beal.Profile.RasterBasic`, © 2019 Zhouhang Zhou, authors Zhouhang Zhou, Yury Kudryashov, Sébastien Gouëzel, Rémy Degenne | `beal` | <https://github.com/leanprover-community/mathlib4> |
| Fragments of Lean or Mathlib in `OAI.NumberTheory.Beal.JetBounds.Strip`, © 2020 Yury Kudryashov, authors Yury Kudryashov | `beal` | <https://github.com/leanprover-community/mathlib4> |
| Fragments of Lean or Mathlib in `OAI.NumberTheory.Beal.SectorTap.SweepBasis`, © 2024 Michail Karatarakis, authors Michail Karatarakis | `beal` | <https://github.com/leanprover-community/mathlib4> |
| Fragments of Lean or Mathlib in `OAI.NumberTheory.Beal.Segre`, © 2022 Michael Stoll, authors Michael Stoll | `beal` | <https://github.com/leanprover-community/mathlib4> |
| Fragments of Lean or Mathlib in `OAI.NumberTheory.Beal.Rate`, © 2018 Chris Hughes, authors Chris Hughes, Abhimanyu Pallavi Sudhir | `beal` | <https://github.com/leanprover-community/mathlib4> |
| Fragments of Lean or Mathlib in `OAI.NumberTheory.Beal.Rate`, © 2022 Mario Carneiro, Heather Macbeth, authors Mario Carneiro, Heather Macbeth, Yaël Dillies | `beal` | <https://github.com/leanprover-community/mathlib4> |
| Fragments of Lean or Mathlib in `OAI.NumberTheory.Beal.PrimeEstimate.Disk`, © 2025 Stefan Kebekus, authors Stefan Kebekus | `beal` | <https://github.com/leanprover-community/mathlib4> |
| Fragments of Lean or Mathlib in `OAI.NumberTheory.Beal.Degree.SingularValues`, © 2023 Antoine Chambert-Loir, authors Antoine Chambert-Loir | `beal` | <https://github.com/leanprover-community/mathlib4> |
| Fragments of Lean or Mathlib in `OAI.NumberTheory.Beal.Degree.SingularValues`, © 2022 María Inés de Frutos-Fernández, authors María Inés de Frutos-Fernández | `beal` | <https://github.com/leanprover-community/mathlib4> |
| Fragments of Lean or Mathlib in `OAI.NumberTheory.Beal.Eisenstein.Descent334`, © 2015 Microsoft Corporation, authors Leonardo de Moura, Jeremy Avigad, Mario Carneiro | `beal` | <https://github.com/leanprover-community/mathlib4> |
| Fragments of Lean or Mathlib in `OAI.NumberTheory.Beal.Tactic.PackedRing`, © 2025 Amazon.com, Inc. or its affiliates, authors Leonardo de Moura | `beal` | <https://github.com/leanprover/lean4> |
