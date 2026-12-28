-- foldout atlas.db, format version 1. Reference: docs/format.md.
CREATE TABLE meta (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
) WITHOUT ROWID;

CREATE TABLE decl (
  id             INTEGER PRIMARY KEY,
  name           TEXT    NOT NULL UNIQUE,  -- raw Lean name, private prefix included
  display        TEXT    NOT NULL,         -- name without the private prefix
  kind           TEXT    NOT NULL,         -- theorem | def | inductive | ctor | recursor | opaque | axiom | quot
  tag            TEXT,                     -- instance | class | structure | abbrev
  module         TEXT    NOT NULL,         -- empty when unknown
  external       INTEGER NOT NULL,         -- 1: outside the proof project, never expanded
  is_root        INTEGER NOT NULL DEFAULT 0,
  line           INTEGER,
  end_line       INTEGER,
  statement_pp   TEXT,                     -- printed signature
  value_pp       TEXT,                     -- printed body, definitions only
  doc            TEXT,
  source         TEXT,                     -- Lean text, see docs/format.md, "Source text"
  statement_json TEXT,                     -- statement tree, see docs/format.md, "Statement tree"
  statement_hash TEXT,                     -- 16 hex digits
  library_twin   TEXT,                     -- external declaration with the same statement_hash
  axioms         TEXT                      -- JSON array, roots only
);
CREATE INDEX decl_hash    ON decl(statement_hash);
CREATE INDEX decl_display ON decl(display);

-- Files of the proof that start with a text of the author. Absent from the older atlases.
CREATE TABLE module (
  name TEXT PRIMARY KEY,                   -- decl.module
  doc  TEXT NOT NULL                       -- Markdown, see docs/format.md, "Text of a file"
) WITHOUT ROWID;

CREATE TABLE dep (
  src_id       INTEGER NOT NULL REFERENCES decl(id),
  dst_id       INTEGER NOT NULL REFERENCES decl(id),
  in_statement INTEGER NOT NULL,           -- 1: the statement of src mentions dst
  PRIMARY KEY (src_id, dst_id)
) WITHOUT ROWID;
CREATE INDEX dep_dst ON dep(dst_id);

-- One row per project declaration. External declarations have no row.
CREATE TABLE metric (
  decl_id          INTEGER PRIMARY KEY REFERENCES decl(id),
  idom             INTEGER REFERENCES decl(id), -- immediate dominator, NULL under the virtual root
  dom_size         INTEGER NOT NULL,            -- declarations dominated, itself excluded
  dom_depth        INTEGER NOT NULL,            -- 0 for children of the virtual root
  betweenness      REAL,                        -- normalised, NULL when not computed
  used_by          INTEGER NOT NULL,            -- direct users
  downstream_count INTEGER NOT NULL,            -- transitive users
  uses             INTEGER NOT NULL,            -- direct project dependencies
  upstream_count   INTEGER NOT NULL             -- transitive project dependencies
);
CREATE INDEX metric_idom ON metric(idom);

CREATE TABLE summary (
  decl_id     INTEGER NOT NULL REFERENCES decl(id),
  lang        TEXT    NOT NULL,            -- fr | en
  text        TEXT    NOT NULL,            -- markup: see docs/format.md
  origin      TEXT    NOT NULL,            -- auto | llm | human
  reviewed_by TEXT,
  PRIMARY KEY (decl_id, lang, origin)
) WITHOUT ROWID;
