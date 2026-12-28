//! From a hand-written `graph.jsonl` to `atlas.db`.

use foldout_core::import::{Localized, Options, Report, import};
use rusqlite::{Connection, params};
use std::fs;
use std::path::{Path, PathBuf};

/// Folder removed at the end of the test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("foldout-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Folder(path)
    }
    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
    fn write(&self, name: &str, text: &str) -> PathBuf {
        let path = self.path(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }
    fn files(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(&self.0)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn run(graph: &Path, target: &Path, options: &Options) -> anyhow::Result<Report> {
    import(graph, target, options, &mut |_| {})
}

fn text(db: &Connection, sql: &str) -> String {
    db.query_row(sql, [], |r| r.get(0)).unwrap()
}

fn column(db: &Connection, sql: &str) -> Vec<String> {
    let mut query = db.prepare(sql).unwrap();
    query
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn every_table_is_filled() {
    let folder = Folder::new("tables");
    let target = folder.path("out.db");
    // Lines 3 to 5 hold `ProperColoring`. `Coloring/Missing.lean` does not exist.
    folder.write(
        "src/Coloring/Basic.lean",
        "import X\n\ndef ProperColoring (k : ℕ) : Prop :=\n  ∃ c,\n  P c\n\nend\n",
    );
    let options = Options {
        title: vec!["Colorings".into()],
        src: Some(folder.path("src")),
        source_url: Some("https://example.org/p".into()),
        source_license: Some("Apache-2.0".into()),
        ..Options::default()
    };
    let report = run(&fixture("coloring.jsonl"), &target, &options).unwrap();
    assert_eq!((report.project, report.external, report.merged), (5, 3, 3));
    assert_eq!(report.roots, ["Coloring.main"]);
    assert_eq!(report.translated, 5);
    assert_eq!(report.with_source, 1);
    assert_eq!(report.warnings.len(), 2, "{:?}", report.warnings);
    assert!(report.warnings[0].contains("their file is not in the source folder"));
    assert!(report.warnings[1].contains("another version"));
    assert_eq!(folder.files(), ["out.db", "src"]);

    let db = Connection::open(&target).unwrap();
    let mut meta = column(&db, "SELECT key || '=' || value FROM meta ORDER BY key");
    meta.retain(|m| !m.starts_with("foldout_version"));
    assert_eq!(
        meta,
        [
            "format_version=1",
            "lean_version=4.34.1",
            "project=[\"Coloring\"]",
            "roots=[\"Coloring.main\"]",
            "source_license=Apache-2.0",
            "source_url=https://example.org/p",
            "title=Colorings",
        ]
    );
    assert_eq!(
        column(&db, "SELECT name FROM decl ORDER BY external, name"),
        [
            "Coloring.main",
            "ProperColoring",
            "_private.Coloring.Basic.0.helper",
            "_private.Coloring.Missing.0.helper",
            "colors",
            "Fin",
            "dist",
            "dist_comm",
        ]
    );
    assert_eq!(
        column(&db, "SELECT display FROM decl WHERE name LIKE '%helper'"),
        ["helper", "helper"]
    );
    assert_eq!(
        text(&db, "SELECT source FROM decl WHERE name = 'ProperColoring'"),
        "def ProperColoring (k : ℕ) : Prop :=\n  ∃ c,\n  P c"
    );
    assert_eq!(
        text(&db, "SELECT axioms FROM decl WHERE is_root"),
        r#"["Classical.choice","propext"]"#
    );
    assert_eq!(
        column(&db, "SELECT name FROM decl WHERE axioms IS NOT NULL"),
        ["Coloring.main"]
    );
    // The tree is stored as written.
    assert!(
        text(&db, "SELECT statement_json FROM decl WHERE name = 'colors'")
            .starts_with(r#"{"binders": ["#)
    );
    assert_eq!(
        text(
            &db,
            "SELECT library_twin FROM decl WHERE display = 'helper' AND library_twin IS NOT NULL"
        ),
        "dist_comm"
    );

    let deps = column(
        &db,
        "SELECT s.display || '>' || d.display || CASE in_statement WHEN 1 THEN '*' ELSE '' END
         FROM dep JOIN decl s ON s.id = src_id JOIN decl d ON d.id = dst_id
         WHERE NOT d.external ORDER BY s.name, d.name",
    );
    assert_eq!(
        deps,
        [
            "main>ProperColoring*",
            "main>helper",
            "main>helper",
            "ProperColoring>colors*",
            "helper>ProperColoring*"
        ]
        .map(|s| s.replace("main", "Coloring.main"))
    );

    let metrics = column(
        &db,
        "SELECT d.name || ' ' || COALESCE((SELECT name FROM decl WHERE id = idom), '-') || ' ' || dom_size
           || ' ' || dom_depth || ' ' || used_by || ' ' || downstream_count || ' ' || uses || ' ' || upstream_count
         FROM metric JOIN decl d ON d.id = decl_id ORDER BY d.name",
    );
    assert_eq!(
        metrics,
        [
            "Coloring.main - 4 0 0 0 3 4",
            "ProperColoring Coloring.main 1 1 2 2 1 1",
            "_private.Coloring.Basic.0.helper Coloring.main 0 1 1 1 1 2",
            "_private.Coloring.Missing.0.helper Coloring.main 0 1 1 1 0 0",
            "colors ProperColoring 0 2 1 3 0 0",
        ]
    );
    assert_eq!(column(&db, "SELECT DISTINCT origin FROM summary"), ["auto"]);
    let read = |name: &str, lang: &str| -> String {
        db.query_row(
            "SELECT text FROM summary JOIN decl d ON d.id = decl_id WHERE d.name = ?1 AND lang = ?2",
            params![name, lang],
            |r| r.get(0),
        )
        .unwrap()
    };
    assert_eq!(
        read("Coloring.main", "fr"),
        "Soit `k` un entier naturel.\nOn suppose :\n- (`hk`) `k ≤ 3`\nAlors il n'est pas vrai que `ProperColoring k`."
    );
    assert_eq!(
        read("ProperColoring", "en"),
        "Let `k` be a natural number.\n`ProperColoring k` means: there exists a function `c : Plane → Fin k` such that \
         for all `x` and `y` of type `Plane`, if `dist x y = 1`, then `c x ≠ c y`."
    );
    // Library declarations are read too.
    assert_eq!(
        read("dist_comm", "en"),
        "Let `x` and `y` be of type `Plane`.\nThen `dist x y = dist y x`."
    );
}

/// The constructor describes its structure. Names of the project are short, those of the library
/// are whole, even inside the same namespace.
#[test]
fn definitions_are_explained() {
    let folder = Folder::new("definitions");
    let target = folder.path("out.db");
    run(&fixture("cylinder.jsonl"), &target, &Options::default()).unwrap();
    let db = Connection::open(&target).unwrap();
    let readings = |lang: &str| {
        let sql = format!(
            "SELECT text FROM summary JOIN decl d ON d.id = decl_id WHERE lang = '{lang}'
             ORDER BY d.name"
        );
        column(&db, &sql)
    };
    assert_eq!(
        readings("fr"),
        [
            "`Choice` est un type défini par son constructeur `left`.",
            "Soit `n` un entier naturel.\n`Choice.left n` est de type `Choice`.",
            "Un `Cylinder` est la donnée de :\n- `axis` de type `Space`\n- un réel `height`\n\
             vérifiant :\n- (`unit_axis`) `‖axis‖ = 1`",
            "Soit `self` de type `Cylinder`.\n\
             `Cylinder.axis self` est le champ `axis` de `self`, de type `Space`.",
            "Soit `c` de type `Cylinder`.\n`Cylinder.carrier c` est l'ensemble des `z : Space` tels \
             qu'il existe un réel `r` tel que `z = r • c.axis`.",
            "Soit `axis` de type `Space`.\nSoit `height` un réel.\nOn suppose :\n\
             - (`unit_axis`) `‖axis‖ = 1`\n\
             `Cylinder.mk axis height unit_axis` est de type `Cylinder`.",
            "`H` est le réel `√2`.",
            "`Cover.Solid.lib` est l'entier naturel `2`.",
            "Il existe `c : Cylinder` tel que :\n- `origin ∈ c.carrier`\n- `c.height < H`",
            "`Space` est le type `Fin 3 → ℝ`.",
        ]
    );
    assert_eq!(
        readings("en")[2],
        "A `Cylinder` consists of:\n- `axis` of type `Space`\n- a real number `height`\n\
         satisfying:\n- (`unit_axis`) `‖axis‖ = 1`"
    );
    // The names in the other columns stay whole.
    assert_eq!(
        text(&db, "SELECT display FROM decl WHERE is_root"),
        "Cover.Solid.main"
    );
}

/// The tag tells it, whatever the name of the constructor. A class with several constructors has no
/// tag, and the graph can hold only one of them: `mk` here.
#[test]
fn a_structure_has_one_constructor() {
    let folder = Folder::new("constructors");
    let reading = |tag: &str, constructors: &[&str]| {
        let mut graph = format!(
            r#"{{"n":"T","m":"M","k":"inductive",{tag}"stmt":"T : Type","tree":{{"binders":[]}}}}"#
        );
        for c in constructors {
            graph += &format!(
                "\n{}",
                r#"{"n":"NAME","m":"M","k":"ctor","tree":{"binders":[{"n":"k","ty":"ℕ","cls":"obj","num":"nat"}]}}"#
                    .replace("NAME", c)
            );
        }
        let graph = folder.write("g.jsonl", &graph);
        let options = Options {
            roots: vec!["T".into()],
            ..Options::default()
        };
        run(&graph, &folder.path("o.db"), &options).unwrap();
        let db = Connection::open(folder.path("o.db")).unwrap();
        text(
            &db,
            "SELECT text FROM summary JOIN decl d ON d.id = decl_id WHERE lang = 'en' AND name = 'T'",
        )
    };
    let made_of = "consists of:\n- a natural number `k`";
    let neutral = "`T` is a type defined by its fields.";
    let cases = "`T` is a type defined by its constructors.";
    let [structure, class] = ["structure", "class"].map(|t| format!(r#""tag":"{t}","#));
    let (structure, class) = (structure.as_str(), class.as_str());
    assert_eq!(reading(structure, &["T.mk"]), format!("A `T` {made_of}"));
    assert_eq!(reading(structure, &["T.of"]), format!("A `T` {made_of}"));
    // Private constructor of a public structure.
    assert_eq!(
        reading(structure, &["_private.M.0.T.mk"]),
        format!("A `T` {made_of}")
    );
    assert_eq!(
        reading(class, &["T.mk"]),
        format!("A structure `T` {made_of}")
    );
    assert_eq!(
        reading(class, &["T.of"]),
        format!("A structure `T` {made_of}")
    );
    assert_eq!(reading("", &["T.mk"]), cases);
    assert_eq!(reading("", &["T.mk", "T.of"]), cases);
    assert_eq!(reading(structure, &[]), neutral);
    assert_eq!(reading(structure, &["T.U.mk"]), neutral);
}

/// The header promises that a type of the project refers to all its constructors.
#[test]
fn a_type_names_its_constructors() {
    let folder = Folder::new("cases");
    let header = r#"{"foldout":1,"project":["M"],"roots":["T"]}"#;
    let graph = [
        r#"{"n":"T","m":"M","k":"inductive","refs":["T.a","T.b","_private.M.0.T.c","U.d"],"stmt":"T : Type","tree":{"binders":[]}}"#,
        r#"{"n":"T.a","m":"M","k":"ctor","line":3}"#,
        r#"{"n":"T.b","m":"M","k":"ctor","line":2}"#,
        r#"{"n":"_private.M.0.T.c","m":"M","k":"ctor","line":4}"#,
        r#"{"n":"U.d","m":"M","k":"ctor","line":1}"#,
    ]
    .join("\n");
    let reading = |graph: &str| {
        let graph = folder.write("g.jsonl", graph);
        let options = Options {
            roots: vec!["T".into()],
            ..Options::default()
        };
        run(&graph, &folder.path("o.db"), &options).unwrap();
        let db = Connection::open(folder.path("o.db")).unwrap();
        ["fr", "en"].map(|lang| {
            let sql = format!(
                "SELECT text FROM summary JOIN decl d ON d.id = decl_id
                 WHERE lang = '{lang}' AND name = 'T'"
            );
            text(&db, &sql)
        })
    };
    assert_eq!(
        reading(&format!("{header}\n{graph}")),
        [
            "`T` est un type défini par ses constructeurs `b`, `a` et `c`.",
            "`T` is a type defined by its constructors `b`, `a` and `c`.",
        ]
    );
    // Without a header, some of them can be missing.
    assert_eq!(
        reading(&graph)[1],
        "`T` is a type defined by its constructors."
    );
}

/// `Even n` would be the text of two definitions, `Nat.pred n` the one of the library.
#[test]
fn two_declarations_never_share_a_short_name() {
    let folder = Folder::new("clash");
    let def = |name: &str, more: &str| {
        format!(
            r#"{{"n":"{name}","m":"M","k":"def",{more}"tree":{{"binders":[{{"n":"n","ty":"T","bi":"explicit","cls":"obj"}}],"value":"f n"}}}}"#
        )
    };
    let graph = [
        r#"{"n":"W.Sub.main","m":"M","k":"theorem"}"#.to_owned(),
        def("W.Even", ""),
        def("W.Sub.Even", ""),
        def("W.Sub.Odd", ""),
        def("W.Sub.Nat.pred", ""),
        def("Nat.pred", r#""ext":true,"#),
    ]
    .join("\n");
    let graph = folder.write("g.jsonl", &graph);
    let options = Options {
        roots: vec!["W.Sub.main".into()],
        ..Options::default()
    };
    run(&graph, &folder.path("o.db"), &options).unwrap();
    let db = Connection::open(folder.path("o.db")).unwrap();
    assert_eq!(
        column(
            &db,
            "SELECT text FROM summary JOIN decl d ON d.id = decl_id WHERE lang = 'en' ORDER BY name"
        ),
        ["Nat.pred", "W.Even", "W.Sub.Even", "W.Sub.Nat.pred", "Odd"]
            .map(|name| format!("Let `n` be of type `T`.\n`{name} n` equals `f n`."))
    );
}

/// Lean gives the line of the header to `mk` and to the fields that `extends` brings.
#[test]
fn source_of_the_parts_of_a_structure() {
    let folder = Folder::new("source");
    folder.write(
        "src/M.lean",
        "/-- Doc. -/
class Mon (α : Type) extends Mul α where
  one : α
  law : one = one := by
    rfl
@[to_additive
  /-- The sum [a. -/]
theorem mul (a : Nat) : a = a := rfl
inductive Two
  | left
  | right
",
    );
    let line = |name: &str, kind: &str, from: u32, to: u32| {
        format!(r#"{{"n":"{name}","m":"M","k":"{kind}","line":{from},"end_line":{to}}}"#)
    };
    let graph = [
        line("Mon", "inductive", 1, 5),
        line("Mon.mk", "ctor", 2, 2),
        line("Mon.toMul", "def", 2, 2),
        line("Mon.one", "def", 3, 3),
        line("Mon.law", "theorem", 4, 4),
        line("Mon.outside", "theorem", 8, 8),
        line("add", "theorem", 6, 7),
        line("mul", "theorem", 6, 8),
        line("Two", "inductive", 9, 11),
        line("Two.left", "ctor", 10, 10),
    ]
    .join("\n");
    let graph = folder.write("g.jsonl", &graph);
    let options = Options {
        roots: vec!["mul".into()],
        src: Some(folder.path("src")),
        ..Options::default()
    };
    let report = run(&graph, &folder.path("o.db"), &options).unwrap();
    assert_eq!(report.with_source, 9);
    let db = Connection::open(folder.path("o.db")).unwrap();
    let source = |name: &str| -> Option<String> {
        let sql = "SELECT source FROM decl WHERE name = ?1";
        db.query_row(sql, [name], |r| r.get(0)).unwrap()
    };
    let whole = source("Mon").unwrap();
    assert!(whole.starts_with("/-- Doc. -/\nclass Mon") && whole.ends_with("    rfl"));
    for part in ["Mon.mk", "Mon.toMul", "Mon.law"] {
        assert_eq!(source(part).as_ref(), Some(&whole), "{part}");
    }
    assert_eq!(source("Mon.one").unwrap(), "  one : α");
    assert_eq!(
        source("Mon.outside").unwrap(),
        "theorem mul (a : Nat) : a = a := rfl"
    );
    // Only the attribute that made it.
    assert_eq!(source("add"), None);
    assert!(source("mul").unwrap().starts_with("@[to_additive\n"));
    assert_eq!(source("Two.left"), source("Two"));
    // The lines stay those of the graph.
    assert_eq!(
        text(
            &db,
            "SELECT group_concat(line || '-' || end_line) FROM decl WHERE name IN ('Mon.mk', 'add')"
        ),
        "2-2,6-7"
    );
}

/// The text of each file of the proof goes in the atlas once, and nothing else does.
#[test]
fn text_at_the_top_of_the_files() {
    let folder = Folder::new("files");
    folder.write(
        "src/A.lean",
        "import B\n\n/-! # Idea\n\nWhy. -/\n\ntheorem a : b := c\n",
    );
    folder.write("src/B.lean", "theorem b : c := d\n/-! ### Part -/\n");
    let graph = [("a", "A", 5), ("a2", "A", 5), ("b", "B", 1), ("l", "L", 1)]
        .map(|(n, m, line)| {
            format!(r#"{{"n":"{n}","m":"{m}","k":"theorem","line":{line},"end_line":{line}}}"#)
        })
        .join("\n");
    let graph = folder.write("g.jsonl", &graph);
    let import = |src: Option<PathBuf>| {
        let options = Options {
            roots: vec!["a".into()],
            src,
            ..Options::default()
        };
        let report = run(&graph, &folder.path("o.db"), &options).unwrap();
        let db = Connection::open(folder.path("o.db")).unwrap();
        let sql = "SELECT COALESCE(group_concat(name || '=' || doc, ';'), '') FROM module";
        (report.files_with_text, text(&db, sql))
    };
    assert_eq!(
        import(Some(folder.path("src"))),
        (1, "A=# Idea\n\nWhy.".into())
    );
    assert_eq!(import(None), (0, String::new()));
}

/// Lean can give the first line of a field only.
#[test]
fn source_of_a_field_on_several_lines() {
    let folder = Folder::new("fields");
    folder.write(
        "src/M.lean",
        "structure Box (s : Nat) where
  good : ∀ t,
      s ≤ t →
    P t
  /-- Doc. -/
  side : Nat
  route : CanRoute

    side
  last : ∀ t,
    P t
    -- After the type.
theorem next : P 1 :=
    proof
inductive Tag
  | left (a : Nat)
      (b : Nat)
",
    );
    let line = |name: &str, kind: &str, from: u32, to: u32| {
        format!(r#"{{"n":"{name}","m":"M","k":"{kind}","line":{from},"end_line":{to}}}"#)
    };
    let graph = [
        line("Box", "inductive", 1, 11),
        line("Box.mk", "ctor", 1, 1),
        line("Box.mk.noConfusion", "def", 1, 1),
        line("Box.good", "theorem", 2, 2),
        line("Box.side", "def", 6, 6),
        line("Box.route", "theorem", 7, 7),
        line("Box.last", "theorem", 10, 10),
        line("next", "theorem", 13, 13),
        line("Tag", "inductive", 15, 17),
        line("Tag.left", "ctor", 16, 17),
        line("Tag.left.elim", "def", 16, 17),
    ]
    .join("\n");
    let graph = folder.write("g.jsonl", &graph);
    let options = Options {
        roots: vec!["next".into()],
        src: Some(folder.path("src")),
        ..Options::default()
    };
    run(&graph, &folder.path("o.db"), &options).unwrap();
    let db = Connection::open(folder.path("o.db")).unwrap();
    let source = |name: &str| -> String {
        let sql = "SELECT source FROM decl WHERE name = ?1";
        db.query_row(sql, [name], |r| r.get(0)).unwrap()
    };
    assert_eq!(source("Box.good"), "  good : ∀ t,\n      s ≤ t →\n    P t");
    assert_eq!(source("Box.side"), "  side : Nat");
    // An empty line ends the field.
    assert_eq!(source("Box.route"), "  route : CanRoute");
    // Never past the type.
    assert_eq!(source("Box.last"), "  last : ∀ t,\n    P t");
    // Only a field is completed.
    assert_eq!(source("next"), "theorem next : P 1 :=");
    // A helper made from a constructor has the lines of the constructor.
    assert_eq!(source("Box.mk.noConfusion"), source("Box"));
    assert_eq!(source("Tag.left.elim"), source("Tag"));
    let lines = "SELECT line || '-' || end_line FROM decl WHERE name = 'Box.good'";
    assert_eq!(text(&db, lines), "2-2");
}

fn english(db: &Connection, name: &str) -> String {
    let sql = "SELECT text FROM summary JOIN decl d ON d.id = decl_id
               WHERE lang = 'en' AND name = ?1";
    db.query_row(sql, [name], |r| r.get(0)).unwrap()
}

/// Lean prints `Spec` for each `Spec`, inside its namespace. `Scale` would name two structures.
#[test]
fn names_that_lean_shortens() {
    let folder = Folder::new("spec");
    let proves = |name: &str, refs: &str| {
        format!(
            r#"{{"n":"{name}","m":"M","k":"theorem","refs":["Lib.Spec",{refs}],"srefs":[{refs}],"tree":{{"binders":[],"concl":{{"t":"atom","s":"Spec"}}}}}}"#
        )
    };
    let def = |name: &str, more: &str| {
        format!(
            r#"{{"n":"{name}","m":"M","k":"def",{more}"tree":{{"binders":[],"body":{{"t":"atom","s":"P 1"}}}}}}"#
        )
    };
    let graph = [
        r#"{"n":"W.main","m":"M","k":"theorem"}"#.to_owned(),
        def("W.A.Spec", ""),
        def("W.B.Spec", ""),
        def("W.Scale", ""),
        def("W.B.Scale", ""),
        def("W.Alone", ""),
        def("Lib.Spec", r#""ext":true,"#),
        proves("W.A.done", r#""W.A.Spec""#),
        proves("W.B.done", r#""W.B.Spec""#),
        proves("W.both", r#""W.A.Spec","W.B.Spec""#),
        proves("W.lib", r#""Lib.Spec""#),
        proves("W.none", r#""W.Scale""#),
    ]
    .join("\n");
    let graph = folder.write("g.jsonl", &graph);
    let options = Options {
        roots: vec!["W.main".into()],
        ..Options::default()
    };
    run(&graph, &folder.path("o.db"), &options).unwrap();
    let db = Connection::open(folder.path("o.db")).unwrap();
    for (name, statement) in [
        // A name used by the proof only does not count.
        ("W.A.done", "A.Spec"),
        ("W.B.done", "B.Spec"),
        // Two candidates, a name of a library, no candidate: as Lean prints it.
        ("W.both", "Spec"),
        ("W.lib", "Spec"),
        ("W.none", "Spec"),
    ] {
        let sentence = format!("The statement `{statement}` holds.");
        assert_eq!(english(&db, name), sentence, "{name}");
    }
    for (name, shown) in [
        ("W.Scale", "W.Scale"),
        ("W.B.Scale", "B.Scale"),
        ("W.Alone", "Alone"),
    ] {
        assert_eq!(english(&db, name), format!("`{shown}` means: `P 1`."));
    }
}

/// A theorem that is a field of a structure is a condition of its definition.
#[test]
fn conditions_of_a_structure() {
    let folder = Folder::new("conditions");
    let theorem = |name: &str| {
        format!(
            r#"{{"n":"{name}","m":"M","k":"theorem","tree":{{"binders":[],"concl":{{"t":"atom","s":"P 1"}}}}}}"#
        )
    };
    let small = r#"{"n":"small","ty":"n < 9","cls":"prop","p":{"t":"atom","s":"n < 9"}}"#;
    let n = r#"{"n":"n","ty":"ℕ","cls":"obj","num":"nat"}"#;
    let k = r#"{"n":"k","ty":"ℕ","cls":"obj","num":"nat"}"#;
    let pos = r#"{"n":"pos","ty":"0 < k","cls":"prop","p":{"t":"atom","s":"0 < k"}}"#;
    let graph = [
        r#"{"n":"W.main","m":"M","k":"theorem"}"#.to_owned(),
        format!(
            r#"{{"n":"W.Param","m":"M","k":"inductive","tag":"structure","stmt":"W.Param (n : ℕ) (small : n < 9) : Type","tree":{{"binders":[{n},{small}]}}}}"#
        ),
        format!(
            r#"{{"n":"W.Param.mk","m":"M","k":"ctor","tree":{{"binders":[{n},{small},{k},{pos}]}}}}"#
        ),
        theorem("W.Param.pos"),
        // Data, a parameter, a theorem of the author, a private one with the name of the field.
        theorem("W.Param.k"),
        theorem("W.Param.small"),
        theorem("W.Param.other"),
        theorem("_private.M.0.W.Param.pos"),
        theorem("W.pos"),
    ]
    .join("\n");
    let graph = folder.write("g.jsonl", &graph);
    let options = Options {
        roots: vec!["W.main".into()],
        ..Options::default()
    };
    run(&graph, &folder.path("o.db"), &options).unwrap();
    let db = Connection::open(folder.path("o.db")).unwrap();
    assert_eq!(
        english(&db, "W.Param.pos"),
        "`P 1`.\nThis is the condition `pos`, required by the definition of `Param`."
    );
    for name in [
        "W.Param.k",
        "W.Param.small",
        "W.Param.other",
        "_private.M.0.W.Param.pos",
        "W.pos",
    ] {
        assert_eq!(english(&db, name), "`P 1`.", "{name}");
    }
}

/// The header promises the line of every owner: `Lean.Grind` is a prefix, not a theorem.
#[test]
fn a_helper_without_an_owner() {
    let folder = Folder::new("orphan");
    let lines = r#"{"n":"t","m":"M","k":"theorem","refs":["Lean.Grind._simp_1"]}
{"n":"Lean.Grind._simp_1","m":"Init.Grind.Norm","k":"theorem","aux":true,"ext":true}"#;
    let library = |header: &str| {
        let graph = folder.write("g.jsonl", &format!("{header}{lines}"));
        let options = Options {
            roots: vec!["t".into()],
            ..Options::default()
        };
        run(&graph, &folder.path("o.db"), &options).unwrap();
        let db = Connection::open(folder.path("o.db")).unwrap();
        column(
            &db,
            "SELECT display || ' in ' || ifnull(module, '') FROM decl WHERE external",
        )
    };
    assert_eq!(
        library("{\"foldout\":1}\n"),
        ["Lean.Grind._simp_1 in Init.Grind.Norm"]
    );
    assert_eq!(library(""), ["Lean.Grind in "]);
}

#[test]
fn language_of_a_text() {
    let split = |argument: &str| {
        let Localized { lang, text } = Localized::from(argument);
        (lang.unwrap_or_default(), text)
    };
    for (argument, lang, text) in [
        ("fr=Sept couleurs", "fr", "Sept couleurs"),
        ("gsw=Sibe", "gsw", "Sibe"),
        ("fr=a = b", "fr", "a = b"),
        // English is the default.
        ("en=Seven colours", "", "Seven colours"),
        ("Seven colours", "", "Seven colours"),
        ("a = b", "", "a = b"),
        ("x=y", "", "x=y"),
        ("E=mc²", "", "E=mc²"),
        ("PV=nRT", "", "PV=nRT"),
        ("Fr=x", "", "Fr=x"),
        ("sin²=1-cos²", "", "sin²=1-cos²"),
        ("area=base", "", "area=base"),
        ("é=x", "", "é=x"),
        ("=x", "", "=x"),
        ("", "", ""),
    ] {
        assert_eq!(split(argument), (lang.into(), text.into()), "{argument}");
    }
}

#[test]
fn texts_per_language() {
    let folder = Folder::new("texts");
    let target = folder.path("out.db");
    let import = |title: &[&str], about: &[&str]| {
        let texts = |t: &[&str]| t.iter().map(|t| Localized::from(*t)).collect();
        let options = Options {
            title: texts(title),
            about: texts(about),
            ..Options::default()
        };
        run(&fixture("cylinder.jsonl"), &target, &options)?;
        let db = Connection::open(&target).unwrap();
        anyhow::Ok(column(
            &db,
            "SELECT key || '=' || value FROM meta WHERE key LIKE 'title%' OR key LIKE 'about%'
             ORDER BY key",
        ))
    };
    assert_eq!(
        import(&["Cylinders", "fr=Cylindres"], &["fr=Un = deux.", "x = y."]).unwrap(),
        [
            "about=x = y.",
            "about.fr=Un = deux.",
            "title=Cylinders",
            "title.fr=Cylindres"
        ]
    );
    // The default title is still there.
    assert_eq!(
        import(&["fr=Cylindres"], &[]).unwrap(),
        ["title=cylinder", "title.fr=Cylindres"]
    );
    for (title, message) in [
        (["A", "B"], "two texts for `title`"),
        (["A", "en=B"], "two texts for `title`"),
        (["fr=A", "fr=B"], "two texts for `title.fr`"),
        (["A", "fr= "], "the title is empty, language `fr`"),
    ] {
        let error = import(&title, &[]).unwrap_err().to_string();
        assert!(error.contains(message), "{error}");
    }
}

#[test]
fn failure_leaves_the_target_alone() {
    let folder = Folder::new("failure");
    let target = folder.write("out.db", "previous");
    let same = |folder: &Folder| {
        assert_eq!(
            fs::read_to_string(folder.path("out.db")).unwrap(),
            "previous"
        );
    };

    let bad = folder.write(
        "bad.jsonl",
        "{\"n\":\"a\",\"m\":\"M\",\"k\":\"theorem\"}\n{",
    );
    let error = run(&bad, &target, &Options::default()).unwrap_err();
    assert!(format!("{error:#}").contains("line 2"), "{error:#}");
    same(&folder);

    let good = folder.write("good.jsonl", "{\"n\":\"a\",\"m\":\"M\",\"k\":\"theorem\"}");
    let error = run(&good, &target, &Options::default()).unwrap_err();
    assert!(error.to_string().contains("--root"), "{error:#}");
    same(&folder);

    let tree = r#"{"n":"a","m":"M","k":"theorem","tree":{"binders":[],"concl":{"t":"xor"}}}"#;
    let tree = folder.write("tree.jsonl", tree);
    let roots = Options {
        roots: vec!["a".into()],
        ..Options::default()
    };
    let error = run(&tree, &target, &roots).unwrap_err();
    assert!(
        format!("{error:#}").contains("`a`: unknown node type `xor`"),
        "{error:#}"
    );
    same(&folder);

    // The rename fails: a folder with a file is in the way.
    folder.write("taken.db/x", "");
    assert!(run(&good, &folder.path("taken.db"), &roots).is_err());
    assert!(
        run(&good, &good, &roots)
            .unwrap_err()
            .to_string()
            .contains("replace the input")
    );
    assert_eq!(
        folder.files(),
        [
            "bad.jsonl",
            "good.jsonl",
            "out.db",
            "taken.db",
            "tree.jsonl"
        ]
    );

    run(&good, &target, &roots).unwrap();
    assert!(Connection::open(&target).is_ok_and(|db| text(&db, "SELECT name FROM decl") == "a"));
}

#[test]
fn roots_are_found_by_name() {
    let folder = Folder::new("roots");
    let graph = folder.write(
        "g.jsonl",
        r#"{"n":"_private.A.0.f","m":"A","k":"theorem"}
{"n":"_private.B.0.f","m":"B","k":"theorem"}
{"n":"_private.B.0.N.g","m":"B","k":"theorem"}
{"n":"lib","m":"L","k":"theorem","ext":true}"#,
    );
    let root = |name: &str| {
        let options = Options {
            roots: vec![name.into()],
            ..Options::default()
        };
        run(&graph, &folder.path("o.db"), &options)
            .map(|r| r.roots)
            .map_err(|e| e.to_string())
    };
    assert_eq!(root("_private.A.0.f").unwrap(), ["_private.A.0.f"]);
    assert_eq!(root("N.g").unwrap(), ["_private.B.0.N.g"]);
    assert!(
        root("f")
            .unwrap_err()
            .contains("ambiguous: _private.A.0.f, _private.B.0.f")
    );
    assert!(
        root("g")
            .unwrap_err()
            .contains("same last component: _private.B.0.N.g")
    );
    assert!(
        root("lib")
            .unwrap_err()
            .contains("outside the proof project")
    );
}

/// A statement nested deeper than the limit of the JSON library.
#[test]
fn deep_statement() {
    let folder = Folder::new("deep");
    let depth = 300;
    let tree =
        r#"{"t":"not","a":["#.repeat(depth) + r#"{"t":"atom","s":"A"}"# + &"]}".repeat(depth);
    let line =
        format!(r#"{{"n":"a","m":"M","k":"theorem","tree":{{"binders":[],"concl":{tree}}}}}"#);
    let graph = folder.write("g.jsonl", &line);
    let options = Options {
        roots: vec!["a".into()],
        ..Options::default()
    };
    assert_eq!(
        run(&graph, &folder.path("o.db"), &options)
            .unwrap()
            .translated,
        1
    );
}
