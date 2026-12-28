//! The program as the user runs it.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn foldout(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_foldout"))
        .args(arguments)
        .output()
        .unwrap()
}

fn out(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn error(arguments: &[&str]) -> String {
    let output = foldout(arguments);
    assert!(!output.status.success(), "{arguments:?} succeeded");
    assert!(output.stdout.is_empty());
    String::from_utf8(output.stderr).unwrap()
}

/// Folder of the temporary files.
fn temporary(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("foldout-cli-{name}-{}", std::process::id()))
}

/// Atlas of the fixture of `foldout-core`, removed at the end.
struct Atlas(PathBuf);

impl Atlas {
    fn new(name: &str) -> Atlas {
        let (atlas, text) = Atlas::of("coloring.jsonl", name, &[]);
        assert!(text.contains("5 declarations of the proof"));
        atlas
    }

    /// The atlas, and what the import wrote.
    fn of(graph: &str, name: &str, more: &[&str]) -> (Atlas, String) {
        let path = temporary(&format!("{name}.db"));
        let graph = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../foldout-core/tests/fixtures")
            .join(graph);
        let (graph, target) = (graph.to_str().unwrap(), path.to_str().unwrap());
        let done = foldout(&[&["import", graph, "-o", target], more].concat());
        assert!(
            done.status.success(),
            "{}",
            String::from_utf8_lossy(&done.stderr)
        );
        (Atlas(path), out(&done))
    }
    fn path(&self) -> &str {
        self.0.to_str().unwrap()
    }
}

impl Drop for Atlas {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn stats() {
    let atlas = Atlas::new("stats");
    let text = out(&foldout(&["stats", atlas.path()]));
    for part in [
        "coloring\n  Lean: 4.34.1\n",
        "  Coloring.main\n    axioms: only standard ones of Lean (Classical.choice, propext)\n",
        "  5 declarations in the proof\n    definition: 3, theorem: 2\n",
        "  3 declarations taken from libraries\n",
        "  main              4  theorem\n    ProperColoring  1  definition\n",
        "\nMost used definitions of the proof\n  Number: declarations that depend on it, directly or not.\n",
        "  ProperColoring  2  2 directly  definition\n",
        "  helper  same as dist_comm\n",
    ] {
        assert!(text.contains(part), "missing: {part}\n{text}");
    }
}

/// Reference: `docs/format.md`, "Default order".
#[test]
fn order_of_the_dependencies() {
    let graph = temporary("order.jsonl");
    let external =
        |name: &str, more: &str| format!(r#"{{"n":"{name}","m":"L","k":"def",{more}"ext":true}}"#);
    let lines = [
        r#"{"n":"W.main","m":"M","k":"theorem","refs":["A.inst","A.proof","B.word","C.inst","D.word","W.z","W.y"],"srefs":["B.word","C.inst","D.word","W.y"]}"#.to_owned(),
        r#"{"n":"W.z","m":"M","k":"def","refs":["W.x"]}"#.to_owned(),
        r#"{"n":"W.x","m":"M","k":"def"}"#.to_owned(),
        r#"{"n":"W.y","m":"M","k":"def"}"#.to_owned(),
        external("A.inst", r#""tag":"instance","#),
        external("A.proof", ""),
        external("B.word", ""),
        external("C.inst", r#""tag":"instance","#),
        external("D.word", ""),
    ];
    std::fs::write(&graph, lines.join("\n")).unwrap();
    let (atlas, _) = Atlas::of(graph.to_str().unwrap(), "order", &["--root", "W.main"]);
    std::fs::remove_file(&graph).unwrap();
    let text = out(&foldout(&["show", atlas.path(), "main"]));
    let uses = text.split("Uses: 7 declarations\n").nth(1).unwrap();
    let names: Vec<&str> = uses
        .lines()
        .take(7)
        .map(|l| l.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(
        names,
        ["z", "y", "B.word", "D.word", "C.inst", "A.proof", "A.inst"],
        "{text}"
    );
}

#[test]
fn show() {
    let atlas = Atlas::new("show");
    let text = out(&foldout(&["show", atlas.path(), "ProperColoring"]));
    for part in [
        "ProperColoring\n  definition\n  module Coloring.Basic, lines 3 to 5\n",
        "  Points at distance one get different colors.\n",
        "Statement, in Lean\n  ProperColoring (k : ℕ) : Prop\n",
        "Reading, in English (fixed rules, no AI)\n  Let `k` be a natural number.\n",
        "Uses: 3 declarations\n  colors  definition  in the statement\n",
        "  links other parts  16.667 % of the pairs of declarations (betweenness), rank 1 of 5\n",
        "Used by: 2 declarations\n  main    theorem  4 exist only for it, in its statement\n",
    ] {
        assert!(text.contains(part), "missing: {part}\n{text}");
    }
    let text = out(&foldout(&[
        "show",
        atlas.path(),
        "main",
        "--lang",
        "fr",
        "--top",
        "1",
    ]));
    assert!(
        text.starts_with("Coloring.main\n"),
        "the end of a name is enough"
    );
    assert!(text.contains("Soit `k` un entier naturel.\n  On suppose :\n  - (`hk`) `k ≤ 3`\n"));
    assert!(text.contains("… 3 more, see --top"));
    // Nothing uses a main theorem: a rank would put it among the last.
    assert!(!text.contains("links other parts"), "{text}");
    let text = out(&foldout(&["show", atlas.path(), "colors"]));
    assert!(
        text.contains("  links other parts  no: no shortest chain of \"uses\" goes through it\n"),
        "{text}"
    );
    // The atlas does not know what the library uses.
    let text = out(&foldout(&["show", atlas.path(), "Fin"]));
    assert!(text.contains("structure, from a library") && text.contains("Outside the proof"));
    assert!(text.contains("module Init.Prelude\n") && text.contains("Used by: 2 declarations\n"));
    assert!(!text.contains("Uses:"), "{text}");
}

/// Graph in the format of the Riemann Proof Atlas: no header, no hash, helpers without their owner.
#[test]
fn a_graph_without_the_optional_keys() {
    let graph = temporary("bare.jsonl");
    let lines = [
        r#"{"n":"W.S.main","m":"M","k":"theorem","refs":["W.Even","W.S.Even","W.S.Odd","not_or._simp_2","A.lib._simp_1","B.lib._proof_1"]}"#,
        r#"{"n":"W.Even","m":"M","k":"def"}"#,
        r#"{"n":"W.S.Even","m":"M","k":"def"}"#,
        r#"{"n":"W.S.Odd","m":"M","k":"def"}"#,
        r#"{"n":"not_or._simp_2","m":"Push","k":"theorem","ext":true}"#,
        r#"{"n":"A.lib._simp_1","m":"Push","k":"theorem","ext":true}"#,
        r#"{"n":"B.lib._proof_1","m":"Lib","k":"theorem","ext":true}"#,
    ];
    std::fs::write(&graph, lines.join("\n")).unwrap();
    let (atlas, _) = Atlas::of(graph.to_str().unwrap(), "bare", &["--root", "W.S.main"]);
    std::fs::remove_file(&graph).unwrap();
    // The module of the helper is not the one of the theorem.
    let text = out(&foldout(&["show", atlas.path(), "not_or"]));
    assert!(
        text.starts_with("not_or\n  theorem, from a library\n\nStatement"),
        "{text}"
    );
    let message = error(&["show", atlas.path(), "lib"]);
    assert!(
        message.contains("\n  A.lib\n  B.lib  (module Lib)"),
        "{message}"
    );
    // Never compared: "none" would be false.
    let text = out(&foldout(&["stats", atlas.path()]));
    assert!(
        text.ends_with(
            "\nAlready in a library\n  Not known: this proof was not compared with a library.\n"
        ),
        "{text}"
    );
    // `Even` would name two definitions.
    let text = out(&foldout(&["show", atlas.path(), "main"]));
    for part in ["\n  Odd ", "\n  W.Even ", "\n  W.S.Even "] {
        assert!(text.contains(part), "missing: {part}\n{text}");
    }
    let message = error(&["show", atlas.path(), "Even"]);
    assert!(message.contains("matches 2 declarations"), "{message}");
}

/// The full name is in the header only. A name copied from the output is accepted.
#[test]
fn short_names() {
    let (atlas, _) = Atlas::of("cylinder.jsonl", "short", &[]);
    let text = out(&foldout(&["show", atlas.path(), "Cylinder.carrier"]));
    for part in [
        "Cover.Solid.Cylinder.carrier\n  definition\n",
        "Reading, in English (fixed rules, no AI)\n  Let `c` be of type `Cylinder`.\n  `Cylinder.carrier c` is the set",
        "  exists only for    main\n",
        "  Cylinder       structure   1 exist only for it, in the statement\n",
        "  Space          definition  in the statement\n",
        "Used by: 1 declaration\n  main  theorem",
    ] {
        assert!(text.contains(part), "missing: {part}\n{text}");
    }
    assert_eq!(text.matches("Cover.Solid").count(), 2, "{text}");
    let text = out(&foldout(&["show", atlas.path(), "main"]));
    assert!(
        text.contains("\n  Cover.Solid.lib  "),
        "a library name is whole\n{text}"
    );
    // `Space` ends one name only. `H` is a short name.
    for (name, full) in [("Space", "Cover.Space"), ("H", "Cover.Solid.H")] {
        let text = out(&foldout(&["show", atlas.path(), name]));
        assert!(text.starts_with(&format!("{full}\n")), "{text}");
    }
    let text = out(&foldout(&["stats", atlas.path()]));
    for part in [
        "Main theorems\n  Cover.Solid.main\n",
        "  main ",
        "\n  Space  ",
        "\n  Cylinder  ",
    ] {
        assert!(text.contains(part), "missing: {part}\n{text}");
    }
    assert_eq!(text.matches("Cover.").count(), 1, "{text}");
}

/// Lean prints `Scale` for each of them, inside its namespace. Same names as in the readings.
#[test]
fn a_short_name_of_two_declarations() {
    let graph = temporary("scale.jsonl");
    let lines = [
        r#"{"n":"W.main","m":"M","k":"theorem","refs":["W.Scale","W.Far.Scale","W.Box","W.Far.main"]}"#,
        r#"{"n":"W.Far.main","m":"M","k":"theorem"}"#,
        r#"{"n":"W.Scale","m":"M","k":"def"}"#,
        r#"{"n":"W.Far.Scale","m":"M","k":"def"}"#,
        r#"{"n":"W.Box","m":"M","k":"def","refs":["Lib.Box"]}"#,
        r#"{"n":"Lib.Box","m":"L","k":"def","ext":true}"#,
    ];
    std::fs::write(&graph, lines.join("\n")).unwrap();
    let (atlas, _) = Atlas::of(graph.to_str().unwrap(), "scale", &["--root", "W.main"]);
    std::fs::remove_file(&graph).unwrap();
    let text = out(&foldout(&["show", atlas.path(), "main"]));
    for part in ["\n  W.Scale ", "\n  Far.Scale ", "\n  Box "] {
        assert!(text.contains(part), "missing: {part}\n{text}");
    }
    // The main theorem is not mistaken for another one.
    let text = out(&foldout(&["show", atlas.path(), "W.Scale"]));
    assert!(text.contains("\n  main "), "{text}");
}

#[test]
fn titles_and_descriptions() {
    let (atlas, _) = Atlas::of(
        "cylinder.jsonl",
        "texts",
        &[
            "--title",
            "Seven colours",
            "--title",
            "fr=Sept couleurs",
            "--about",
            "n = 7 is enough.",
            "--about",
            "fr=n = 7 suffit.",
        ],
    );
    let text = out(&foldout(&["stats", atlas.path()]));
    assert!(
        text.starts_with("Seven colours\n  n = 7 is enough.\n  Lean: 4.34.1\n"),
        "{text}"
    );
    // Refused before the work: the atlas stays.
    let graph = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../foldout-core/tests/fixtures/cylinder.jsonl"
    );
    let twice = [
        "import",
        graph,
        "-o",
        atlas.path(),
        "--about",
        "a",
        "--about",
        "b",
    ];
    let message = error(&twice);
    assert!(message.contains("two texts for `about`"), "{message}");
    assert!(!message.contains("reading the graph"), "{message}");
    assert_eq!(out(&foldout(&["stats", atlas.path()])), text);
}

#[test]
fn errors() {
    let atlas = Atlas::new("errors");
    let ambiguous = error(&["show", atlas.path(), "helper"]);
    assert!(ambiguous.contains("matches 2 declarations"), "{ambiguous}");
    assert!(ambiguous.contains("  _private.Coloring.Basic.0.helper  (module Coloring.Basic)"));
    assert!(
        error(&["show", atlas.path(), "coloring"])
            .contains("Names that contain it:\n  Coloring.main")
    );
    assert!(error(&["show", atlas.path(), "nope"]).contains("no declaration is called `nope`"));
    assert!(error(&["stats", "nope.db"]).contains("file not found: nope.db"));
    assert!(
        error(&["stats", concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")])
            .contains("is not an atlas")
    );
    assert!(
        error(&["import", "nope.jsonl", "-o", atlas.path()]).contains("cannot open nope.jsonl")
    );
}
