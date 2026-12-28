# foldout-extract

Writes the dependency graph of a compiled Lean proof as JSON lines.

- Input: the `.olean` files of a proof, and the names of its main theorems.
- Output: `graph.jsonl`, described in [`docs/format.md`](../docs/format.md), section 1.
- `foldout import` turns the output into an `atlas.db`.

## Build

```sh
cd extractor
lake build        # .lake/build/bin/foldout-extract
lake test         # checks on Tests/Fixture.lean
```

- Needs Lean v4.34.1, nothing else. No Mathlib.
- `elan` installs the version named in `lean-toolchain`.

## Run

Run it from the Lake workspace that contains the compiled proof. `lake env` tells it where the
`.olean` files are.

```sh
cd path/to/proof
lake env path/to/foldout-extract \
  --import OAI.Geometry.PlaneColoring.Main \
  --project OAI \
  --root OAI.Problem160.properColoring_seven \
  --out seven-colours.jsonl
```

| Option | Meaning | Repeatable |
|---|---|---|
| `--import MODULE` | module to load | yes |
| `--project PREFIX` | module prefix of the proof, by component: `OAI` does not match `OAIfoo` | yes |
| `--root NAME` | main theorem | yes |
| `--out FILE` | output, replaced only when the run succeeds | no |

- Exit code: `0` success, `1` failure, `2` wrong arguments.
- Progress and warnings go to stderr.
- A private root is written with its full name: `_private.My.Module.0.My.lemma`.
- The same input gives the same bytes.

Smallest run, without Mathlib:

```sh
cd extractor
lake build Tests
lake env .lake/build/bin/foldout-extract --import Tests.Fixture --project Tests \
  --root Fixture.main --out fixture.jsonl
```

## Samples

In `../samples`, compressed with `gzip -9n`.

| File | Proof | Project | External | References | CPU time |
|---|---|---|---|---|---|
| `infinite-primes` | there are infinitely many primes, expanded down to Lean core | 342 | 374 | 3,351 | 20 s |
| `seven-colours` | seven colours are enough for the plane at unit distance | 31 | 515 | 2,954 | 9 s |
| `nine-circle` | a nine-point configuration that is not Ramsey | 264 | 1,303 | 15,687 | 13 s |
| `triangular-covering` | a covering of a tetrahedron by triangular cylinders | 261 | 1,431 | 26,446 | 14 s |
| `abc` | the abc conjecture, OpenAI proof | 12,885 | 8,112 | 601,729 | 206 s |
| `beal` | Beal's conjecture, OpenAI proof | 26,894 | 10,914 | 1,253,735 | 828 s, libraries not loaded included |
| `riemann` | the extended Riemann hypothesis, OpenAI proof | 21,559 | 12,812 | 1,102,421 | 895 s elapsed |
| `abc-short` | the abc conjecture, short edition of the Alpöge proof | 12,812 | 12,667 | 799,587 | 105 s |
| `riemann-short` | the Riemann hypothesis, short edition of the Alpöge proof | 11,034 | 12,419 | 694,869 | 125 s elapsed |

- CPU time: user and system, one run, with 9 GB of memory available and other programs at work.
- `abc` took 143 s to 206 s over four runs, and as long in elapsed time.
- These times leave out the libraries that are not loaded.
- `abc` imports `Mathlib` too. The libraries that are not loaded are read as well: see "Library twin".
- Compared with the 34 libraries that OpenAI's repository requires, 23,700 modules read:
  - 311 s of CPU time for `abc`, 388 s elapsed; about 160 s elapsed for each other sample, two at a time;
  - `abc` has 3 twins: `instFactPrimeValNat` in Mathlib, `log2_pos` in PrimeNumberTheoremAnd,
    `finrank_pos` in Iut. `beal` and `riemann` have 16 each. The four small samples have none.
- `abc-short` and `riemann-short`: Lean v4.36.0, not compared with the 34 libraries. No twin in Mathlib.
- These libraries were compiled for their statements only:
  - proofs by tactics replaced by `sorry`, with `debug.byAsSorry`;
  - a file is written even when some declarations fail: many libraries target another version of Lean;
  - 22,998 files of 23,013 written, 1,098 of them with errors. A statement that failed is not compared.
- Compile the 508 modules of `abc` first: 255 s with `LEAN_NUM_THREADS=8`, 3 GB of memory.
- `beal` needs 672 more modules: 786 s. Its extraction takes 993 s elapsed.
- Elapsed time depends on the disk cache: 12 s when the `.olean` files are in it, up to 6 minutes when
  memory is short.
- Peak resident memory: 7 to 8 GB, most of it `.olean` files mapped from disk.
- Imports and roots, one line per sample:

```
infinite-primes      --import Mathlib --project Mathlib --root Nat.exists_infinite_primes
seven-colours        --import OAI.Geometry.PlaneColoring.Main --project OAI --root OAI.Problem160.properColoring_seven
nine-circle          --import OAI.Combinatorics.EuclideanRamsey.NineStatement --project OAI --root OAI.EuclideanRamsey.NineStatement.nine_circle_configuration
triangular-covering  --import OAI.Geometry.TriangularCovering.Main --project OAI --root OAI.TriangularCovering.main
abc                  --import OAI.NumberTheory.ABC.Main --import Mathlib --project OAI --root OAI.NumberTheory.ABC.abc
beal                 --import OAI.NumberTheory.Beal.Main --import Mathlib --project OAI --root OAI.NumberTheory.Beal.conjecture
riemann              --import OAI.NumberTheory.ExtendedRiemannHypothesis.Main --import Mathlib --project OAI --root OAI.NumberTheory.ExtendedRiemannHypothesis.riemannHypothesis
abc-short            --import Theorems.Abc --project Theorems --project New --project Lib --project Definitions --root Theorems.abc
riemann-short        --import Theorems.Riemann --project Theorems --project New --project Lib --project Definitions --root Theorems.riemannHypothesis
```

- Larger run: three Mathlib theorems, 40,811 declarations, 957,994 references, 205 s.

## How it works

1. Load the modules, private data and proof terms included, whatever the modules export.
2. Walk the constants used by the type and the value of each declaration, from the roots.
3. Expand the declarations of the project. Anything else is an external leaf.
4. Visit the owner of each helper too, in the libraries as well. A proof can use the helper alone:
   `f._proof_1` without `f` when Lean unfolds `f`, `foo._simp_1` without `foo` after `simp`.
5. Hash the statements and look for library twins.
6. Print each declaration as if at the place where it was written.

| File | Content |
|---|---|
| `FoldoutExtract/Main.lean` | command line |
| `FoldoutExtract/Graph.lean` | walk, owners of helpers, twins |
| `FoldoutExtract/Hash.lean` | statement hash, comparison of statements |
| `FoldoutExtract/Print.lean` | printer options, notations switched on |
| `FoldoutExtract/Shown.lean` | what the printed text shows, for `hidden` and `ops` |
| `FoldoutExtract/Tree.lean` | statement tree |
| `FoldoutExtract/Emit.lean` | JSON lines |

### Choices left open by the format

- `cls` is `obj` for a variable of type `Prop`: it is a proposition, not a type.
- `∃!` is never merged: `∃! x, ∃! y, p` differs from `∃! (x, y), p`.
- `body`, `set` and `value` of a recursive definition show the definition as written. The kernel holds
  its translation to recursors. `refs` follows the kernel.
- `body`, `set` and `value` are written for external leaves too.
- A definition whose type is a proposition has binders only: its value is a proof.
- `num` of the tree is written on definitions only. A constructor has none: `Nat.succ`.
- `num` looks at the constant and at the library that declares it. A `Real` of the proof has none, even
  at the root.

`alike` of the tree:

- The entry is the text of the atom, or the text of one side when the two sides of a relation look the
  same: `𝓝 a` for `𝓝 a ≤ 𝓝 a`.
- Two filters are compared when the types of their elements print the same: `atTop` on `ℕ` and on `ℝ` do
  not look alike.
- A relation is an atom with exactly two explicit arguments. `MeasurePreserving f volume volume` has
  three: its two `volume` are not compared.
- Two atoms under different quantifiers:
  - `(∀ n, P n) → ∃ n, P n`: same name and same type, one variable for the reader. Not reported.
  - `(∀ n : ℕ, n = n) → ∀ n : ℤ, n = n`: the binders show the difference. Not reported.
  - `(∀ i, volume.IsAddHaarMeasure) → volume.IsAddHaarMeasure`: the formula does not show that it depends
    on `i`. Reported.
- Two routes to the same instance are not a difference, neither is a hypothesis repeated as conclusion.
- Two proofs, both printed as `⋯`, are not reported.
- The difference can be harmless: two ways to decide the same condition `p` in `if p then x else y`.
- Each comparison has a limit, `maxCompare`. Beyond it nothing is reported, and a warning on stderr names
  the declaration.

`fin` and `inf` of the tree:

- `Set.Finite` or `Set.Infinite` on a set written `{x | p x}`. Any other set stays an atom: `{a}.Finite`.
- `{(a, b, c) : ℕ × ℕ × ℕ | p}` is a `match` for Lean. It gives one binder per component when:
  - the pattern is a flat tuple of variables;
  - the condition does not use the whole tuple;
  - the condition with `(a, b, c)` in place of the element is the original one, by computation.
- Otherwise the formula stays an atom: `{((a, b), c) | p}`, several cases, `p@(a, b)`.
- A component written `_` is a binder without a name.
- A predicate that is not a `fun` gets a made-up name, as in `Exists p`.

`evt` and `frq` of the tree:

- `Filter.Eventually` and `Filter.Frequently`, whatever the notation: `∀ᵐ x ∂μ, p` is `evt` with the
  filter `ae μ`, `at` = `measure`.
- `at` is read on the term, never on the text. `atTop` prints the same for every type and every order.
- `top` needs a standard number type with no largest element, and its standard order: `instLENat`,
  `Int.instLEInt`, `Rat.instLE`, `Real.instLE`.
  - The order is not compared with the instance that Lean finds: the proof can declare one.
  - Compared by unfolding instances and reducible definitions, within the limits of `maxCompare`.
  - When in doubt, `other`.
- `near`, `within`, `above`, `below` and `except` need the usual topology when the type is a standard
  number type. On any other type, the topology is the one of the statement.
  - Usual: `instTopologicalSpaceNat`, `instTopologicalSpaceInt`, and those of `Rat.instMetricSpace`,
    `Real.metricSpace` and `Complex.instNormedField`. Compared as the order of `top`.
  - Otherwise `other`: with the discrete topology, `a` alone is close to `a`.
- `above`, `below` and `except`: the bound of the set and the point must be the same term.
  - `𝓝[Set.Ioi b] a` is `within`. So is `𝓝[>] a` for an order that is not the standard one of a number
    type.
  - `𝓝[≥] a` and `𝓝[≤] a` are `within`, with `Set.Ici a` and `Set.Iic a`.
- `set` names the order when it is not the standard one of a number type, for the eight intervals:
  `@Set.Icc ℝ i a b`.
- `measure` needs a `MeasureTheory.Measure`. `ae` of an outer measure is `other`.
- The text of an `other` filter names the order or the topology when it is the reason:
  `@Filter.atTop ℕ i`.
  The name of an instance that the source leaves without a name is written too: `inst`.
- `∃ᶠ` along any other filter than `atTop` and `cofinite` has no plain meaning and stays an atom, `∃ᵐ`
  included.
- One binder per node: `∀ᶠ x in f, ∀ᶠ y in f, p` is two nodes.
- A pattern stays in the condition: `match x with | (a, b) => p`.
- `=ᶠ[l]` and `≤ᶠ[l]` stay atoms.
- `unshown` compares each term of the body with its text: formulas, types of the binders, filters and
  their parts. One text is enough. It counts when:
  - the variable is in the term, outside its proofs;
  - its name is not in the text;
  - no entry of `hidden` about a constant of the text gives the variable;
  - no variable of the text has a type that depends on it: `‖v‖ ≤ 1` for `v : Fin n → ℝ` does not
    count. The type of `v` is a text of its own.
- `unshown` covers the variable of `evt` and `frq` only: not the one of `all` or `ex`, nor an argument of
  the statement.
- An entry of `hidden` stops `unshown` even when the reading cuts the list of these entries.
- On `abc`: 233 nodes in 197 trees. On the four small samples: none.

`hidden` of the tree:

- Read in the binder types, the atoms, the filters, the type of the result, and the body when it is
  printed.
- A body too long for the tree is printed in the `value` of a project declaration. It is not printed for an
  external leaf, and not read there.
- An argument is a candidate when it is a value: never a type, a family of types, an instance, a proof.
  A predicate and a proposition are values.
- Settled by the application itself: the argument is in the type of an explicit argument.
  - A proof printed as `⋯` settles nothing: `lowerCylinder ⋯ ⋯ ε f g` hides `a` and `b`.
  - The type of an instance settles nothing: in `[Working flavor]`, Lean finds `flavor` alone.
- Settled by the text around: the types are computed again with a hole for each hidden argument, and
  Lean fills the holes.
  - `Fin.castLE ⋯ i = j`: `j` gives the bound.
  - `⟨0, ⋯⟩` as the body of a definition: the type of the definition gives the condition.
  - An entry already written settles the next ones: `zeroVec = oneVec` has one entry for the length.
- Written although the types lead to another value: the reader would take the wrong one.
- Left out:
  - an entry whose constant is not in the text: `⟨1, ⋯⟩`, `⋯ ▸ x`, `↑I`;
  - the arguments of `T.rec`, `T.casesOn` and `T.noConfusion`;
  - a value with a variable bound inside the formula, when the text does not show that variable.
- `f` is the constant alone. The text can show the end of it: `⋯.choose` for `Exists.choose`.
- Two variables of one type are enough for an entry: with `p s : ℕ`, `wt p` hides `s`.
- On `abc`: 155 trees out of 17,615. On the four small samples together: 15 out of 4,263.

`ops` of the tree:

- Read at the same places as `hidden`, and in its values.
- Only what the text shows counts. `x : Fin (n - 1)` has `nat_sub`. A difference inside a proof, an
  instance, an implicit argument has not.
- The type is compared with the standard one, abbreviations unfolded. The instance is compared with the
  usual one of Lean.
- Also set for the functions behind the signs: `Nat.sub`, `Nat.div`, `Int.ediv`, `Int.tdiv`, `Int.fdiv`.
- Two numerals: not set when the result is the one of school arithmetic, `5 - 3` or `6 / 3`. Set for
  `1 / 2` in `ℕ`, which is 0.

Names in the tree:

- A name of the source changes only under a binder of the same name: `x`, then `x_1`.
- Lean sometimes keeps the name there, when the text under the binder does not need the hidden
  variable. The tree renames it: `∃ n, q n` under another `n` is `∃ n_1, q n_1`.
- `stmt` and the `value` of the declaration keep what Lean prints. `stmt` marks a name that the source
  cannot refer to with `✝`.
- A binder without a name in the source gets one when a printed text needs it. That name avoids the
  names written in its scope.

`set` and `value` of the tree:

- `set` covers `Set.ofPred p`, `setOf p` in older Mathlib versions, and `Finset.filter p Finset.univ`:
  Lean prints all of them as `{x : T | p x}`. The signature tells a `Finset` from a `Set`.
- `p` can be a predicate that is not a `fun`: `Set.ofPred Even` is `{x | Even x}`.
- A pattern stays in the predicate: `{(a, b) | a < b}` is `x` with the atom
  `match x with | (a, b) => a < b`.
- `{x ∈ s | p x}` is a `set` when it is a `Set`, a `value` when it is a `Finset`.
- `value` is applied to the arguments: `def f : Fin 2 → ℝ := ![0, 1]` has the binder `a` and the value
  `![0, 1] a`.
- `value` of the projection to a field of a structure is `self.2`: the position of the field.
- On one line, the line breaks and the indentation that separate blocks are lost:
  - the steps of a `do` are separated by `; `;
  - a `match` or a `do` inside an alternative of a `match`, or inside a step of a `do`, gets parentheses.

### Statement hash

- Computed on the kernel type, over names, literals and structure. No Lean hash function is used, so
  the value does not depend on the Lean version.
- Two statements written differently have different hashes, even when they are equivalent.

### Library twin

- External theorem with the same hash, then compared term by term. An equal hash is never enough.
- Looked for in every library compiled in the workspace:
  - first in the loaded modules;
  - then in the other `.olean` files of `LEAN_PATH`, which `lake env` sets.
- The other modules are read one by one, not loaded: Lean refuses to load two libraries that give one
  name to different things. `TauCeti` and `elliptic-curves` both define `WeierstrassCurve.formalW`.
- To compare a proof with one more library: add it to the workspace with `require`, compile it. No option.
- Outside Lean, Batteries and Mathlib, the name comes after its library: `TauCeti: Foo.bar`.
- Preference: public name, then Lean, Batteries or Mathlib, then not deprecated, then the shortest, then
  alphabetical order.
- A module that cannot be read is skipped, with a warning.
- Never a name that Lean made: `foo._proof_1`, and also `Prod.mk.injEq` or `foo.eq_def`, which have no
  source range.
- No statement is skipped: a trivial project lemma with a twin is worth folding too.

## Limits

- One Lean version per build. An `.olean` file is readable only by the version that wrote it.
  For a proof in another version: change `lean-toolchain`, rebuild, fix what changed in Lean's API.
  v4.33.1, v4.35.0 and v4.36.0: nothing to fix, `lake test` passes.
- The proof must be compiled first. The extractor does not read `.lean` files.
- The printed text is what Lean shows, not a source that always compiles again:
  - in `stmt` and in the `value` of the declaration, the type of a numeral is always hidden;
  - in the tree, it is shown in a text with numerals alone: `↑(1 : ℕ) = (1 : R)`;
  - it is also shown when all the variables and named values of the text are natural numbers:
    `(0 : ℚ) < (1 / 2 : ℚ) ^ n`. Not when a function of the text names the type: `0 < f n` for
    `f : ℕ → ℚ`;
  - it is hidden next to a variable or a named value of any other type: `1 • b = b` does not say where
    `1` lives. It is hidden in the `value` of a definition when the type of the definition names it;
  - a numeral without a type is therefore not always a natural number;
  - `↑x` does not say the type it converts to;
  - implicit arguments are hidden, proofs inside terms are `⋯`. `hidden` gives those that nothing in the
    text settles, for constants only: not for a variable of the statement applied to arguments.
  - an instance other than the usual one is hidden too: the body of `NullMeasurableSet s μ` prints as
    `MeasurableSet s`, and `a ≤ b` for a reversed order prints as `a ≤ b`. `alike` tells only when two
    formulas of one statement look the same;
  - the filter of `evt` is the exception: on a standard number type, its text names an unusual order or
    topology. Nothing tells it:
    - in an atom: `∃ᶠ n in atTop, p` for a reversed order prints as for the usual one;
    - on another type, an abbreviation of a number type included: with the discrete topology on
      `abbrev R := ℝ`, "close to `a`" means `a` alone;
    - when two topologies of one type serve at two points: `𝓝 a` and `𝓝 b` do not look alike;
    - on `ℝᵒᵈ`, where "greater" is the reversed order. The type of the variable shows it.
- Some operations have a conventional value where school arithmetic has none, or another one. `ops` tells
  about `ℕ` and `ℤ` only. Nothing tells about:
  - division by zero: `a / 0 = 0` in `ℝ`, `ℚ`, `ℂ`, and in `ℕ` and `ℤ` too;
  - functions outside their domain: `√x = 0` for `x < 0`, `Real.log 0 = 0`, `Real.log x = Real.log |x|`;
  - subtraction on other types without negative elements, which stops at 0: `ℝ≥0`, `ℝ≥0∞`, `σ →₀ ℕ`. On
    `ℕ+` it stops at 1;
  - `n.pred` and `Int.bdiv`.
- `∃!`, set-builders, `Set.Finite`, `Set.Infinite`, `Set.Ioi`, `Set.Iio`, `Filter.Eventually`,
  `Filter.Frequently`, `Filter.atTop`, `Filter.cofinite`, `nhds`, `nhdsWithin`, `MeasureTheory.ae` and
  `MeasureTheory.Measure` are recognised by name. A proof without Mathlib that gives one of these names to
  something else is read wrong.
- The body of an `irreducible_def` prints as `wrapped✝.1 …`: Lean moves it to a private constant.
- The fields of a structure are in the `stmt` of its constructor `mk`.
- A variable named like an active notation prints quoted: `«φ»` in the namespace `Nat`.
- `value` can mention `inst✝` for an instance that `stmt` shows without a name.
- A root must be a declaration of the project.
- Twins in the libraries that are not loaded:
  - the constants of two statements are compared by name: a library that redefines a name of Mathlib
    without loading the one of Mathlib gives a wrong twin;
  - a deprecated theorem is not told apart;
  - nothing tells whether the proof there rests on `sorry`.
- `local notation` of a source file is unknown here: the text shows the term behind it.
- Dependencies are those of the kernel term. Tactics and `simp` calls leave no trace of their own.
- A body longer than 50,000 printed subterms or 200,000 characters is left out, with a warning.

## Licence

- Apache-2.0, as the rest of foldout.
- The walk is adapted from the extractor of the Riemann Proof Atlas, MIT: see `LICENSE-ATLAS`.
