use super::*;
use crate::mentions::Meaning;

#[path = "../tests/fixture/mod.rs"]
mod fixture;

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        use std::sync::atomic::{AtomicU32, Ordering};
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("foldout-store-{}-{n}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn small() -> (Folder, Store) {
    let dir = Folder::new();
    let path = dir.file("small.db");
    fixture::small().write(&path);
    let store = Store::open(&path).unwrap();
    (dir, store)
}

fn names(store: &Store, ids: &[DeclId]) -> Vec<String> {
    ids.iter()
        .map(|id| names::last_component(&store.brief(*id).unwrap().label).to_owned())
        .collect()
}

#[test]
fn meta_and_roots() {
    let (_dir, store) = small();
    let meta = store.meta();
    assert_eq!(meta.title(), "Primes of the form 4k + 3");
    assert_eq!(
        names(&store, &meta.roots),
        ["infinite_primes_three_mod_four"]
    );
    assert_eq!(meta.project, 30);
    assert_eq!(meta.library, 24);
    assert_eq!(meta.lean.as_deref(), Some("4.27.0"));
    assert_eq!(store.take_fault(), None);
}

#[test]
fn dependencies_come_in_the_default_order() {
    let (_dir, store) = small();
    let root = store.meta().roots[0];
    let children = store.children(root);
    assert_eq!(children.library.len(), 12);
    let briefs: Vec<_> = children
        .project
        .iter()
        .map(|id| store.brief(*id).unwrap())
        .collect();
    assert_eq!(briefs.len(), 6);
    for pair in briefs.windows(2) {
        let key = |b: &Brief| {
            (
                u64::MAX - b.dom_size,
                u64::MAX - b.downstream,
                b.display.clone(),
            )
        };
        assert!(key(&pair[0]) <= key(&pair[1]), "{pair:?}");
    }
    assert_eq!(briefs[0].label, "exists_new_prime_factor");
    // The statement mentions Nat and Nat.Prime only.
    let stated = store.uses(root).iter().filter(|l| l.in_statement).count();
    assert_eq!(stated, 2);
}

/// What the statement names, then the rest, instances last: docs/format.md, "Default order".
#[test]
fn library_names_of_the_statement_come_first() {
    let mut f = proof(&[
        ("P.main", "theorem", None, "True"),
        ("P.b", "theorem", None, "True"),
        ("P.a", "def", Some("instance"), "True"),
    ]);
    for (name, tag) in [
        ("AddMonoid.toZero", Some("instance")),
        ("And.intro", None),
        ("Nat.Coprime", Some("abbrev")),
        ("Real", Some("structure")),
        ("Real.instLT", Some("instance")),
        ("Zorn", None),
    ] {
        f.add(fixture::Decl {
            name: name.into(),
            kind: "def",
            tag,
            external: true,
            ..fixture::Decl::default()
        });
    }
    f.link(
        "P.main",
        &[
            "Zorn",
            "AddMonoid.toZero",
            "And.intro",
            "*Real.instLT",
            "*Real",
            "*Nat.Coprime",
            // The order between the steps of the proof stays the same.
            "*P.b",
            "P.a",
        ],
    );
    let (_dir, store) = open(&f);
    let children = store.children(store.meta().roots[0]);
    let display = |id: &DeclId| store.brief(*id).unwrap().display.clone();
    let library: Vec<String> = children.library.iter().map(display).collect();
    assert_eq!(
        library,
        [
            "Nat.Coprime",
            "Real",
            "Real.instLT",
            "And.intro",
            "Zorn",
            "AddMonoid.toZero",
        ]
    );
    assert_eq!(names(&store, &children.project), ["a", "b"]);
}

#[test]
fn details_hold_both_readings_and_the_twin() {
    let (_dir, store) = small();
    let id = store.find("Primes.exists_prime_factor").unwrap();
    let details = store.details(id).unwrap();
    assert_eq!(details.twin.as_deref(), Some("Nat.exists_prime_and_dvd"));
    assert!(store.brief(details.twin_id.unwrap()).unwrap().external);
    assert!(details.reading("fr").unwrap().text.starts_with("Soit"));
    assert!(details.reading("en").unwrap().text.starts_with("Let"));
    assert_eq!(details.reading("en").unwrap().origin, Origin::Auto);

    // French only: English readers get it, with its language.
    let id = store.find("Primes.prod_mod_four_eq_one").unwrap();
    assert_eq!(store.details(id).unwrap().reading("en").unwrap().lang, "fr");
    // Private name, found by its display name.
    let id = store.find("Primes.strong_induction_step").unwrap();
    let details = store.details(id).unwrap();
    assert!(details.reading("fr").is_none());
    assert_eq!(details.module, "Primes.Main");
}

#[test]
fn a_person_wins_over_a_model_and_the_rules() {
    let dir = Folder::new();
    let path = dir.file("a.db");
    fixture::small().write(&path);
    Connection::open(&path)
        .unwrap()
        .execute_batch(
            "INSERT INTO summary VALUES (1, 'fr', 'par une personne', 'human', 'Ada');
             INSERT INTO summary VALUES (1, 'fr', 'par un modèle', 'llm', NULL);
             INSERT INTO summary VALUES (1, 'en', 'by a model', 'llm', NULL);",
        )
        .unwrap();
    let details = Store::open(&path).unwrap().details(1).unwrap();
    let fr = details.reading("fr").unwrap();
    assert_eq!(
        (fr.origin, fr.reviewed_by.as_deref()),
        (Origin::Human, Some("Ada"))
    );
    assert_eq!(details.reading("en").unwrap().origin, Origin::Model);
}

#[test]
fn shortest_path_from_the_root() {
    let (_dir, store) = small();
    let roots = store.meta().roots;
    let id = store.find("Primes.mul_mod_four_eq_one").unwrap();
    let path = store.path_from_root(id, &roots).unwrap();
    assert_eq!(
        names(&store, &path),
        [
            "infinite_primes_three_mod_four",
            "exists_new_prime_factor",
            "exists_factor_three_mod_four",
            "strong_induction_step",
            "mul_mod_four_eq_one"
        ]
    );
    let library = store.find("Finset.prod_pos").unwrap();
    assert_eq!(store.path_from_root(library, &roots).unwrap().len(), 5);
    assert_eq!(store.path_from_root(roots[0], &roots).unwrap(), roots);
    assert_eq!(store.path_from_root(id, &[]), None);
}

#[test]
fn rankings() {
    let (_dir, store) = small();
    let pivotal = store.ranking(Ranking::Pivotal);
    assert!(!pivotal.fallback && !pivotal.ids.is_empty());
    let definitions = store.ranking(Ranking::Definitions);
    assert_eq!(names(&store, &definitions.ids)[0], "IsThreeMod");
    // Instances and constructors are not vocabulary.
    assert_eq!(definitions.total, 6);
    let twins = store.ranking(Ranking::Twins);
    assert_eq!(names(&store, &twins.ids), ["exists_prime_factor"]);
}

/// Names on screen, whole.
fn labels(store: &Store, ids: &[DeclId]) -> Vec<String> {
    let label = |id: &DeclId| store.brief(*id).unwrap().label.clone();
    ids.iter().map(label).collect()
}

/// A structure with a condition, two named statements, a chain of theorems.
fn backbone() -> fixture::Fixture {
    let mut f = fixture::Fixture::new("backbone");
    let atom = |s: &str| format!(r#"{{"t":"atom","s":"{s}"}}"#);
    let holds = |s: &str| format!(r#"{{"v":1,"binders":[],"concl":{}}}"#, atom(s));
    // Hypotheses, then the conclusion. `x : T` is a variable.
    let implies = |hypotheses: &[&str], conclusion: &str| {
        let binder = |h: &&str| match h.split_once(" : ") {
            Some((x, ty)) => format!(r#"{{"n":"{x}","ty":"{ty}","cls":"obj"}}"#),
            None => format!(r#"{{"n":"h","ty":"{h}","cls":"prop","p":{}}}"#, atom(h)),
        };
        let binders: Vec<String> = hypotheses.iter().map(binder).collect();
        let concl = atom(conclusion);
        format!(
            r#"{{"v":1,"binders":[{}],"concl":{concl}}}"#,
            binders.join(",")
        )
    };
    let mut add = |name: &str, kind: &'static str, tag, tree: Option<String>| {
        f.add(fixture::Decl {
            name: format!("T.{name}"),
            kind,
            tag,
            root: name == "main",
            tree,
            ..fixture::Decl::default()
        });
    };
    let field = r#"{"n":"pos","ty":"0 < n","cls":"prop"}"#;
    let constructor = format!(r#"{{"v":1,"binders":[{field}]}}"#);
    add("main", "theorem", None, Some(holds("1 = 1")));
    add("Scale", "inductive", Some("structure"), None);
    add("Scale.mk", "ctor", None, Some(constructor.clone()));
    add("Scale.pos", "theorem", None, Some(holds("0 < s.n")));
    // Not a structure: the theorem that bears the name of the argument is a theorem.
    add("Case", "inductive", None, None);
    add("Case.one", "ctor", None, Some(constructor));
    add("Case.pos", "theorem", None, Some(holds("0 < 1")));
    add("A", "def", None, None);
    add("B", "def", None, None);
    add("a_holds", "theorem", None, Some(holds("A")));
    add("from_a", "theorem", None, Some(implies(&["A"], "B")));
    add(
        "from_more",
        "theorem",
        None,
        Some(implies(&["∀ n, 0 < n", "A"], "B")),
    );
    add(
        "with_variable",
        "theorem",
        None,
        Some(implies(&["s : Scale", "A"], "B")),
    );
    add("no_name", "theorem", None, Some(implies(&["A"], "0 < 1")));
    add("other_name", "theorem", None, Some(implies(&["C"], "B")));
    add("proved", "theorem", Some("instance"), Some(holds("A")));
    add("deep.end", "theorem", None, None);
    add("other.end", "theorem", None, None);
    let links: [(&str, &[&str]); 12] = [
        ("Scale", &["Scale.mk"]),
        ("Scale.mk", &["Scale"]),
        ("Scale.pos", &["Scale"]),
        ("Case", &["Case.one"]),
        ("Case.one", &["Case"]),
        ("a_holds", &["*A", "Scale.pos"]),
        ("from_a", &["*A", "*B", "a_holds"]),
        ("from_more", &["*A", "*B"]),
        ("with_variable", &["*A", "*B", "*Scale"]),
        ("no_name", &["*A"]),
        ("other_name", &["*B", "deep.end"]),
        (
            "main",
            &[
                "from_a",
                "from_more",
                "with_variable",
                "no_name",
                "other_name",
                "proved",
                "Case.pos",
                "Case",
                "other.end",
            ],
        ),
    ];
    let full = |name: &str| match name.strip_prefix('*') {
        Some(name) => format!("*T.{name}"),
        None => format!("T.{name}"),
    };
    for (user, used) in links {
        let used: Vec<String> = used.iter().map(|name| full(name)).collect();
        let used: Vec<&str> = used.iter().map(String::as_str).collect();
        f.link(&full(user), &used);
    }
    f
}

fn limits(least: u64, most: Option<u64>) -> Limits {
    Limits {
        least,
        most,
        no_lemma: false,
    }
}

#[test]
fn the_backbone_can_leave_out_the_lemmas() {
    let dir = Folder::new();
    let path = dir.file("lemmas.db");
    let mut f = backbone();
    f.write(&path);
    assert!(!Backbone::read(&path).unwrap().has_lemmas());
    // The main theorem stays, whatever its author calls it.
    for (name, source) in [
        ("T.main", "lemma main : 1 = 1 := rfl"),
        ("T.from_a", "lemma from_a (h : A) : B := h"),
        ("T.no_name", "/-- A lemma. -/ theorem no_name : 0 < 1 := h"),
    ] {
        f.get(name).source = Some(source.into());
    }
    let path = dir.file("with.db");
    f.write(&path);
    let backbone = Backbone::read(&path).unwrap();
    assert!(backbone.has_lemmas());
    let store = Store::open(&path).unwrap();
    let names = |no_lemma: bool| -> HashSet<String> {
        let limits = Limits {
            no_lemma,
            ..Limits::default()
        };
        let list = backbone.list(Part::All, Order::Own, limits);
        let name = |entry: &Entry| store.brief(entry.id).unwrap().display.clone();
        list.iter().map(name).collect()
    };
    let out: Vec<String> = names(false).difference(&names(true)).cloned().collect();
    assert_eq!(out, ["T.from_a"]);
}

#[test]
fn the_backbone_holds_the_theorems() {
    let dir = Folder::new();
    let path = dir.file("backbone.db");
    backbone().write(&path);
    let backbone = Backbone::read(&path).unwrap();
    let store = Store::open(&path).unwrap();
    store.meta();
    let list = |part: Part, order: Order, least: u64| {
        let ids: Vec<DeclId> = backbone
            .list(part, order, limits(least, None))
            .iter()
            .map(|e| e.id)
            .collect();
        labels(&store, &ids)
    };
    let sorted = |part: Part| {
        let mut names = list(part, Order::Own, 0);
        names.sort();
        names
    };
    let all = list(Part::All, Order::Own, 0);
    assert_eq!(all.len(), 11, "{all:?}");
    // Read in the definition of the structure, where nothing is proved.
    assert!(!all.contains(&"Scale.pos".to_owned()));
    assert!(all.contains(&"Case.pos".to_owned()), "{all:?}");
    assert_eq!(all[0], "main");
    // No variable, and a name known in the proof on both sides.
    assert_eq!(sorted(Part::Links), ["from_a", "from_more"]);
    // `a_holds` uses a condition of `Scale` only: not a theorem.
    let bricks = sorted(Part::Bricks);
    assert!(bricks.contains(&"a_holds".to_owned()), "{bricks:?}");
    for resting in ["main", "from_a", "other_name"] {
        assert!(!bricks.contains(&resting.to_owned()), "{resting}");
    }
    assert_eq!(bricks.len(), 8);
    // The minimum applies to the number that sorts the list.
    assert_eq!(list(Part::All, Order::Serves, 2), ["a_holds", "deep.end"]);
    assert_eq!(list(Part::All, Order::Rests, 9), ["main"]);
    assert!(list(Part::Links, Order::Own, 1000).is_empty());
    let alike = |part: Part| {
        let list = backbone.list(part, Order::Own, Limits::default());
        list.iter().filter(|entry| entry.alike).count()
    };
    // `deep.end` and `other.end`. `Case.pos` stands alone: the other one is left out.
    assert_eq!((alike(Part::All), alike(Part::Links)), (2, 0));
}

/// Sorted by each count, whole order.
#[test]
fn the_backbone_is_sorted_by_the_count_asked_for() {
    let dir = Folder::new();
    let path = dir.file("sorted.db");
    backbone().write(&path);
    let backbone = Backbone::read(&path).unwrap();
    let store = Store::open(&path).unwrap();
    let counts = |order: Order, count: fn(&Brief) -> u64| {
        let ids = backbone
            .list(Part::All, order, Limits::default())
            .into_iter()
            .map(|e| e.id);
        let counts: Vec<u64> = ids.map(|id| count(&store.brief(id).unwrap())).collect();
        assert!(counts.is_sorted_by(|a, b| a >= b), "{order:?} {counts:?}");
        assert!(counts.first() > counts.last(), "{order:?} {counts:?}");
        counts.len()
    };
    assert_eq!(counts(Order::Own, |b| b.dom_size), 11);
    assert_eq!(counts(Order::Serves, |b| b.downstream), 11);
    assert_eq!(counts(Order::Rests, |b| b.upstream), 11);
}

/// The maximum is about what is under a theorem, whatever sorts the list.
#[test]
fn the_backbone_leaves_out_what_rests_on_too_much() {
    let dir = Folder::new();
    let path = dir.file("most.db");
    backbone().write(&path);
    let backbone = Backbone::read(&path).unwrap();
    let store = Store::open(&path).unwrap();
    let under = |id: DeclId| store.brief(id).unwrap().upstream;
    for order in [Order::Own, Order::Serves, Order::Rests] {
        let all = backbone.list(Part::All, order, Limits::default());
        for most in [0, 1, 2, 5, 1000] {
            let kept = backbone.list(Part::All, order, limits(0, Some(most)));
            let kept: Vec<DeclId> = kept.iter().map(|e| e.id).collect();
            let expected = all.iter().map(|e| e.id).filter(|id| under(*id) <= most);
            assert_eq!(kept, expected.collect::<Vec<_>>(), "{order:?} {most}");
        }
    }
    let count = |least, most| {
        backbone
            .list(Part::All, Order::Serves, limits(least, most))
            .len()
    };
    assert!(count(0, Some(1)) < count(0, None));
    assert!(count(2, Some(1000)) < count(0, Some(1000)), "both limits");
}

/// The arguments of a structure come before its fields, and are not conditions.
#[test]
fn a_field_is_told_from_an_argument() {
    let tree = |names: &[&str]| -> serde_json::Value {
        let binders = names
            .iter()
            .map(|n| serde_json::json!({"n": n, "cls": "obj"}));
        serde_json::json!({"binders": binders.collect::<Vec<_>>()})
    };
    let fields = |names: &[&str], shared| fields_of("T.Cover.mk", &tree(names), shared);
    assert_eq!(fields(&["card", "pos"], 1), ["T.Cover.pos"]);
    // Lean renames a field that would hide an argument.
    assert_eq!(
        fields(&["leg", "leg_1", "x_1"], 1),
        ["T.Cover.leg", "T.Cover.x_1"]
    );
    assert_eq!(fields(&["a"], 3), Vec::<String>::new());
}

/// Without the trees, nothing tells what a statement links.
#[test]
fn a_file_without_trees_says_so() {
    let dir = Folder::new();
    let path = dir.file("trees.db");
    backbone().write(&path);
    assert!(Backbone::read(&path).unwrap().has_trees);
    let conn = Connection::open(&path).unwrap();
    conn.execute("UPDATE decl SET statement_json = NULL", [])
        .unwrap();
    drop(conn);
    let backbone = Backbone::read(&path).unwrap();
    assert!(!backbone.has_trees);
    assert!(
        backbone
            .list(Part::Links, Order::Own, Limits::default())
            .is_empty()
    );
    assert!(
        !backbone
            .list(Part::All, Order::Own, Limits::default())
            .is_empty()
    );
}

/// Its variables are unknown: each name can be one.
#[test]
fn a_tree_that_cannot_be_read_gives_no_link() {
    let dir = Folder::new();
    let path = dir.file("deep.db");
    backbone().write(&path);
    let conn = Connection::open(&path).unwrap();
    let deep = ["[".repeat(200), "]".repeat(200)].concat();
    let sql = "UPDATE decl SET statement_json = ?1 WHERE display = 'T.from_a'";
    assert_eq!(conn.execute(sql, [deep]).unwrap(), 1);
    drop(conn);
    let store = Store::open(&path).unwrap();
    let details = |name| store.details(store.find(name).unwrap()).unwrap();
    assert!(details("T.from_a").mentions.find("A → B").is_empty());
    assert!(!details("T.from_more").mentions.find("A → B").is_empty());
}

/// `L.map` in the statement of `TP.map`: the theorem cannot be meant. A definition can.
#[test]
fn a_theorem_with_the_name_of_a_field_links_the_field() {
    let dir = Folder::new();
    let path = dir.file("same-end.db");
    let mut f = fixture::Fixture::new("same-end");
    let mut add = |name: &str, kind: &'static str, root| {
        f.add(fixture::Decl {
            name: name.to_owned(),
            kind,
            root,
            ..fixture::Decl::default()
        });
    };
    add("T.TP.map", "theorem", true);
    add("T.Codec.map", "def", false);
    add("T.Layout.map", "def", false);
    f.link("T.TP.map", &["*T.Layout.map", "T.Codec.map"]);
    f.link("T.Codec.map", &["*T.Layout.map"]);
    f.write(&path);
    let store = Store::open(&path).unwrap();
    let count = |name| {
        let details = store.details(store.find(name).unwrap()).unwrap();
        details.mentions.find("TP (l.map f)").len()
    };
    assert_eq!((count("T.TP.map"), count("T.Codec.map")), (1, 0));
}

/// `{` opens a set in the reading of a type, made from its constructor, and an argument in its
/// signature.
#[test]
fn a_sign_of_a_constructor_is_not_looked_for_in_the_type() {
    let dir = Folder::new();
    let path = dir.file("signs.db");
    let mut f = fixture::Fixture::new("signs");
    let mut add = |name: &str, kind: &'static str, tag, tree: &str| {
        f.add(fixture::Decl {
            name: name.to_owned(),
            kind,
            tag,
            root: name == "T.main",
            external: !name.starts_with("T."),
            tree: Some(tree.to_owned()),
            doc: Some(format!("About {name}.")),
            ..fixture::Decl::default()
        });
    };
    add("T.main", "theorem", None, "{}");
    let price = r#"{"signs":{"ℝ":"Real"," | ":null}}"#;
    add("T.Price", "inductive", Some("structure"), price);
    let field = r#"{"binders":[{"n":"zero","ty":"W {a} = 0","bi":"explicit","cls":"prop"}],
        "signs":{"{":"Single","ℝ":"Real"," = ":"Gone"}}"#;
    add("T.Price.mk", "ctor", None, field);
    add("Real", "def", None, "{}");
    add("Single", "def", None, "{}");
    f.link("T.main", &["*T.Price"]);
    f.link("T.Price", &["T.Price.mk", "Real"]);
    f.link("T.Price.mk", &["*Single", "*Real", "T.Price"]);
    f.write(&path);
    let store = Store::open(&path).unwrap();
    let details = store.details(store.find("T.Price").unwrap()).unwrap();
    let shown = |mentions: &Mentions, lean: &str| -> Vec<String> {
        let name = |(_, meaning)| match meaning {
            Meaning::Declaration(m) => store.brief(m.id).unwrap().display.clone(),
            Meaning::Condition => "condition".to_owned(),
            Meaning::Language(_) => "language".to_owned(),
        };
        mentions.meanings(lean).into_iter().map(name).collect()
    };
    let text = "zero : W {a} = ℝ | b";
    assert_eq!(
        shown(&details.mentions, text),
        ["condition", "Single", "Real"]
    );
    assert_eq!(shown(&details.printed_mentions, text), ["Real"]);
    // The comment of the library alone.
    let doc = |name: &str| {
        store
            .brief(store.find(name).unwrap())
            .unwrap()
            .library_doc
            .clone()
    };
    assert_eq!(doc("Real").as_deref(), Some("About Real."));
    assert_eq!(doc("T.Price"), None);
}

/// `x` names a condition in one place and a number in another. In a file made before `signs`,
/// `insert` can be `Insert.insert`.
#[test]
fn a_name_of_a_condition_has_one_meaning() {
    let dir = Folder::new();
    let conditions = |file: &str, signs: &str| {
        let path = dir.file(file);
        let mut f = fixture::Fixture::new("conditions");
        let binder = |name: &str, class: &str| {
            format!(r#"{{"n":"{name}","ty":"T","bi":"explicit","cls":"{class}"}}"#)
        };
        let binders = [
            binder("hu", "prop"),
            binder("insert", "prop"),
            binder("u", "obj"),
            binder("x", "prop"),
            binder("x", "obj"),
            binder("y", "obj"),
            binder("y", "prop"),
        ];
        let tree = format!(r#"{{"binders":[{}]{signs}}}"#, binders.join(","));
        for (name, tree) in [("T.main", tree), ("Insert.insert", "{}".to_owned())] {
            f.add(fixture::Decl {
                name: name.to_owned(),
                kind: "theorem",
                root: name == "T.main",
                external: name != "T.main",
                tree: Some(tree),
                ..fixture::Decl::default()
            });
        }
        f.write(&path);
        let store = Store::open(&path).unwrap();
        let details = store.details(store.find("T.main").unwrap()).unwrap();
        let text = "hu insert u x y";
        let meanings = details.mentions.meanings(text).into_iter();
        let names: Vec<_> = meanings.map(|(range, _)| &text[range]).collect();
        names.join(" ")
    };
    assert_eq!(conditions("old.db", ""), "hu");
    assert_eq!(
        conditions("new.db", r#","signs":{" = ":"Eq"}"#),
        "hu insert"
    );
    let shared = r#","signs":{"insert":null}"#;
    assert_eq!(conditions("shared.db", shared), "hu");
}

/// What a reading names, and where it leads.
#[test]
fn a_reading_leads_to_what_it_names() {
    let dir = Folder::new();
    let path = dir.file("mentions.db");
    backbone().write(&path);
    let store = Store::open(&path).unwrap();
    store.meta();
    let found = |name: &str, lean: &str| {
        let details = store.details(store.find(name).unwrap()).unwrap();
        let ids: Vec<DeclId> = details
            .mentions
            .find(lean)
            .iter()
            .map(|(_, m)| m.id)
            .collect();
        labels(&store, &ids)
    };
    assert_eq!(found("T.from_a", "A → B"), ["A", "B"]);
    // Used in the proof alone, not in the statement that is read.
    assert!(found("T.from_a", "a_holds").is_empty());
    // A variable of the statement.
    assert!(found("T.with_variable", "s").is_empty());
    assert_eq!(found("T.with_variable", "s : Scale"), ["Scale"]);
    // A type is read through its constructor.
    assert!(found("T.Scale", "pos, Scale").is_empty());
    assert!(found("T.A", "A").is_empty());
}

#[test]
fn outline_covers_every_project_declaration() {
    let (_dir, store) = small();
    let mut stack = store.dominated(None);
    assert_eq!(
        names(&store, &stack[..1]),
        ["infinite_primes_three_mod_four"]
    );
    let mut seen = 0;
    while let Some(id) = stack.pop() {
        seen += 1;
        stack.extend(store.dominated(Some(id)));
    }
    assert_eq!(seen, store.meta().project);
}

#[test]
fn search_ranks_whole_names_first() {
    let (_dir, store) = small();
    let found = store.search("euclidnumber");
    let list = names(&store, &found.ids);
    assert_eq!(list[0], "euclidNumber");
    assert_eq!(found.total, 4);
    assert_eq!(store.search("euclid POS").total, 1);
    // `_` and `%` are plain characters.
    assert_eq!(store.search("%").total, 0);
    assert!(store.search("mod_four").total > 3);
    assert_eq!(store.search("  ").total, 0);
    // The names that end with the word, then the proof before the library,
    // then those where only the namespace holds it.
    let mixed = store.search("prime");
    let list = names(&store, &mixed.ids);
    let exact = list
        .iter()
        .take_while(|name| *name == "prime" || *name == "Prime");
    assert_eq!(exact.count(), 2);
    let externals: Vec<bool> = mixed.ids[2..]
        .iter()
        .zip(&list[2..])
        .filter(|(_, name)| name.to_lowercase().contains("prime"))
        .map(|(id, _)| store.brief(*id).unwrap().external)
        .collect();
    assert!(externals.is_sorted() && externals.contains(&true));
}

#[test]
fn comments_are_searched_and_cut_around_the_words() {
    let mut f = fixture::Fixture::new("comments");
    let long = format!(
        "{}the Éléments of\n a tiny WIDTH {}",
        "before ".repeat(30),
        "after ".repeat(60)
    );
    for (name, doc, external) in [
        ("T.main", None, false),
        ("T.far", Some(long.as_str()), false),
        ("T.width", Some("About the bandwidth."), false),
        ("T.end", Some("The width."), false),
        ("Lib.width", Some("The width of the library."), true),
    ] {
        f.add(fixture::Decl {
            name: name.into(),
            kind: "theorem",
            root: name == "T.main",
            external,
            doc: doc.map(str::to_owned),
            ..fixture::Decl::default()
        });
    }
    f.link("T.main", &["T.far", "T.width", "T.end"]);
    let (_dir, store) = open(&f);
    let found = |text: &str| {
        let told = store.search_comments(text);
        assert_eq!(told.total, told.hits.len());
        told.hits
    };
    let list = |text: &str| {
        names(
            &store,
            &found(text).iter().map(|h| h.id).collect::<Vec<_>>(),
        )
    };
    // The word inside another one comes last. The library is left out.
    assert_eq!(list("width"), ["far", "end", "width"]);
    assert_eq!(list("éléments Width"), ["far"]);
    // The name can hold a part of the words, not all of them.
    assert_eq!(list("end width"), ["end"]);
    assert!(list("far").is_empty() && list("T wi").is_empty() && list(" ").is_empty());
    let hit = found("width").remove(0);
    let chars: Vec<char> = hit.text.chars().collect();
    let words: Vec<String> = hit
        .words
        .iter()
        .map(|w| chars[w.clone()].iter().collect())
        .collect();
    assert_eq!(words, ["WIDTH"]);
    assert!(hit.text.starts_with('…') && hit.text.ends_with('…') && chars.len() < 155);
    assert!(
        hit.text.contains("the Éléments of a tiny WIDTH after"),
        "{}",
        hit.text
    );
    assert_eq!(found("bandwidth about")[0].words, [0..5, 10..19]);
    // The longest word is shown. The letter is marked where it is a word.
    let hit = found("a width").remove(0);
    let chars: Vec<char> = hit.text.chars().collect();
    let words: Vec<String> = hit
        .words
        .iter()
        .map(|w| chars[w.clone()].iter().collect())
        .collect();
    assert_eq!(words, ["a", "WIDTH"], "{}", hit.text);
}

/// A namespace that holds the word by accident does not hide the names that are about it.
#[test]
fn a_match_in_the_namespace_comes_last() {
    let mut f = fixture::Fixture::new("namespace");
    let names_of_the_proof = ["Covering.root", "Covering.a", "Covering.ringed"];
    for name in names_of_the_proof {
        f.add(fixture::Decl {
            name: name.into(),
            kind: "theorem",
            root: name == "Covering.root",
            ..fixture::Decl::default()
        });
    }
    f.add(fixture::Decl {
        name: "Real.instRing".into(),
        kind: "def",
        external: true,
        ..fixture::Decl::default()
    });
    let (_dir, store) = open(&f);
    let found = store.search("ring");
    assert_eq!(
        names(&store, &found.ids),
        ["ringed", "instRing", "a", "root"]
    );
}

/// The screen leaves out the namespace of the main theorem: a match there explains nothing.
#[test]
fn a_match_that_the_screen_hides_comes_last() {
    let theorem = |name| (name, "theorem", None, "True");
    let mut f = proof(&[
        theorem("Theory.ABC.abc"),
        theorem("Theory.ABC.Seed"),
        theorem("Theory.ABC.abc.variants.bound"),
        // Shown whole: another name ends with the same word.
        theorem("Theory.ABC.Scale"),
        theorem("Theory.Tensor.Scale"),
    ]);
    f.add(fixture::Decl {
        name: "Mathlib.Abc.x".into(),
        kind: "def",
        external: true,
        ..fixture::Decl::default()
    });
    let (_dir, store) = open(&f);
    store.meta();
    let found = store.search("abc");
    let label = |id: &DeclId| store.brief(*id).unwrap().label.clone();
    assert_eq!(
        found.ids.iter().map(label).collect::<Vec<_>>(),
        [
            "abc",
            "Theory.ABC.Scale",
            "abc.variants.bound",
            "Mathlib.Abc.x",
            "Seed",
        ]
    );
}

/// More names of the proof than the list shows, and one library name typed exactly.
#[test]
fn an_exact_library_name_is_listed_first() {
    let mut f = fixture::Fixture::new("exact");
    for i in 0..SEARCH_SHOWN + 20 {
        f.add(fixture::Decl {
            name: format!("P.ring{i}"),
            kind: "theorem",
            root: i == 0,
            ..fixture::Decl::default()
        });
    }
    for name in ["Ring", "Other.Ring", "Ringed"] {
        f.add(fixture::Decl {
            name: name.into(),
            kind: "def",
            external: true,
            ..fixture::Decl::default()
        });
    }
    let (_dir, store) = open(&f);
    let found = store.search("Ring");
    assert_eq!(
        (found.total, found.ids.len()),
        (SEARCH_SHOWN + 23, SEARCH_SHOWN)
    );
    let name = |i: usize| store.brief(found.ids[i]).unwrap().display.clone();
    assert_eq!(
        [name(0), name(1), name(2)],
        ["Ring", "Other.Ring", "P.ring0"]
    );
}

#[test]
fn unreadable_files_are_explained() {
    let dir = Folder::new();
    let file = |name: &str, bytes: &[u8]| {
        let path = dir.file(name);
        std::fs::write(&path, bytes).unwrap();
        path
    };
    let open = |path: &Path| Store::open(path).err().unwrap();
    assert!(matches!(open(&dir.file("nothing.db")), OpenError::NotFound));
    assert!(matches!(open(&file("empty", b"")), OpenError::NotDatabase));
    assert!(matches!(
        open(&file("text.db", b"a text file, longer than a header")),
        OpenError::NotDatabase
    ));
    let mut broken = b"SQLite format 3\0".to_vec();
    broken.extend([7u8; 4000]);
    assert!(matches!(
        open(&file("broken.db", &broken)),
        OpenError::NotDatabase | OpenError::Damaged
    ));

    // A copy that was interrupted.
    let whole = dir.file("whole.db");
    fixture::small().write(&whole);
    let bytes = std::fs::read(&whole).unwrap();
    for len in [50, 100, 4096, bytes.len() / 2, bytes.len() - 4096] {
        let cut = open(&file("cut.db", &bytes[..len]));
        assert_eq!(cut, OpenError::Damaged, "{len} of {} bytes", bytes.len());
    }

    let other = dir.file("other.db");
    Connection::open(&other)
        .unwrap()
        .execute_batch("CREATE TABLE t (x)")
        .unwrap();
    assert!(matches!(open(&other), OpenError::NotAtlas("meta")));

    let path = dir.file("newer.db");
    let mut newer = fixture::small();
    newer.version = "2".into();
    newer.write(&path);
    assert!(matches!(open(&path), OpenError::Version(v) if v == "2"));

    // The table is there: only its row is missing.
    fixture::small().write(&path);
    let edit = Connection::open(&path).unwrap();
    edit.execute("DELETE FROM meta WHERE key = 'format_version'", [])
        .unwrap();
    drop(edit);
    assert_eq!(open(&path), OpenError::NoVersion);

    fixture::Fixture::new("Empty").write(&path);
    assert!(matches!(open(&path), OpenError::Empty));
    for error in [
        OpenError::NotAtlas("dep"),
        OpenError::Version("9".into()),
        OpenError::Unsaved("a.db-wal".into()),
        OpenError::Read("x".into()),
        OpenError::Query("x".into()),
    ] {
        assert!(!error.message().contains('{'));
    }
}

#[test]
fn a_damaged_file_gives_what_it_can() {
    let dir = Folder::new();
    let path = dir.file("cut.db");
    fixture::small().write(&path);
    let mut bytes = std::fs::read(&path).unwrap();
    let len = bytes.len();
    bytes[len / 2..].fill(0xAA);
    std::fs::write(&path, bytes).unwrap();
    let store = Store::open(&path).unwrap();
    let meta = store.meta();
    for id in 1..=60 {
        let _ = (store.details(id), store.uses(id), store.used_by(id));
    }
    for ranking in [Ranking::Pivotal, Ranking::Definitions, Ranking::Twins] {
        let _ = store.ranking(ranking);
    }
    let _ = (store.search("a"), store.path_from_root(5, &meta.roots));
    assert_eq!(store.take_fault(), Some(OpenError::Damaged));
}

/// Every page of the file, zeroed in turn. A list is right or it is an error.
#[test]
fn a_damaged_page_never_gives_a_false_list() {
    let dir = Folder::new();
    let path = dir.file("page.db");
    fixture::small().write(&path);
    let bytes = std::fs::read(&path).unwrap();
    let rankings = [Ranking::Pivotal, Ranking::Definitions, Ranking::Twins];
    let right = rankings.map(|ranking| Store::rank(&path, ranking).unwrap().ids);
    let mut errors = 0;
    for page in 1..bytes.len() / 4096 {
        let mut damaged = bytes.clone();
        damaged[page * 4096..(page + 1) * 4096].fill(0);
        std::fs::write(&path, damaged).unwrap();
        for (ranking, right) in rankings.into_iter().zip(&right) {
            match Store::rank(&path, ranking) {
                Ok(ranked) => assert_eq!(ranked.ids, *right, "page {page}, {ranking:?}"),
                Err(error) => {
                    assert_eq!(error, OpenError::Damaged, "page {page}, {ranking:?}");
                    errors += 1;
                }
            }
        }
    }
    assert!(errors > 3, "{errors}");
    std::fs::remove_file(&path).unwrap();
    let gone = Store::rank(&path, Ranking::Twins).err();
    assert_eq!(gone, Some(OpenError::NotFound));
}

/// Without statement hashes, nothing was compared with the library.
#[test]
fn twins_know_if_a_comparison_took_place() {
    let mut f = fixture::small();
    let twin = f.get("Primes.exists_prime_factor");
    twin.twin = None;
    let (_dir, store) = open(&f);
    let twins = store.ranking(Ranking::Twins);
    assert!(twins.ids.is_empty() && twins.compared);
    f.get("Primes.exists_prime_factor").hash = None;
    // The hash of a library declaration tells nothing.
    f.get("Nat.mul_mod").hash = Some("00c0ffee00c0ffee".into());
    let (_dir, store) = open(&f);
    assert!(!store.ranking(Ranking::Twins).compared);
    assert_eq!(store.take_fault(), None);
}

#[test]
fn a_proved_instance_is_known_as_such() {
    let mut f = proof(&[("P.main", "theorem", None, "True")]);
    for (name, kind) in [("P.shown", "theorem"), ("P.made", "def")] {
        f.add(fixture::Decl {
            name: name.into(),
            kind,
            tag: Some("instance"),
            ..fixture::Decl::default()
        });
    }
    let (_dir, store) = open(&f);
    let brief = |name: &str| store.brief(store.find(name).unwrap()).unwrap();
    for (name, proved) in [("P.shown", true), ("P.made", false)] {
        assert_eq!(brief(name).kind, Kind::Instance);
        assert_eq!(brief(name).proved, proved, "{name}");
    }
}

#[test]
fn missing_values_and_no_root() {
    let dir = Folder::new();
    let path = dir.file("odd.db");
    fixture::odd().write(&path);
    let store = Store::open(&path).unwrap();
    let bare = store.details(store.find("Odd.bare").unwrap()).unwrap();
    assert_eq!(bare.brief.kind, Kind::Other);
    assert!(bare.line.is_none() && bare.statement.is_none() && bare.source.is_none());
    let root = store.meta().roots[0];
    let axioms = store.details(root).unwrap().axioms.unwrap();
    assert!(axioms.contains(&"sorryAx".to_owned()));

    let mut f = fixture::small();
    f.decls[0].root = false;
    f.betweenness = false;
    f.write(&path);
    drop(store);
    let store = Store::open(&path).unwrap();
    assert!(store.meta().roots.is_empty());
    let pivotal = store.ranking(Ranking::Pivotal);
    assert!(pivotal.fallback && !pivotal.ids.is_empty());
    assert_eq!(store.take_fault(), None);
}

#[test]
fn a_locked_file_opens_and_is_left_alone() {
    let dir = Folder::new();
    let path = dir.file("locked.db");
    fixture::small().write(&path);
    let before = std::fs::read(&path).unwrap();
    // An exclusive lock stands for a share where locking fails.
    let writer = Connection::open(&path).unwrap();
    writer.execute_batch("BEGIN EXCLUSIVE").unwrap();
    let store = Store::open(&path).unwrap();
    assert_eq!(store.meta().roots.len(), 1);
    drop((store, writer));
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let left: Vec<_> = std::fs::read_dir(&dir.0).unwrap().collect();
    assert_eq!(left.len(), 1, "{left:?}");
}

/// Names in a folder, sorted.
fn listing(folder: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(folder).unwrap();
    let mut names: Vec<String> = entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// SQLite would write two files beside an atlas in WAL mode.
#[test]
fn an_atlas_in_wal_mode_leaves_nothing_behind() {
    let dir = Folder::new();
    let path = dir.file("wal.db");
    fixture::small().write(&path);
    let writer = Connection::open(&path).unwrap();
    writer.pragma_update(None, "journal_mode", "WAL").unwrap();
    writer.close().unwrap();
    let before = std::fs::read(&path).unwrap();
    assert_eq!(before[18..20], [2, 2]);
    assert_eq!(listing(&dir.0), ["wal.db"]);

    let store = Store::open(&path).unwrap();
    assert_eq!(store.meta().project, 30);
    assert_eq!(store.conn.path(), Some(""), "in memory");
    assert!(!store.ranking(Ranking::Definitions).ids.is_empty());
    assert_eq!(store.take_fault(), None);
    assert_eq!(listing(&dir.0), ["wal.db"]);
    drop(store);
    assert_eq!(std::fs::read(&path).unwrap(), before);

    // Changes that are not in the file yet: older contents would be shown as the current ones.
    let writer = Connection::open(&path).unwrap();
    writer
        .execute("UPDATE meta SET value = 'New' WHERE key = 'title'", [])
        .unwrap();
    let refused = Store::open(&path).err();
    assert_eq!(refused, Some(OpenError::Unsaved("wal.db-wal".into())));
    writer.close().unwrap();
    assert_eq!(Store::open(&path).unwrap().meta().title(), "New");
}

#[test]
fn old_copies_are_removed_and_nothing_else() {
    let dir = Folder::new();
    // Above the largest process number of Linux and of Windows in practice.
    let gone = 4_000_000_001u32;
    let running = std::process::id();
    let mut kept = vec![
        "foldout-notes.db".to_owned(),
        "foldout-1.db".into(),
        "foldout-12-a.db".into(),
        "foldout-12-0.db.bak".into(),
        "foldout-12-0.db-journal".into(),
        "my-foldout-12-0.db".into(),
        "foldout-99999999999-0.db".into(),
        "atlas.db".into(),
        // Right name, but not a database.
        format!("foldout-{gone}-7.db"),
        format!("foldout-{gone}-7.db-wal"),
    ];
    if cfg!(target_os = "linux") {
        kept.push(format!("foldout-{running}-0.db"));
        kept.push(format!("foldout-{running}-0.db-shm"));
    }
    for name in &kept {
        std::fs::write(
            dir.file(name),
            if name.contains("-7.db") { "text" } else { "" },
        )
        .unwrap();
    }
    for name in [
        format!("foldout-{running}-0.db"),
        format!("foldout-{gone}-0.db"),
        format!("foldout-{gone}-12.db"),
    ] {
        fixture::small().write(&dir.file(&name));
    }
    for name in [
        format!("foldout-{gone}-0.db-shm"),
        format!("foldout-{gone}-0.db-wal"),
        // Its database went first.
        format!("foldout-{gone}-3.db-shm"),
    ] {
        std::fs::write(dir.file(&name), "").unwrap();
    }
    // A folder with the name of a copy.
    let folder = format!("foldout-{gone}-8.db");
    std::fs::create_dir(dir.file(&folder)).unwrap();
    kept.push(folder);

    remove_old_copies(&dir.0);
    kept.sort();
    assert_eq!(listing(&dir.0), kept);
    remove_old_copies(&dir.file("missing"));
}

/// Load check: `cargo test --release -- --ignored --nocapture load`.
#[test]
#[ignore = "builds a file of 60,000 declarations"]
fn load() {
    use std::time::Instant;
    let dir = Folder::new();
    let path = dir.file("large.db");
    let start = Instant::now();
    fixture::large(60_000, 500_000).write(&path);
    let size = std::fs::metadata(&path).unwrap().len();
    println!("written in {:?}, {} MB", start.elapsed(), size >> 20);

    let time = |label: &str, max_ms: u128, f: &mut dyn FnMut()| {
        let start = Instant::now();
        f();
        let spent = start.elapsed();
        println!("{label:<28} {spent:?}");
        assert!(spent.as_millis() < max_ms, "{label}: {spent:?}");
    };
    let mut store = None;
    time("open", 200, &mut || {
        store = Some(Store::open(&path).unwrap())
    });
    let store = store.unwrap();
    let mut roots = Vec::new();
    time("meta", 200, &mut || roots = store.meta().roots);
    time("children of the root", 200, &mut || {
        assert!(store.children(roots[0]).project.len() > 300);
    });
    time("details, uses, used by", 100, &mut || {
        store.details(20).unwrap();
        assert!(store.used_by(20).len() > 500);
        store.uses(20);
    });
    for target in [20, 5_000, 59_999] {
        time("path from the root", 1500, &mut || {
            assert!(store.path_from_root(target, &roots).is_some());
        });
    }
    time("search, many matches", 500, &mut || {
        assert!(store.search("norm").cut);
    });
    time("search, one match", 200, &mut || {
        assert_eq!(store.search("_31415").total, 1);
    });
    time("outline, top", 200, &mut || {
        store.dominated(Some(roots[0]));
    });
    for ranking in [Ranking::Pivotal, Ranking::Definitions, Ranking::Twins] {
        time("ranking, in the background", 5000, &mut || {
            assert!(!store.ranking(ranking).ids.is_empty());
        });
    }
    assert_eq!(store.take_fault(), None);
}

#[test]
fn terms_follow_the_statement_then_whole_definitions() {
    let mut f = fixture::Fixture::new("terms");
    let mut add = |name: &str, kind: &'static str, tag: Option<&'static str>, external: bool| {
        f.add(fixture::Decl {
            name: name.into(),
            kind,
            tag,
            external,
            root: name == "P.main",
            module: "P".into(),
            fr: Some(format!("lecture de {name}")),
            ..fixture::Decl::default()
        });
    };
    add("P.main", "theorem", None, false);
    add("P.Good", "def", None, false);
    add("P.Plane", "def", Some("abbrev"), false);
    add("P.Shape", "inductive", Some("structure"), false);
    add("P.Shape.mk", "ctor", None, false);
    add("P.Field", "def", None, false);
    add("P.onlyInProof", "def", None, false);
    add("P.lemma", "theorem", None, false);
    add("Nat", "inductive", None, true);
    f.link("P.main", &["*P.Good", "*Nat", "P.onlyInProof", "P.lemma"]);
    // The body of a definition counts, a cycle between type and constructor ends.
    f.link("P.Good", &["P.Plane", "*P.Shape", "P.lemma"]);
    f.link("P.Shape", &["*P.Shape.mk"]);
    f.link("P.Shape.mk", &["*P.Shape", "*P.Field"]);
    let dir = Folder::new();
    let path = dir.file("terms.db");
    f.write(&path);
    let store = Store::open(&path).unwrap();
    let terms = |name: &str| -> Vec<String> {
        let ids = store.terms(store.find(name).unwrap()).list;
        assert!(ids.iter().all(|t| t.readings.len() == 1));
        let mut found = names(&store, &ids.iter().map(|t| t.id).collect::<Vec<_>>());
        found[1.min(ids.len())..].sort();
        found
    };
    assert_eq!(terms("P.main"), ["Good", "Field", "Plane", "Shape"]);
    assert_eq!(terms("P.Shape"), ["Field"]);
    assert!(terms("P.lemma").is_empty());
}

/// Declarations of a proof whose root is the first one.
fn proof(names: &[(&str, &'static str, Option<&'static str>, &str)]) -> fixture::Fixture {
    let mut f = fixture::Fixture::new("proof");
    for (i, (name, kind, tag, statement)) in names.iter().enumerate() {
        f.add(fixture::Decl {
            name: (*name).into(),
            kind,
            tag: *tag,
            root: i == 0,
            module: "P".into(),
            statement: Some((*statement).into()),
            ..fixture::Decl::default()
        });
    }
    f
}

fn open(f: &fixture::Fixture) -> (Folder, Store) {
    let dir = Folder::new();
    let path = dir.file("proof.db");
    f.write(&path);
    let store = Store::open(&path).unwrap();
    (dir, store)
}

#[test]
fn title_and_presentation_follow_the_language() {
    let mut f = fixture::small();
    f.meta(&[
        ("title.fr", "Nombres premiers"),
        ("about", " Primes never end. "),
        ("about.fr", "Les nombres premiers ne s'arrêtent jamais."),
        ("about.de", "  "),
    ]);
    let (_dir, store) = open(&f);
    let meta = store.meta();
    assert_eq!(meta.title.get("fr"), Some("Nombres premiers"));
    assert_eq!(meta.title.get("en"), Some("Primes of the form 4k + 3"));
    let fr = Some("Les nombres premiers ne s'arrêtent jamais.");
    assert_eq!(meta.about.get("fr"), fr);
    assert_eq!(meta.about.get("en"), Some("Primes never end."));
    assert_eq!(meta.about.get("de"), Some("Primes never end."), "blank");

    // Older files hold neither.
    let (_dir, store) = small();
    assert_eq!(store.meta().about(), None);
    let mut untitled = fixture::small();
    untitled.title.clear();
    let (_dir, store) = open(&untitled);
    assert_eq!(store.meta().title(), "proof", "name of the file");
}

#[test]
fn shortened_names_stay_distinct() {
    let theorem = |name| (name, "theorem", None, "True");
    let f = proof(&[
        theorem("A.B.main"),
        theorem("A.B.lemma"),
        theorem("A.lemma"),
        theorem("A.B.alone"),
        theorem("other"),
        theorem("A.B.other"),
    ]);
    let (_dir, store) = open(&f);
    store.meta();
    let label = |name: &str| {
        store
            .brief(store.find(name).unwrap())
            .unwrap()
            .label
            .clone()
    };
    assert_eq!(label("A.B.main"), "main");
    assert_eq!(label("A.B.alone"), "alone");
    let mut all: Vec<String> = f.decls.iter().map(|d| label(&d.name)).collect();
    all.sort();
    all.dedup();
    assert_eq!(all.len(), f.decls.len(), "{all:?}");
}

/// `Scale` alone would name a type for the statements that mean the other one.
#[test]
fn a_word_that_ends_two_names_is_never_a_name() {
    let theorem = |name| (name, "theorem", None, "True");
    let mut f = proof(&[
        theorem("A.B.main"),
        theorem("A.Far.main"),
        theorem("A.B.Scale"),
        theorem("A.Far.Scale"),
        theorem("A.B.Far.Seed"),
        theorem("A.Other.Seed"),
        theorem("A.B.alone"),
        theorem("A.B.ALONE.x"),
    ]);
    // A library name is no reason: the reader sees it whole.
    f.add(fixture::Decl {
        name: "List.alone".into(),
        kind: "def",
        external: true,
        ..fixture::Decl::default()
    });
    let (_dir, store) = open(&f);
    store.meta();
    let label = |name: &str| {
        let id = store.find(name).unwrap();
        store.brief(id).unwrap().label.clone()
    };
    assert_eq!(label("A.B.Scale"), "A.B.Scale");
    // Two components tell which one it is.
    assert_eq!(label("A.Far.Scale"), "Far.Scale");
    assert_eq!(label("A.B.Far.Seed"), "Far.Seed");
    assert_eq!(label("A.B.alone"), "alone");
    // The main theorem: no statement uses it.
    assert_eq!(label("A.B.main"), "main");
    assert_eq!(label("A.Far.main"), "Far.main");
}

/// Two private declarations of the same name, one in each file.
#[test]
fn homonyms_are_told_apart_by_their_file() {
    let theorem = |name| (name, "theorem", None, "True");
    let mut f = proof(&[
        theorem("A.B.main"),
        theorem("_private.A.B.Final.0.A.B.Cost.aspect"),
        theorem("_private.A.B.Tail.0.A.B.Cost.aspect"),
        theorem("_private.A.Same.0.A.B.twice"),
        theorem("_private.A.B.Same.0.A.B.twice"),
    ]);
    for (i, module) in ["A.B.Final", "A.B.Final", "A.B.Tail", "A.Same", "A.B.Same"]
        .into_iter()
        .enumerate()
    {
        f.decls[i].module = module.into();
    }
    let (_dir, store) = open(&f);
    store.meta();
    let module = |id: DeclId| {
        let brief = store.brief(id).unwrap();
        brief.module.clone().map(|m| (m.name, m.label))
    };
    let pair = |name: &str, label: &str| Some((name.to_owned(), label.to_owned()));
    assert_eq!(module(1), None, "its name is enough");
    assert_eq!(module(2), pair("A.B.Final", "Final"));
    assert_eq!(module(3), pair("A.B.Tail", "Tail"));
    // Shortened, both modules would read the same.
    assert_eq!(module(4), pair("A.Same", "A.Same"));
    assert_eq!(module(5), pair("A.B.Same", "A.B.Same"));
}

/// "Others are not shown" is said when it is true, and only then.
#[test]
fn a_cut_list_of_terms_is_known_as_such() {
    let count = |defs: usize, fields: usize| {
        let mut f = proof(&[
            ("P.main", "theorem", None, "True"),
            ("P.S", "inductive", Some("structure"), "P.S : Type"),
            ("P.S.mk", "ctor", None, "P.S.mk"),
        ]);
        let binders: Vec<String> = (0..fields).map(|i| format!(r#"{{"n":"f{i}"}}"#)).collect();
        f.get("P.S.mk").tree = Some(format!(r#"{{"binders":[{}]}}"#, binders.join(",")));
        let fields = (0..fields).map(|i| format!("P.S.f{i}"));
        let names: Vec<String> = fields
            .chain((1..defs - 1).map(|i| format!("P.d{i}")))
            .collect();
        for name in &names {
            f.add(fixture::Decl {
                name: name.clone(),
                kind: "def",
                ..fixture::Decl::default()
            });
        }
        let used: Vec<String> = names.iter().map(|name| format!("*{name}")).collect();
        f.link(
            "P.main",
            &used.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        f.link("P.main", &["*P.S"]);
        // One is met later than the others: the statement does not name it.
        f.add(fixture::Decl {
            name: "P.deep".into(),
            kind: "def",
            ..fixture::Decl::default()
        });
        f.link("P.d1", &["P.deep"]);
        f.link("P.S", &["*P.S.mk"]);
        let (_dir, store) = open(&f);
        let terms = store.terms(store.meta().roots[0]);
        (terms.list.len(), terms.cut)
    };
    assert_eq!(count(5, 0), (5, false));
    assert_eq!(count(TERMS_MAX, 0), (TERMS_MAX, false));
    assert_eq!(count(TERMS_MAX + 1, 0), (TERMS_MAX, true));
    // Fields are left out of the list: they must not end it either.
    assert_eq!(count(10, TERMS_MAX), (10, false));
}

#[test]
fn terms_come_in_reading_order_without_fields() {
    let mut f = proof(&[
        ("P.main", "theorem", None, "theorem P.main : Zeta (alpha 1)"),
        ("P.alpha", "def", None, "def P.alpha (n : ℕ) : Shape"),
        ("P.Zeta", "def", None, "def P.Zeta (s : Shape) : Prop"),
        (
            "P.Shape",
            "inductive",
            Some("structure"),
            "structure P.Shape : Type",
        ),
        (
            "P.Shape.mk",
            "ctor",
            None,
            "P.Shape.mk (side : Unit) : Shape",
        ),
        (
            "P.Shape.side",
            "def",
            None,
            "P.Shape.side (self : Shape) : Unit",
        ),
        ("P.Unit", "def", None, "def P.Unit : Type"),
        (
            "P.Order",
            "inductive",
            Some("class"),
            "class P.Order : Type",
        ),
        (
            "P.Hidden",
            "inductive",
            Some("class"),
            "class P.Hidden : Type",
        ),
        ("P.Inside", "def", None, "def P.Inside : Type"),
    ]);
    let mk = f.get("P.Shape.mk");
    mk.tree = Some(r#"{"binders":[{"n":"side","b":"explicit"}]}"#.into());
    f.get("P.Zeta").value = Some("fun s => Order s.side".into());
    f.link("P.main", &["*P.alpha", "*P.Zeta"]);
    f.link("P.alpha", &["*P.Shape"]);
    f.link(
        "P.Zeta",
        &["*P.Shape", "P.Shape.side", "P.Order", "P.Hidden"],
    );
    f.link("P.Shape", &["*P.Shape.mk"]);
    f.link("P.Shape.mk", &["*P.Shape", "*P.Unit"]);
    f.link("P.Shape.side", &["*P.Shape", "*P.Unit"]);
    f.link("P.Order", &["*P.Inside"]);
    let (_dir, store) = open(&f);
    let root = store.meta().roots[0];
    let name = |id: DeclId| store.brief(id).unwrap().label.clone();
    let terms: Vec<_> = store
        .terms(root)
        .list
        .iter()
        .map(|term| (name(term.id), term.via.map(name)))
        .collect();
    let via = |name: &str, user: &str| (name.to_owned(), Some(user.to_owned()));
    assert_eq!(
        terms,
        [
            // `Zeta` is read before `alpha`.
            ("Zeta".to_owned(), None),
            ("alpha".to_owned(), None),
            via("Shape", "Zeta"),
            // Named by the body, but not opened: `Inside` is missing. `Hidden` is never named.
            via("Order", "Zeta"),
            // `Shape.side` is missing: the reading of `Shape` tells it.
            via("Unit", "Shape"),
        ]
    );
}

#[test]
fn a_class_that_is_a_property_is_opened() {
    let mut f = proof(&[
        ("P.main", "theorem", None, "theorem P.main : Laws"),
        ("P.Laws", "inductive", Some("class"), "P.Laws : Prop"),
        (
            "P.Laws.mk",
            "ctor",
            None,
            "P.Laws.mk (impossible : ¬Rule) : Laws",
        ),
        ("P.Laws.impossible", "theorem", None, "P.Laws.impossible"),
        ("P.Rule", "def", None, "def P.Rule : Prop"),
    ]);
    f.link("P.main", &["*P.Laws"]);
    f.link("P.Laws", &["P.Laws.mk"]);
    f.link("P.Laws.mk", &["*P.Laws", "*P.Rule"]);
    let (_dir, store) = open(&f);
    let name = |id: DeclId| store.brief(id).unwrap().label.clone();
    let terms = store.terms(store.meta().roots[0]).list;
    let terms: Vec<_> = terms
        .iter()
        .map(|term| (name(term.id), term.via.map(name)))
        .collect();
    assert_eq!(
        terms,
        [
            ("Laws".to_owned(), None),
            ("Rule".to_owned(), Some("Laws".to_owned())),
        ]
    );
}

/// Lean keeps no trace of the word: only the source text tells.
#[test]
fn a_lemma_is_told_from_a_theorem() {
    let mut f = proof(&[
        ("P.main", "theorem", None, "theorem P.main : A"),
        ("P.A", "def", None, "def P.A : Prop"),
        ("P.A.small", "theorem", None, "theorem P.A.small : A"),
        ("P.A.big", "theorem", None, "theorem P.A.big : A"),
        ("P.A.field", "theorem", None, "theorem P.A.field : A"),
    ]);
    for (name, source) in [
        ("P.main", "lemma main : A := small"),
        (
            "P.A.small",
            "/-- A theorem. -/\n@[simp] lemma A.small : A := by\n  trivial",
        ),
        (
            "P.A.big",
            "/-- After the lemma. -/\ntheorem A.big : A := small",
        ),
        // Text of another declaration.
        ("P.A.field", "lemma other : A := small"),
    ] {
        f.get(name).source = Some(source.into());
    }
    let (_dir, store) = open(&f);
    let label = |name: &str| store.brief(store.find(name).unwrap()).unwrap().kind_label();
    assert_eq!(label("P.main"), Key::KindMain);
    assert_eq!(label("P.A.small"), Key::KindLemma);
    assert_eq!(label("P.A.big"), Key::KindTheorem);
    assert_eq!(label("P.A.field"), Key::KindTheorem);
    // The export says the same, and a lemma has the sections of a theorem.
    let object = store.object(store.find("P.A").unwrap());
    let kinds: Vec<_> = object.theorems.iter().map(|p| (&*p.name, p.kind)).collect();
    assert!(kinds.contains(&("small", Kind::Lemma)), "{kinds:?}");
    assert!(kinds.contains(&("big", Kind::Theorem)), "{kinds:?}");
    let sheet = crate::sheet::Sheet::load(&store, store.find("P.A.small").unwrap()).unwrap();
    assert!(sheet.proof.is_some());
}

/// `FOLDOUT_FILE=abc.db cargo test --lib -- --ignored --nocapture count_the_lemmas`.
#[test]
#[ignore = "needs a file"]
fn count_the_lemmas() {
    let store = Store::open(Path::new(&std::env::var("FOLDOUT_FILE").unwrap())).unwrap();
    let mut s = store
        .conn
        .prepare("SELECT id FROM decl WHERE external = 0 ORDER BY id")
        .unwrap();
    let ids: Vec<DeclId> = s
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let start = std::time::Instant::now();
    let kinds: Vec<_> = ids
        .iter()
        .map(|id| store.brief(*id).unwrap().kind)
        .collect();
    let count = |kind| kinds.iter().filter(|k| **k == kind).count();
    let (lemmas, theorems) = (count(Kind::Lemma), count(Kind::Theorem));
    println!(
        "{lemmas} lemmas, {theorems} theorems, {:?}",
        start.elapsed()
    );
}

#[test]
fn a_twin_named_by_the_compiler_is_left_out() {
    let mut f = fixture::small();
    f.get("Primes.euclidNumber_pos").twin = Some("Nat.rec._proof_3".into());
    f.get("Primes.prime_ne_two_odd").twin = Some("Nat.Prime.match_1".into());
    let (_dir, store) = open(&f);
    let twins = store.ranking(Ranking::Twins);
    assert_eq!(names(&store, &twins.ids), ["exists_prime_factor"]);
    assert_eq!(twins.total, 1);
    for name in ["Primes.euclidNumber_pos", "Primes.prime_ne_two_odd"] {
        let details = store.details(store.find(name).unwrap()).unwrap();
        assert_eq!((details.twin, details.twin_id), (None, None), "{name}");
    }
}

/// "`H` is a real number" explains nothing without its value.
#[test]
fn a_term_gives_the_short_value_that_its_reading_leaves_out() {
    let mut f = proof(&[
        ("P.main", "theorem", None, "theorem P.main : A B C D"),
        ("P.A", "def", None, "def P.A : ℝ"),
        ("P.B", "def", None, "def P.B : ℝ"),
        ("P.C", "def", None, "def P.C : ℝ"),
        ("P.D", "def", None, "def P.D : ℝ"),
    ]);
    for (name, tree, value) in [
        ("P.A", r#"{"binders":[]}"#, "√2 +\n  1".to_owned()),
        // The reading already holds it.
        ("P.B", r#"{"binders":[],"value":"3"}"#, "3".to_owned()),
        ("P.C", r#"{"binders":[],"body":{"t":"x"}}"#, "x".to_owned()),
        ("P.D", r#"{"binders":[]}"#, "x".repeat(VALUE_MAX + 1)),
    ] {
        let decl = f.get(name);
        decl.tree = Some(tree.into());
        decl.value = Some(value);
    }
    f.link("P.main", &["*P.A", "*P.B", "*P.C", "*P.D"]);
    let (_dir, store) = open(&f);
    let terms = store.terms(store.meta().roots[0]);
    let values: Vec<_> = terms
        .list
        .iter()
        .map(|term| term.value.as_deref())
        .collect();
    assert_eq!(values, [Some("√2 + 1"), None, None, None]);
}

/// A theorem that only wraps a larger one gathers nothing.
#[test]
fn a_cover_gathers_nothing() {
    let dir = Folder::new();
    let path = dir.file("nested.db");
    let mut f = fixture::Fixture::new("Nested");
    let leaves: Vec<String> = (0..8).map(|i| format!("N.leaf_{i}")).collect();
    let steps = ["N.main", "N.cover", "N.core"];
    for name in steps.into_iter().chain(leaves.iter().map(String::as_str)) {
        f.add(fixture::Decl {
            name: name.into(),
            kind: "theorem",
            root: name == "N.main",
            ..fixture::Decl::default()
        });
    }
    f.link("N.main", &["N.cover"]);
    f.link("N.cover", &["N.core"]);
    f.link(
        "N.core",
        &leaves.iter().map(String::as_str).collect::<Vec<_>>(),
    );
    f.write(&path);
    let store = Store::open(&path).unwrap();
    let core = store.find("N.core").unwrap();
    // Eight steps of its own, without the largest one.
    assert_eq!(store.gathered(5), HashMap::from([(core, 7)]));
    assert_eq!(store.gathered(8), HashMap::new());
    assert_eq!(store.take_fault(), None);
}
