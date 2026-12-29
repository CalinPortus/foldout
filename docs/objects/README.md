# Object sheets

An object sheet explains one definition of a proof in plain words: what it is, its rules, what is proved about it, what it serves.

| Sheet | Proof |
|---|---|
| [`Layout` and `Price`](layout-and-price.md) | abc, OpenAI |

## What is automatic

| Part | Made by |
|---|---|
| the definition, its rules, its vocabulary | the atlas, with the requests below |
| the theorems about the object, their size, the steps that serve only them | the atlas |
| "obvious" or "less obvious" | the person or the AI that reads the statements |
| the plain words, the image | the same |

- Select a definition in the viewer, then "Export object…": one Markdown file with the automatic part.
  - It holds the material of requests 1 to 5 and 7 below, the reading of the definition, and the terms it rests on.
  - The definitions of the other objects are not in it: export them too.
  - 90 KB for `Layout`, 600 KB for the largest object of the Beal sample: too long for some AIs.
  - It does not sort the theorems and does not explain them. It is not a sheet yet.
  - Read it, or give it to an AI with this page.
- The button "Copy entry" gives one step only.
- About two minutes for an AI agent, with a review to add. By hand: count the theorems first, 93 to read for `Layout`.

## Make one

Needed: an atlas (`.db`) that holds the source text. For the requests, a tool that reads SQLite: `sqlite3`, DB Browser for SQLite, or Python.

1. Pick the object: tab "Definitions" of the viewer, the most used first.
2. Export it. Or run the requests below. Replace `OBJECT` with the full name, for example `OAI.NumberTheory.Transcendence.Tensor.Layout`.
3. Read the text of the author on the file, request 2. It is often the best explanation. Lean does not check it.
4. Read the definition. Write each rule in one sentence.
5. Read every theorem of request 4. Sort it:
   - rule: a condition written in the definition itself. The atlas lists it as a theorem, but it is required, not proved;
   - obvious: true by unfolding the definitions, or a direct use of a result already in the sheet;
   - less obvious: the proof needs an idea that the statement does not show. Write the idea.
6. Look at the definitions of request 3 too: some carry a proof, and so an idea.
7. Put each theorem in one group. Check it with the script below.
8. Find the main results with requests 6 and 7. For each: what it says, and what it does not say.
   - Look for a theorem that says such an object exists. It does not always name the object in its statement: follow the links, request 9.
9. Compare each sentence with its Lean statement. Have someone else, or another AI, do it again.
10. Search the paper of the authors, when there is one. Say where the object comes from, what the paper confirms and what the sheet missed.

- The size of a proof does not tell whether a theorem is obvious: use it to choose what to read first.
- The limit between obvious and less obvious is a judgement. Two readers do not get the same numbers.
- Follow the order of the finished sheet above: what it is, rules, vocabulary, obvious, less obvious, what it serves, numbers, reliability.

### 1. The definition and its numbers

`serves`: the steps that rest on it, directly or not. `own_steps`: the steps that serve only it.

```sql
SELECT d.display, d.kind, d.source, m.downstream_count AS serves, m.dom_size AS own_steps
FROM decl d JOIN metric m ON m.decl_id = d.id
WHERE d.display = 'OBJECT';
```

### 2. The text of the author on its file

```sql
SELECT f.doc FROM decl d JOIN module f ON f.name = d.module WHERE d.display = 'OBJECT';
```

### 3. The vocabulary: definitions stored under its name

Leave out `casesOn`, made by Lean. The parts of a structure come with the definitions built on it: compare with request 1.

```sql
SELECT d.display, d.doc, d.source, m.downstream_count AS serves
FROM decl d JOIN metric m ON m.decl_id = d.id
WHERE d.display LIKE 'OBJECT.%' AND d.kind = 'def'
ORDER BY serves DESC;
```

### 4. The theorems stored under its name

`statement_pp` holds the whole statement. `source` can leave out conditions written earlier in the file.

```sql
SELECT d.module, d.display, d.end_line - d.line + 1 AS lines, d.statement_pp, d.source
FROM decl d
WHERE d.display LIKE 'OBJECT.%' AND d.kind = 'theorem'
ORDER BY d.module, d.line;
```

### 5. Every theorem whose statement names it, by file

```sql
SELECT t.module, count(*) AS theorems, sum(count(*)) OVER () AS total
FROM decl o
JOIN dep x ON x.dst_id = o.id AND x.in_statement = 1
JOIN decl t ON t.id = x.src_id
WHERE o.display = 'OBJECT' AND t.kind = 'theorem' AND t.external = 0
GROUP BY t.module ORDER BY theorems DESC;
```

### 6. The theorems about it that carry the most steps

It mixes main results and technical ones: read the statements.

```sql
SELECT t.display, m.dom_size AS own_steps, t.statement_pp, t.doc
FROM decl o
JOIN dep x ON x.dst_id = o.id AND x.in_statement = 1
JOIN decl t ON t.id = x.src_id
JOIN metric m ON m.decl_id = t.id
WHERE o.display = 'OBJECT' AND t.kind = 'theorem'
ORDER BY own_steps DESC LIMIT 30;
```

### 7. Who uses it, outside its own name

For an object whose theorems carry few steps: request 6 then shows nothing useful.

```sql
SELECT t.display, t.kind, count(*) AS links, m.dom_size AS own_steps
FROM decl o
JOIN dep x ON x.dst_id = o.id
JOIN decl t ON t.id = x.src_id
JOIN metric m ON m.decl_id = t.id
WHERE (o.display = 'OBJECT' OR o.display LIKE 'OBJECT.%') AND t.display NOT LIKE 'OBJECT%'
GROUP BY t.id ORDER BY own_steps DESC, links DESC LIMIT 30;
```

### 8. An unknown word

```sql
SELECT display, kind, doc, source FROM decl WHERE display LIKE '%.WORD' AND external = 0;
```

### 9. What a step rests on

```sql
SELECT d.display, d.kind, m.dom_size AS own_steps
FROM decl s
JOIN dep x ON x.src_id = s.id
JOIN decl d ON d.id = x.dst_id
JOIN metric m ON m.decl_id = d.id
WHERE s.display = 'STEP' ORDER BY own_steps DESC;
```

All the tables: [File formats](../format.md).

### Check that no theorem is missing

Names are written in `code` in the sheet, without the name of the object.

```python
import re, sqlite3, sys
atlas, sheet, name = sys.argv[1:]
db = sqlite3.connect(f"file:{atlas}?mode=ro", uri=True)
rows = db.execute("SELECT display FROM decl WHERE kind = 'theorem' AND display LIKE ? || '.%'", (name,))
theorems = {row[0][len(name) + 1:] for row in rows}
last = name.rsplit(".", 1)[-1] + "."
text = re.sub(r"^```.*?^```", "", open(sheet).read(), flags=re.S | re.M)
written = {word.removeprefix(last) for word in re.findall(r"`([^`\n]+)`", text)}
print(len(theorems), "theorems, missing:", sorted(t for t in theorems if t.removeprefix(last) not in written))
```

## Tried without the context

On 2026-12-28, four AI agents (Claude) that had not taken part in the first sheet. Each was asked to use its own folder only.

| Given | Object | Result |
|---|---|---|
| this guide and the atlas | `Layout`, abc | same rules; 78 obvious and 15 less obvious, against 70 and 20 (plus 3 rules) in the sheet above |
| this guide and the atlas | `Premodule`, abc short edition | a full sheet: 7 rules, 20 obvious, 5 less obvious |
| the exported file only | `Layout`, abc | same rules; 72 obvious and 18 less obvious; it found that the existence of the price carries most of the proof |
| names, sizes and links only: no statement, no comment | `Layout`, abc | the object and its rules, most of the ideas; it marked as guesses the exact conditions and the link with the price |

- The guide was corrected after the remarks of the first two: they used an earlier version. The new one was not tried again.
- The exported file was corrected after its try: conditions of inner structures now go with the rules.
- For `Layout`, the first agent missed the main point on the price: that proving it exists takes most of the proof. Steps 8 and 9 come from there. Step 10 was added on 2026-12-29.
- The names of this proof are clear (`glue`, `separate`). With names without meaning, the third test would not work as well.
- These sheets were not compared sentence by sentence with the Lean code.
- No person without help has tried it.
