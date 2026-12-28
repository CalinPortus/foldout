# foldout formats

Two formats, in this order:

1. `graph.jsonl`: written by the Lean extractor, read by `foldout import`.
2. `atlas.db`: written by `foldout import`, read by the viewer.

## 1. graph.jsonl

- UTF-8, one JSON object per line. `.gz` accepted.
- Superset of the Riemann Proof Atlas format (`data/depgraph.jsonl.gz`).
- An Atlas file has no header and no optional key. The importer accepts it.
- Optional keys are omitted when empty, never `null`.
- Ignore unknown keys.

### Header, first line, optional

| Key | Type | Content |
|---|---|---|
| `foldout` | int | format version, `1` |
| `lean` | string | Lean version |
| `imports` | string[] | modules loaded |
| `project` | string[] | module prefixes that belong to the proof |
| `roots` | string[] | raw names of the main theorems |
| `axioms` | object | root name → axiom names used, sorted |

- Without a header, pass the roots with `foldout import --root`.
- The order of the declaration lines means nothing.

### Declaration line

| Key | Type | Content |
|---|---|---|
| `n` | string | raw Lean name |
| `m` | string | module where the declaration is made |
| `k` | string | `theorem` `def` `inductive` `ctor` `recursor` `opaque` `axiom` `quot` |
| `ext` | bool | present and `true` on external leaves |
| `line` `end_line` | int | source range, 1-based, `0` when unknown |
| `aux` | bool | compiler-generated name: `Name.isInternalDetail` on the name without its private prefix |
| `refs` | string[] | constants used by the type or the value, itself excluded. Added: the constructors of an inductive type, the types of the family of a recursor |
| `srefs` | string[] | subset of `refs`: constants used by the type |
| `tag` | string | `instance` `class` `structure` `abbrev` |
| `stmt` | string | printed signature |
| `value` | string | printed body of a definition, not of a theorem |
| `doc` | string | docstring |
| `hash` | string | statement hash, 16 hex digits |
| `twin` | string | external theorem with the same statement: `Nat.add_comm`, or `TauCeti: Foo.bar` |
| `tree` | object | statement tree, below |

- `refs` is absent on external leaves.
- `twin` is set on project theorems only, and never names a compiler-generated declaration.
- `twin` starts with the library and `: ` when the theorem is outside Lean, Batteries and Mathlib. The library is the first component of the module.
- The owner of an `aux` declaration has its own line when it exists in the environment, external owners included.
- `tag` = `class` only when the class is a structure. A class with several constructors has no tag.
- `value` of a recursive definition shows the definition as written.
- `tag`, `stmt`, `value`, `doc`, `hash`, `twin` and `tree` are never set on `aux` declarations.

### Statement hash

- 64 bits, structural, computed over the kernel type.
- Ignores binder names, binder kinds and metadata.
- Universe parameters count by position, not by name.
- Lean's own `Expr.hash` has 32 bits: too short for Mathlib, do not use it.

### Statement tree

```json
{"binders": [Binder], "concl": Node, "body": Node, "set": {"b": Binder, "a": Node}, "value": "...", "num": "real", "alike": ["..."],
 "hidden": [{"f": "HostDiagonal", "n": "flavor", "v": "Flavor.dyadic"}], "ops": ["nat_sub"],
 "signs": {" = ": "Eq", "‖": "Norm.norm", " | ": null}}
```

- `binders`: the leading `∀` of the type, or the arguments of a definition.
- At most one of these keys is present:
  - `concl`: the conclusion of a statement. Absent on definitions and on data constructors.
  - `body`: the body of a definition whose result is a proposition.
  - `set`: the body of a definition written `{x : T | p x}`.
  - `value`: the printed body of any other definition, on one line, with the names of the tree. Absent above 200 characters.
- `num`: standard number type of the result of a definition, same values as in a binder.
  - It holds once every argument is given.
  - Set on definitions only: a constructor such as `Nat.succ` has none.
- `alike`: printed formulas that stand for different terms in this statement, because Lean hides what tells them apart.
  - Compared: two atoms with the same text, two filters with the same text on the same printed type, and the two sides of a relation.
  - Two terms are different when they are not equal by unfolding instances and reducible definitions.
  - For two sides of a relation that look the same, the entry is the text of one side: `𝓝 a` for `𝓝 a ≤ 𝓝 a`.
  - Left out: formulas whose variables visibly have different types.
  - Left out: relations with more than two explicit arguments, and `value`.
  - An entry says that Lean hides a difference. It does not say that the meaning differs.
- `hidden`: implicit arguments that change the meaning and that the printed text does not show.
  - `f`: the constant as printed. `n`: name of the argument. `v`: its value, printed.
  - Kept: arguments of class `obj` or `fn` that neither the explicit arguments, their types, nor the shown text settle.
  - Left out: `v` is a variable of the statement, and the only one of its type in scope.
  - Each triple once. It does not tell the place: `f` can have another value elsewhere in the same text.
  - Lean can print the end of `f` only: `⋯.choose` for `Exists.choose`.
- `ops`: operations of the statement, or of the printed body, whose result is not the one of school arithmetic.
  - Printed body: the `value` of the tree or the `value` of the line.
  - Between two literals, only when the result differs: `1 / 2`, not `6 / 3`.
  - `nat_sub`: subtraction on the standard `Nat`, which stops at 0.
  - `nat_div` `int_div`: division on the standard `Nat` or `Int`, which gives the whole quotient.
  - Any other type, division by zero included, is a limit and is not reported.
- `signs`: signs of `stmt`, of `value` and of the texts of the tree, and the constant that each one stands for.
  - Absent when there is no sign.
  - A sign: the text of a notation between its arguments, without the parentheses around the term.
  - Each run of blanks in a sign is one space, and matches any run of blanks in the texts.
  - `null`: several constants in these texts, or a piece of text that holds a sign and is not one.
  - `null` too: a name that stands for a constant and for a variable, such as `C` in `(C : ∀ a, p (C a))`.
  - Read a text from left to right and take the longest key at each point.
  - A key that starts or ends with a letter does not match inside a word. A letter is a character that Lean accepts in a name: not the `ˣ` of `Mˣ`. The key read just before is not a part of the word: `ℝ` matches after `⟫_`.
  - After the variable that a notation or `∀` declares, a relation keeps its usual meaning: `∈` in `∑ x ∈ s, f x`. Any other text there is left out.
  - Left out: digits, punctuation, and the names that the text writes in the usual way. A name in an unusual form can be a key: `_root_.id`.
  - The constant can be missing from the file: what only library declarations use has no line.
- The steps of a `do` block are separated by `; `.
- The fields of a structure are the binders of its constructor, after those of the structure itself.

Binder:

| Key | Type | Content |
|---|---|---|
| `n` | string | name as written, renamed only when it would hide a name visible at that point. Absent when anonymous |
| `ty` | string | printed type |
| `bi` | string | `explicit` `implicit` `strict` `inst` |
| `cls` | string | `prop`: hypothesis, propositional type classes included. `sort`: the variable is a type. `fn`: function. `inst`: type class. `obj`: anything else |
| `num` | string | `nat` `int` `rat` `real` `complex`: the type is exactly the standard `Nat`, `Int`, `Rat`, `Real` or `Complex`. Absent otherwise |
| `p` | Node | tree of the type, `cls` = `prop` only |

Node, selected by `t`:

| `t` | Keys | Meaning |
|---|---|---|
| `atom` | `s` | printed Lean, no logical connective at its head |
| `and` `or` | `a`: Node[2+] | flattened |
| `not` | `a`: Node[1] | |
| `iff` | `a`: Node[2] | |
| `imp` | `a`: Node[2] | hypothesis, then conclusion |
| `all` `ex` `exu` | `b`: Binder[1+], `a`: Node[1] | `∀`, `∃`, `∃!` |
| `fin` `inf` | `b`: Binder[1+], `a`: Node[1] | `{b \| a}.Finite`, `{b \| a}.Infinite`. Several binders: the set holds the tuples `(b1, b2, …)` |
| `evt` `frq` | `at`, `s`, `pt`, `set`, `mu`, `unshown`, `b`: Binder[1], `a`: Node[1] | `∀ᶠ b in s, a`, `∃ᶠ b in s, a` |

- `s` of `evt` and `frq`: the printed filter, always present. The variable `b` is not visible there.
  - It names the order or the topology when `at` is `other` because of it: `@Filter.atTop ℕ i`, not `Filter.atTop`.
- `at` of `evt` and `frq`: what the filter means for the reader. Each value has its own keys, printed parts of the filter.

| `at` | Keys | Filter | Meaning of `∀ᶠ` |
|---|---|---|---|
| `top` | | `Filter.atTop` on the standard `Nat`, `Int`, `Rat` or `Real`, with the standard order | for every number that is large enough |
| `cofinite` | | `Filter.cofinite` | for every element, except possibly finitely many |
| `near` | `pt` | `𝓝 pt` | for every element close enough to `pt`, `pt` included |
| `within` | `pt`, `set` | `𝓝[set] pt` | same, among the elements of `set`. `pt` is included when it is in `set` |
| `above` | `pt` | `𝓝[>] pt` | same, among the elements strictly greater than `pt` |
| `below` | `pt` | `𝓝[<] pt` | same, among the elements strictly less than `pt` |
| `except` | `pt` | `𝓝[≠] pt` | same, among the elements different from `pt` |
| `measure` | `mu` | `MeasureTheory.ae mu`, `mu` a measure: `∀ᵐ b ∂mu, a` | for almost every element, in the sense of the measure `mu` |
| `other` | | any other filter | none: `s` alone tells |

- `∃ᶠ` with `top`: beyond any given bound, there is one. With `cofinite`: there are infinitely many.
- The extractor writes `frq` with `top` and `cofinite` only. `∃ᶠ` along any other filter stays an atom. So does `∃ᵐ b ∂mu, a`.
- Read an unknown value of `at` as `other`.
- A filter whose text is in `alike` is `other`: the words of the other values would hide that its text appears twice. `top` and `cofinite` stay.
- `unshown` of `evt` and `frq`: `true` when at least one text of `a` depends on `b` and nothing tells it. Absent otherwise.
  - `∀ᶠ p in atTop, ∀ [Fact p.Prime], (a : ZMod p) ≠ b` prints `↑a ≠ ↑b`.
  - Texts of `a`: its formulas, the types of its binders, its filters.
  - Told by the text itself, by an entry of `hidden` about this text, or by the type of a variable of this text.
  - A text that depends on `b` in its proofs only does not count.
- `x ≠ y` and `x ∉ s` stay atoms.
- A statement behind a `have` stays an atom: `have a := 2; ∀ᶠ n in atTop, a < n`.
- `∀ x ∈ s, P` is `all x` over `imp [x ∈ s, P]`.
- `∃ x ∈ s, P` is `ex x` over `and [x ∈ s, P]`.
- A dependent hypothesis inside `all` is a binder with `cls` = `prop`.
- An unknown `t` stops `foldout import`: the error names the declaration and the type, no atlas is written.
  - The programs built before `evt` and `frq` refuse a file that holds them.
  - The programs built before `pt`, `set`, `mu` and `unshown` ignore these keys: they read `s`, as for `other`.
  - An older viewer opens a new `atlas.db`: the readings in it are already made.
- The words "natural number", "real number" and the like come from `num`, never from the printed type: a proof can define its own `Real`.

## 2. atlas.db

- SQLite. Schema: `crates/foldout-core/schema.sql`.
- Written once by the importer, then opened read-only.

### meta keys

| Key | Content |
|---|---|
| `format_version` | `1` |
| `title` | name shown by the viewer |
| `title.<lang>` | title in another language, optional |
| `about` `about.<lang>` | what the proof shows, one or two plain sentences given at import, never derived from the graph, optional |
| `lean_version` | from the header |
| `roots` | JSON array of raw names |
| `project` | JSON array of module prefixes |
| `source_url` `source_license` | origin of the proof, when given |
| `foldout_version` | importer version |

### Folding

- An `aux` declaration is merged into the declaration that owns it.
- So is a declaration named `eq_def`, `eq_unfold` or `congr_simp`, `aux` or not.
- Its references become references of the owner.
- A reference made by a helper is never `in_statement`.
- A reference to a helper, made by a statement, is `in_statement` for the owner of the helper.
- A shared helper of the project belongs to each declaration that uses it, not to its owner alone:
  - Names: `_proof_N`, `match_N`, `_sparseCasesOn_N`, and what follows them: `match_1.splitter`.
  - Lean makes it once in a file, under the name of the first declaration that needs it. Example: `H := √2` makes `H._proof_1`, "2 is at least 2", and every later 2 of the file uses it.
  - Its references become references of each user, never `in_statement`.
  - Its user does not depend on its owner.
  - Limit: a definition that a proof unfolds, as in `dsimp [f]`, can leave no trace in the finished proof. The atlas then has no direct link to `f`. In abc, about 60 of the 900 definitions unfolded by name are in this case. The proof still rests on `f` through another step.
  - A declaration that serves the roots by a shared helper alone is left out, with what only it uses.
  - Exception: the owner has no line of its own. Its users then point to it.
- An external owner without a line of its own has an empty module, unless the helper was made with it (`_proof_N`, `match_N`, `_autoParam`).
- Resolution order for `_private.M.0.foo._proof_1`:
  1. strip the internal suffixes: `_private.M.0.foo`;
  2. keep it if it is a declaration;
  3. else use `foo` if it is a declaration;
  4. else, in a file with a header, the helper stays under its own name: its owner does not exist;
  5. else keep the stripped name.
- Self references are dropped.

### Source text

- `line` and `end_line` are those of the graph.
- `source` is the text of the whole type for:
  - a constructor;
  - a field whose lines hold only the header of the structure, or stop at `:=` or `by`;
  - a helper with an ordinary name made from a constructor, such as `mk.noConfusion`.
- `source` of any other field goes on while the next line is indented deeper than its first line, inside the type.
- `source` is absent when the lines hold only an attribute: the declaration was generated from another one.

### Text of a file

- Table `module`: one row for each file of the proof that starts with a text of the author. `name` is `decl.module`, `doc` is Markdown.
- `doc` holds the `/-! … -/` comments that come before the first declaration, a blank line between two of them.
- Read on past other comments, `module`, `prelude`, imports, and a line that opens a section without a name.
- After a `namespace`, a `universe`, an `open` or a `set_option`, a comment can be about a part: keep it only when it starts with a title of the first level, `# `.
- A comment made of titles alone is left out.
- Read with `--src` only.
- The programs show it apart, with a warning: Lean does not check it.
- An atlas made before this table has none. The programs open it all the same.

### Twins

- `library_twin` is the `twin` of the graph, library included.
- `library_twin` empty and `statement_hash` present: compared with the libraries, no twin.
- No `statement_hash` on any project declaration: never compared.

### Metrics

- Computed on project declarations only.
- Edge direction: a declaration points to what it uses.
- A virtual root points to every root theorem.
- `a` dominates `b` when every path from the virtual root to `b` goes through `a`.
- `dom_size` counts the part of the proof that exists only to serve this declaration.
- `betweenness` is normalised.

### Default order

- Everywhere a list of dependencies is shown:
  1. project before external;
  2. `dom_size` descending;
  3. `downstream_count` descending;
  4. `display` ascending.
- Between external declarations, which have no metric:
  1. those of the statement before the others;
  2. instances last;
  3. `display` ascending.

### summary.text markup

- Plain text.
- Lean fragments between backticks. No backtick occurs inside a fragment.
- One idea per line, separated by `\n`.
- A line starting with `- ` is a list item. Two leading spaces per nesting level.
