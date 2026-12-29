# Changelog

- One section per version, the latest first.
- The section of a version becomes the text of its GitHub release.
- Write a line here with each change that a person using foldout can see.

## Unreleased

- Fixed: a proof with millions of links took more than 40 seconds to open. A proof of 43,687 steps and 3.7 million links now opens in about 10 seconds.

## 0.2.0

A proof is now read step by step, and a map shows its shape.

### Read a proof

- Proof, step by step: one sentence for each step that the author wrote (`obtain`, `use`, `rw` and about a hundred others), with links to the steps it names. The copy has it too.
- A proof field by field (`where`) is read too: one part for each thing to prove.
- Follow the references: when a proof is one line that names another step, show the proof of that step in place. An option, three proofs at most. The full copy does it too.
- Search in the comments of the steps and in the explanations at the top of the files: two more lists in the search window, with the words found brought out.
- Tooltips written for foldout, in English and in French, on nearly a hundred signs, those of the language included (`→`, `∀`, `↦`).
- Map beside a large graph: its shape, the part on screen, the steps used the most and the theorems that gather the most steps. Click or drag to move.
- Lemmas told apart from theorems, when the author wrote `lemma`: in the graph, the sheets, the lists and the copies.
- Backbone tab: a box to leave out the lemmas.
- Selecting a step brings out all that it rests on and all that rests on it, on the map too.
- The mark of a step grows with the number of steps that use it.
- The first link to a step is thicker when the step brings many steps of its own.
- The tooltip of a step tells how many steps use it.
- Fixed: a statement grouped in a Lean class was named without the notions it rests on.
- Fixed: a step used by hundreds of others took hundreds of megabytes of memory in a large graph.

### Known limits

- The reading of a proof tells what the author does, not what is left to prove after each step.
- A step that no rule knows stays in Lean: 1,294 of 212,837 lines in the five large samples.
- The comments and the explanations are in the language of the authors, most often English. Lean does not check them.
- The viewer is built for Windows 64-bit only.

## 0.1.0

First public version, proof of concept.

### Read a proof

- Open a proof step by step, from its main theorem, or unfold it all at once.
- Backbone tab: the theorems alone, the largest parts first, with filters.
- Sheet of a step: statement put into words, Lean statement, comment of the author, source text.
- Explanation at the top of each file, when the author wrote one.
- Tooltips on the signs and the names, taken from the comments of the libraries.
- Mathlib steps told apart from the steps of the proof.
- Search by name.

### Take it elsewhere

- Copy entry: one step as Markdown, with a choice of sections and detail.
- Export object: a definition, its rules, its theorems and where it is used, in one Markdown file.

### Samples

- Nine proofs, among them abc, Beal and Riemann.

### Make your own

- `foldout-extract` and `foldout import`: from a compiled Lean proof to a file the viewer opens.

### Known limits

- The wording of a statement follows fixed rules: the Lean statement is the reference.
- The steps inside a proof are not put into words: only its Lean text is shown.
- The viewer is built for Windows 64-bit only.
