# foldout: how it works

From a Lean proof to a sheet on the screen.

## In one picture

```mermaid
flowchart LR
    subgraph once["Once per proof: Lean, Linux"]
        L[Lean files] -->|lake build| O[(.olean<br/>checked proof)]
        O -->|foldout-extract| G[(graph.jsonl.gz)]
    end
    subgraph import["Seconds: Rust"]
        G -->|foldout import| D[(atlas.db<br/>SQLite)]
    end
    subgraph read["Any time: no Lean, no network"]
        D -->|SQL, read only| V[foldout-viewer]
        D -->|SQL, read only| C[foldout stats, show]
    end
```

| Step | Input | Output | Who does it |
|---|---|---|---|
| Compile | Lean source | `.olean` files | Lean |
| Extract | `.olean` files | `graph.jsonl.gz` | `extractor/`, in Lean |
| Import | `graph.jsonl.gz` | `atlas.db` | `crates/foldout-core`, in Rust |
| Request | `atlas.db` | sheet, list or graph | `crates/foldout-viewer`, `crates/foldout-cli` |

## Why compile

- The source text does not name everything a proof uses.
- `simp` means "simplify": Lean finds the theorems by itself.
- Lean writes the theorems it used in the compiled proof. The extractor reads them there.
- Compile once per proof. Files shared with a proof already compiled are not compiled again.

## Measured

One workstation: 16 threads, 15 GB of memory, other programs at work.

| | abc | Beal | Extended Riemann |
|---|---|---|---|
| Lean files, imports of the project included | 508 | 924 | 1,081 |
| Lines of Lean | 104,687 | 176,317 | 199,706 |
| Compile | 255 s | 786 s after abc | 3,201 s after abc and Beal |
| Extract, elapsed | 388 s | 993 s | 895 s |
| `graph.jsonl.gz` | 4.7 MB | 8.7 MB | 8.4 MB |
| Import | 1.8 s | 5.5 s | 4.9 s |
| `atlas.db` | 50 MB | 98 MB | 88 MB |
| Steps shown | 9,833 | 19,805 | 16,465 |

- Each proof is OpenAI's, from `openai/math`.
- Compile times leave out Mathlib.
- Threads for the compilation: 8 for abc, 6 for the two others.
- Extended Riemann: root `riemannHypothesis`. Sample `riemann`.

Two proofs of [`lsernau/abc-lean`](https://github.com/lsernau/abc-lean), Lean v4.36.0. Samples `abc-short` and `riemann-short`.

| | abc | Riemann |
|---|---|---|
| Lean files, imports of the project included | 597 | 542 |
| Lines of Lean | 130,663 | 118,406 |
| Steps shown | 7,848 | 6,748 |
| Files with an explanation at the top, among those used | 455 | 407 |

## Import, stage by stage

```mermaid
flowchart LR
    A[jsonl<br/>read] --> B[fold<br/>merge the helpers<br/>of the compiler]
    B --> C[metrics<br/>weight of each step]
    C --> D[translate<br/>French and English<br/>readings]
    D --> E[write<br/>SQLite]
    S[Lean source<br/>optional] --> E
```

- Folding: Lean makes thousands of small helpers. Each one joins the step that uses it.
- Metrics: see "The number that matters".
- Readings: fixed rules, no AI, no network.

## The database

```mermaid
erDiagram
    decl ||--o{ dep : "src_id uses"
    decl ||--o{ dep : "dst_id is used"
    decl ||--o| metric : "weighs"
    decl ||--o{ summary : "reads as"
    decl {
        int id
        text name
        text kind
        int external
        text statement_pp
        text statement_json
        text source
        text library_twin
    }
    dep {
        int src_id
        int dst_id
        int in_statement
    }
    metric {
        int decl_id
        int idom
        int dom_size
        int used_by
        int downstream_count
        int upstream_count
    }
    summary {
        int decl_id
        text lang
        text text
        text origin
    }
    module {
        text name
        text doc
    }
    meta {
        text key
        text value
    }
```

| Table | One row is |
|---|---|
| `decl` | a theorem or a definition, of the proof or of a library |
| `dep` | a link: this one uses that one |
| `metric` | the weight of a step of the proof |
| `summary` | the reading of a statement in one language |
| `module` | the explanation at the top of a file, when there is one |
| `meta` | a fact about the file: title, roots, Lean version |

- Full schema: `crates/foldout-core/schema.sql`.
- Meaning of each column: [`format.md`](format.md).

## The number that matters

`dom_size` counts the steps that serve one step only.

```mermaid
flowchart TD
    R[main theorem] --> A[A]
    R --> B[B]
    A --> A1[a1]
    A --> A2[a2]
    A1 --> A3[a3]
    A --> S[shared]
    B --> S
```

- `dom_size` of A is 3: remove A, and a1, a2 and a3 serve nothing.
- `shared` does not count for A: B needs it too.
- Sort by `dom_size`: the main parts of the proof come first.

## A request

```mermaid
sequenceDiagram
    actor Reader
    participant V as foldout-viewer
    participant D as atlas.db
    Reader->>V: open a proof
    V->>D: check the tables and the format version
    V->>D: roots, title, counts
    D-->>V: main theorem
    Reader->>V: click a step
    V->>D: statement, reading, weight
    V->>D: what it uses, what uses it
    D-->>V: rows
    V-->>Reader: sheet
    Reader->>V: click +
    V->>D: steps it uses, heaviest first
    D-->>V: rows
    V-->>Reader: next column of the graph
```

- The viewer opens the file read only.
- It reads a sheet when the reader asks for it, through indexes.

### Ask the database yourself

Any SQLite tool opens an atlas.

The main parts of the proof:

```sql
SELECT d.display, m.dom_size
FROM metric m JOIN decl d ON d.id = m.decl_id
WHERE d.kind = 'theorem'
ORDER BY m.dom_size DESC LIMIT 20;
```

What a step rests on, heaviest first:

```sql
SELECT d.display, m.dom_size
FROM dep p
JOIN decl d ON d.id = p.dst_id
JOIN metric m ON m.decl_id = d.id
WHERE p.src_id = (SELECT id FROM decl WHERE display = 'OAI.NumberTheory.ABC.abc')
ORDER BY m.dom_size DESC;
```

What two proofs share, from `beal.db`:

```sql
ATTACH 'abc.db' AS abc;
SELECT count(*)
FROM main.decl b JOIN abc.decl a USING (name)
WHERE b.external = 0 AND a.external = 0;
```

- Result: 7,185 steps. 73 % of the abc proof serves again in Beal's.
- Same request from the extended Riemann proof: 7,165 steps.

## Code map

| Folder | Role |
|---|---|
| `extractor/` | walks the compiled proof, prints statements, looks for library twins |
| `crates/foldout-core/src/fold.rs` | merges the helpers |
| `crates/foldout-core/src/metrics.rs` | weights |
| `crates/foldout-core/src/translate/` | readings |
| `crates/foldout-core/src/write.rs` | writes the atlas |
| `crates/foldout-viewer/src/store.rs` | every SQL request of the viewer |
| `crates/foldout-viewer/src/tactics.rs` | the steps of a proof in sentences, from its source text |
| `crates/foldout-viewer/src/sheet.rs` | content of a sheet, for the screen and for the copy |
| `crates/foldout-viewer/src/ui/` | panels, graph, search |
| `crates/foldout-cli/` | `foldout import`, `stats`, `show` |

## What foldout does not tell

- Whether the statement means what its title says: read the statement.
- Why a step is true: the sheets hold statements and links, the argument is in the source.
- Where an idea comes from: see [the blind tests](research/blind-tests.md).
