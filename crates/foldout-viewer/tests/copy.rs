//! The copy in Markdown, read back without the interface. English, the language at the start.

mod fixture;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use fixture::{Decl, Fixture};
use foldout_viewer::i18n::{Key, t};
use foldout_viewer::markdown::{self, Choice};
use foldout_viewer::sheet::{Section, Sheet};
use foldout_viewer::store::Store;

struct File(PathBuf);

impl File {
    fn new(f: &Fixture) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("foldout-copy-{}-{n}.db", std::process::id());
        let file = Self(std::env::temp_dir().join(name));
        f.write(&file.0);
        file
    }

    fn copy(&self, name: &str, choice: Choice) -> String {
        let store = Store::open(&self.0).unwrap();
        let meta = store.meta();
        let sheet = Sheet::load(&store, store.find(name).unwrap()).unwrap();
        markdown::page(&store, &meta, &sheet, false, &choice)
    }
}

impl Drop for File {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn copy(f: &Fixture, name: &str, choice: Choice) -> String {
    File::new(f).copy(name, choice)
}

fn all(full: bool) -> Choice {
    let mut choice = Choice::default();
    choice.tick_all(true);
    choice.full = full;
    choice
}

fn only(section: Section, full: bool) -> Choice {
    let mut choice = all(full);
    choice.tick_all(false);
    *choice.tick(section) = true;
    choice
}

/// `P.main` and definitions, without a text.
fn defs(names: &[String]) -> Fixture {
    let mut f = Fixture::new("defs");
    let main = ["P.main".to_owned()];
    for name in main.iter().chain(names) {
        f.add(Decl {
            name: name.clone(),
            kind: if name == "P.main" { "theorem" } else { "def" },
            root: name == "P.main",
            ..Decl::default()
        });
    }
    f
}

#[test]
fn a_term_says_what_brings_it_and_its_value() {
    let mut f = defs(&["P.first".into(), "P.second".into()]);
    f.link("P.main", &["*P.first"]);
    f.link("P.first", &["P.second"]);
    let second = f.get("P.second");
    (second.tree, second.value) = (Some("{}".into()), Some("4 * 3".into()));
    let text = copy(&f, "P.main", only(Section::Terms, false));
    assert!(text.contains("### `P.first`\n\nDefinition\n\n"), "{text}");
    let second = "### `P.second`\n\nDefinition · in `first`\n\n";
    assert!(text.contains(second), "{text}");
    assert!(text.contains("\n\nDefined as: `4 * 3`\n"), "{text}");
}

/// The mark is about what the statement of this declaration names, not about its users.
#[test]
fn the_users_are_never_marked_as_part_of_the_statement() {
    let f = fixture::small();
    let mark = t(Key::ListInStatement);
    let uses = only(Section::Uses, true);
    let text = copy(&f, "Primes.exists_new_prime_factor", uses);
    assert!(text.contains(&format!("- `Primes.IsThreeMod` · Definition · {mark}\n")));
    let text = copy(&f, "Primes.IsThreeMod", only(Section::UsedBy, true));
    assert!(text.contains("- `Primes.exists_new_prime_factor` · Theorem\n"));
    assert!(!text.contains(mark), "{text}");
}

#[test]
fn a_missing_statement_is_told_and_is_no_reference() {
    let mut f = fixture::small();
    let name = "Primes.exists_new_prime_factor";
    f.get(name).statement = None;
    let text = copy(&f, name, Choice::default());
    assert!(text.contains(t(Key::ReadingAuto)));
    assert!(!text.contains(t(Key::StatementReference)), "{text}");
    let none = format!("## Lean statement\n\n{}\n", t(Key::StatementNone));
    assert!(text.contains(&none), "{text}");
}

#[test]
fn texts_of_the_file_show_as_they_are() {
    let mut f = Fixture::new("The *C\\**-algebra");
    f.meta(&[("about", "1. a * b_c\nEnd")]);
    f.add(Decl {
        name: "P.main".into(),
        kind: "theorem",
        root: true,
        en: Some("2. Let `n` be.".into()),
        ..Decl::default()
    });
    let file = File::new(&f);
    let edit = rusqlite::Connection::open(&file.0).unwrap();
    let sql = "UPDATE summary SET origin = 'human', reviewed_by = 'A_B'";
    assert_eq!(edit.execute(sql, []).unwrap(), 1);
    drop(edit);
    let text = file.copy("P.main", Choice::default());
    assert!(
        text.contains("- Seen in the proof: The \\*C\\\\\\*\\*-algebra\n"),
        "{text}"
    );
    assert!(text.contains("\n\n1\\. a \\* b_c\n\nEnd\n\n"), "{text}");
    assert!(text.contains("\n\n2\\. Let `n` be.\n\n"), "{text}");
    assert!(text.contains("\n\nReviewed by A_B.\n"), "{text}");
}

#[test]
fn a_reading_in_another_language_is_told_and_only_then() {
    let f = fixture::small();
    let reading = |name: &str| copy(&f, name, only(Section::Reading, false));
    let other = reading("Primes.euclidNumber_pos");
    let told = "No reading in English for this one. Language shown: Français.";
    assert!(other.contains(told), "{other}");
    let same = reading("Primes.euclidNumber_mod_four");
    assert!(!same.contains("No reading in English"), "{same}");
}

/// Sections and order, for the panel and for the copy.
#[test]
fn each_declaration_has_its_sections_in_order() {
    let mut told = fixture::small();
    told.meta(&[("about", "Primes never end.")]);
    let titles = |f: &Fixture, name: &str| -> Vec<String> {
        let text = copy(f, name, all(true));
        let titles = text.lines().filter_map(|l| l.strip_prefix("## "));
        titles.map(str::to_owned).collect()
    };
    let names = |keys: &[Key]| -> Vec<&str> { keys.iter().map(|k| t(*k)).collect() };
    use Key::*;
    let root = "Primes.infinite_primes_three_mod_four";
    let end = [AxiomsTitle, PlaceTitle, UsesTitle, SourceTitle];
    let start = [
        AboutTitle,
        ReadingTitle,
        StatementTitle,
        ProofTitle,
        DocTitle,
    ];
    assert_eq!(titles(&told, root), names(&[&start[..], &end].concat()));
    let start = [DocTitle, ReadingTitle, StatementTitle, ProofTitle];
    let small = fixture::small();
    assert_eq!(titles(&small, root), names(&[&start[..], &end].concat()));
    let end = [PlaceTitle, UsesTitle, UsedByTitle, SourceTitle];
    let start = [TwinTitle, ReadingTitle, StatementTitle, ProofTitle];
    let twin = titles(&small, "Primes.exists_prime_factor");
    assert_eq!(twin, names(&[&start[..], &end].concat()));
    let start = [ReadingTitle, StatementTitle, BodyTitle];
    let body = titles(&small, "Primes.IsThreeMod");
    assert_eq!(body, names(&[&start[..], &end].concat()));
    let library = [ReadingTitle, StatementTitle, UsedByTitle];
    assert_eq!(titles(&small, "Nat.Prime"), names(&library));
}

/// The short copy stops where the panel stops, and says so.
#[test]
fn a_long_proof_is_cut_in_the_short_copy() {
    let name = "Primes.exists_prime_factor";
    let mut f = fixture::small();
    let steps: String = (0..60).map(|n| format!("  exact step{n}\n")).collect();
    f.get(name).source = Some(format!(
        "theorem exists_prime_factor : P := by\n{steps}  mystery"
    ));
    let short = copy(&f, name, all(false));
    assert!(short.contains("- `step23` gives exactly"), "{short}");
    assert!(!short.contains("`step24` gives"));
    assert!(short.contains(t(Key::ProofCut)));
    let full = copy(&f, name, all(true));
    assert!(full.contains("`step59` gives exactly") && !full.contains(t(Key::ProofCut)));
    assert!(full.contains("1 step is left in Lean"));
    assert!(full.contains(t(Key::ProofNote)));
}

/// The full copy goes to the proof with steps. Two steps that name each other do not loop.
#[test]
fn the_full_copy_follows_a_proof_of_one_line() {
    let mut f = Fixture::new("follow");
    for name in ["P.main", "P.a", "P.b"] {
        f.add(Decl {
            name: name.into(),
            kind: "theorem",
            root: name == "P.main",
            ..Decl::default()
        });
    }
    f.link("P.main", &["P.a"]);
    f.link("P.a", &["P.b"]);
    f.link("P.b", &["P.a"]);
    for (name, source) in [
        ("P.main", "theorem main : A := a h"),
        ("P.a", "theorem a : A := by exact b h"),
        ("P.b", "lemma b : A := a k"),
    ] {
        f.get(name).source = Some(source.into());
    }
    let full = copy(&f, "P.main", only(Section::Proof, true));
    assert_eq!(full.matches("### ").count(), 2, "{full}");
    assert!(full.contains("### `P.a`") && full.contains("### `P.b`"));
    assert_eq!(full.matches(t(Key::ProofNote)).count(), 1);
    let short = copy(&f, "P.main", only(Section::Proof, false));
    assert!(
        short.contains("`a h`") && !short.contains("### "),
        "{short}"
    );
}

/// The text is about the file: the copy says so, and says when it is cut.
#[test]
fn the_text_of_the_file_is_told_apart() {
    let name = "Primes.exists_prime_factor";
    let mut f = fixture::small();
    let module = f.get(name).module.clone();
    let rest = "More words. ".repeat(40);
    f.files = vec![(
        module,
        format!("# Idea\n\nWhy it works.\n\n## Plan\n\n{rest}"),
    )];
    let short = copy(&f, name, only(Section::File, false));
    let title = format!(
        "## {}\n\n> # Idea\n>\n> Why it works.\n\n",
        t(Key::FileTitle)
    );
    assert!(short.contains(&title), "{short}");
    assert!(short.contains(t(Key::FileCut)) && short.contains(t(Key::FileNote)));
    assert!(!short.contains("Plan"), "{short}");
    let full = copy(&f, name, only(Section::File, true));
    assert!(full.contains("> ## Plan\n") && full.contains("More words. More"));
    assert!(!full.contains(t(Key::FileCut)) && full.contains(t(Key::FileNote)));
    // Not for the library, nor for a file without a text.
    f.files[0].0 = "Other".into();
    assert!(!copy(&f, name, all(true)).contains(t(Key::FileTitle)));
}

/// Atlases made before the texts of the files.
#[test]
fn an_older_atlas_still_opens() {
    let file = File::new(&fixture::small());
    let edit = rusqlite::Connection::open(&file.0).unwrap();
    edit.execute_batch("DROP TABLE module").unwrap();
    drop(edit);
    let text = file.copy("Primes.exists_prime_factor", all(true));
    assert!(text.contains(t(Key::StatementTitle)));
    assert!(!text.contains(t(Key::FileTitle)));
}

#[test]
fn a_twin_outside_mathlib_comes_with_its_library() {
    let name = "Primes.exists_prime_factor";
    let twin = only(Section::Twin, false);
    let mathlib = copy(&fixture::small(), name, twin);
    assert!(mathlib.contains(t(Key::TwinBody)) && mathlib.contains(t(Key::TwinAdvice)));
    let mut f = fixture::small();
    f.get(name).twin = Some("TauCeti: Nat.prime_factor".into());
    let other = copy(&f, name, twin);
    assert!(
        other.contains("TauCeti, already holds this exact statement"),
        "{other}"
    );
    assert!(other.contains("`Nat.prime_factor`"), "{other}");
    assert!(!other.contains(t(Key::TwinAdvice)), "{other}");
}

#[test]
fn the_place_counts_each_side() {
    let names = ["up", "a", "b", "c", "d", "shared"].map(|name| format!("P.{name}"));
    let mut f = defs(&names);
    f.link("P.main", &["P.up", "P.shared"]);
    f.link("P.up", &["P.a"]);
    f.link("P.a", &["P.b", "P.c", "P.d", "P.shared"]);
    let text = copy(&f, "P.a", only(Section::Place, false));
    let place = "## Place in the proof\n\n\
        - 3 steps of its own: they serve nothing else in this proof.\n\
        - 2 steps rest on it, directly or not.\n\
        - Rests on 4 steps, directly or not.\n";
    assert!(text.ends_with(place), "{text}");
}

#[test]
fn only_the_lists_around_wait_for_a_tick() {
    let usual = Choice::default();
    for section in Section::ALL {
        let around = matches!(
            section,
            Section::Place | Section::Uses | Section::UsedBy | Section::Source
        );
        assert_eq!(usual.has(section), !around, "{section:?}");
    }
}

/// `Theory.main` states `Theory.inside`, whose body holds signs of the library.
fn signs() -> Fixture {
    let mut f = Fixture::new("signs");
    let tree = r#"{"binders":[],"value":"s ⊆ half","signs":{" ⊆ ":"LE.le"," ≤ ":"Order.le",
        " ∧ ":"Both.and","⟪":"Side.inner","⟫":"Side.inner","|":null}}"#;
    for (name, doc) in [
        ("Theory.main", None),
        ("Theory.inside", None),
        ("LE.le", None),
        ("Order.le", Some("The less-equal relation:\n* `a`\n* `b`")),
        ("Both.and", None),
        ("Side.inner", Some("The inner product.\n\nNot in the copy.")),
    ] {
        let read = name == "Theory.inside";
        f.add(Decl {
            name: name.into(),
            kind: if name == "Theory.main" {
                "theorem"
            } else {
                "def"
            },
            root: name == "Theory.main",
            external: !name.starts_with("Theory."),
            doc: doc.map(str::to_owned),
            value: read.then(|| "s ⊆ half ∧ ⟪s, |s|⟫ ≤ ⟪s, s⟫ → ⋯".to_owned()),
            en: read.then(|| "Means: `s ⊆ half`.".to_owned()),
            tree: read.then(|| tree.to_owned()),
            ..Decl::default()
        });
    }
    f.link("Theory.main", &["*Theory.inside"]);
    f.link(
        "Theory.inside",
        &["LE.le", "Order.le", "Both.and", "Side.inner"],
    );
    f
}

/// The reader of a copy has no tooltip.
#[test]
fn each_sign_is_explained_once() {
    let text = copy(&signs(), "Theory.inside", only(Section::Signs, false));
    let expected = format!(
        "## Signs\n\n{}\n\n\
         - `⊆` · `LE.le` · {}\n\
         - `∧` · `Both.and`\n\
         - `⟪` `⟫` · `Side.inner` · The inner product.\n\
         - `≤` · `Order.le` · The less-equal relation:\n  - `a`\n  - `b`\n\
         - `→` · {}\n\
         - `⋯` · {}\n",
        t(Key::SignsHint),
        t(Key::SignSubset),
        t(Key::SignArrow),
        t(Key::SignLeftOut),
    );
    assert!(text.ends_with(&expected), "{text}");
}

#[test]
fn the_signs_of_a_term_go_with_the_term() {
    let f = signs();
    let mut choice = Choice::default();
    let text = copy(&f, "Theory.main", choice);
    let row = format!("- `⊆` · `LE.le` · {}\n", t(Key::SignSubset));
    assert!(text.contains(&row), "{text}");
    *choice.tick(Section::Terms) = false;
    let text = copy(&f, "Theory.main", choice);
    assert!(!text.contains(t(Key::SignsTitle)), "{text}");
}

/// `P.Grid`: a structure with one part and one rule, and what surrounds it.
fn grid() -> Fixture {
    let mut f = Fixture::new("grid");
    let mut add = |name: &str, kind: &'static str, tree: Option<&str>| {
        f.add(Decl {
            name: name.into(),
            kind,
            module: "P.Basic".into(),
            line: 1 + f.decls.len() as i64,
            statement: Some(format!("{name} : stated")),
            source: Some(format!("source of {name}")),
            tree: tree.map(Into::into),
            ..Decl::default()
        });
    };
    add("P.main", "theorem", None);
    add("P.Grid", "inductive", Some(r#"{"binders":[]}"#));
    let fields = r#"{"binders":[{"n":"cell","cls":"data"},{"n":"glue","cls":"prop"}]}"#;
    add("P.Grid.mk", "ctor", Some(fields));
    add("P.Grid.cell", "def", None);
    add("P.Grid.glue", "theorem", None);
    add("P.Grid.casesOn", "def", None);
    add("P.Grid.rec", "recursor", None);
    add("P.Grid.leg", "def", None);
    add("P.Grid.leg.injective", "theorem", None);
    add("P.Grid.instNonempty", "theorem", None);
    add("P.Grid.Fast", "inductive", Some(r#"{"binders":[]}"#));
    let fields = r#"{"binders":[{"n":"bound","cls":"prop"}]}"#;
    add("P.Grid.Fast.mk", "ctor", Some(fields));
    add("P.Grid.Fast.bound", "theorem", None);
    // Neighbours: another case, another name with the same start.
    add("P.grid.other", "theorem", None);
    add("P.GridLike", "def", None);
    f.get("P.Grid").tag = Some("structure");
    f.get("P.Grid.instNonempty").tag = Some("instance");
    f.get("P.main").root = true;
    f.link(
        "P.main",
        &["*P.Grid", "P.Grid.leg.injective", "P.grid.other"],
    );
    f.link("P.Grid", &["P.Grid.mk"]);
    f.get("P.Grid.Fast").tag = Some("structure");
    f.link("P.Grid.Fast", &["P.Grid.Fast.mk"]);
    f.link("P.Grid.mk", &["*P.Grid"]);
    for user in ["P.Grid.cell", "P.Grid.glue", "P.Grid.leg", "P.GridLike"] {
        f.link(user, &["*P.Grid"]);
    }
    f.link("P.Grid.leg.injective", &["*P.Grid.leg"]);
    f.link("P.grid.other", &["P.Grid.leg", "P.GridLike"]);
    f
}

#[test]
fn an_object_is_exported_with_all_that_bears_its_name() {
    let file = File::new(&grid());
    let store = Store::open(&file.0).unwrap();
    let meta = store.meta();
    let sheet = Sheet::load(&store, store.find("P.Grid").unwrap()).unwrap();
    let export = markdown::export(&store, &meta, &sheet, false);
    assert_eq!(export.name, "foldout-Grid.md");
    assert!(store.take_fault().is_none());

    let text = export.text;
    let mut section = "";
    let mut found = Vec::new();
    for line in text.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            section = title;
        } else if let Some(name) = line.strip_prefix("### ") {
            found.push((section, name));
        }
    }
    let of = |key: Key| -> Vec<&str> {
        let inside = found.iter().filter(|(section, _)| *section == t(key));
        inside.map(|(_, name)| *name).collect()
    };
    assert_eq!(of(Key::ObjectParts), ["`cell`"]);
    assert_eq!(of(Key::ObjectRules), ["`glue`", "`Fast.bound`"]);
    assert_eq!(
        of(Key::ObjectVocabulary),
        ["`leg`", "`Fast`"],
        "made by Lean: left out"
    );
    assert_eq!(
        of(Key::ObjectTheorems),
        ["`leg.injective`", "`instNonempty`"]
    );
    let mut users = of(Key::ObjectUsers);
    users.sort_unstable();
    assert_eq!(users, ["`P.GridLike`", "`P.grid.other`", "`P.main`"]);
    assert!(text.contains("source of P.Grid.leg.injective"));
    assert!(!text.contains("source of P.Grid.glue"));
    assert!(text.contains("- `P.Basic` · 2"), "{text}");
    assert!(!text.contains(&*std::env::temp_dir().to_string_lossy()));
}
