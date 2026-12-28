//! Sentences that follow the reading: what Lean does not show, operations that are not those of
//! school, facts that a name alone does not tell.

mod common;
use common::*;
use foldout_core::jsonl::Kind;
use foldout_core::translate::{Lang, Subject, lone_name};
use foldout_core::tree::{Filter, Hidden, Op, Side, Tree};

fn hides(entries: &[(&str, &str, &str)], tree: Tree) -> Tree {
    let hidden = entries.iter().map(|(f, n, v)| Hidden {
        function: (*f).to_owned(),
        argument: (*n).to_owned(),
        value: (*v).to_owned(),
    });
    Tree {
        hidden: hidden.collect(),
        ..tree
    }
}

fn computes<const N: usize>(ops: [Op; N], tree: Tree) -> Tree {
    Tree {
        ops: ops.into(),
        ..tree
    }
}

fn def<'a>(name: &'a str, stmt: &'a str) -> Subject<'a> {
    Subject {
        stmt: Some(stmt),
        ..named(name, Kind::Def)
    }
}

// ---------------------------------------------------------------- arguments that Lean hides

/// `Near` depends on a modulus: the same formula is false for another one.
#[test]
fn a_hidden_argument() {
    check(
        &hides(
            &[("Near", "flavor", "Flavor.dyadic")],
            theorem([obj("v", "ℤ")], a("Near 0 (2 * ↑v) 0")),
        ),
        "
        Soit `v` un entier relatif.
        Alors `Near 0 (2 * ↑v) 0`.
        Dans `Near`, Lean n'affiche pas l'argument `flavor`, qui vaut ici `Flavor.dyadic`.",
        "
        Let `v` be an integer.
        Then `Near 0 (2 * ↑v) 0`.
        In `Near`, Lean does not show the argument `flavor`, which is `Flavor.dyadic` here.",
    );
}

/// The filter is a text like the others.
#[test]
fn a_hidden_argument_of_a_filter() {
    check_notes(
        named("t", Kind::Theorem),
        &hides(
            &[("multiples", "k", "3")],
            theorem([], evt(along("multiples"), obj("n", "ℕ"), a("P n"))),
        ),
        "
        Pour presque tout entier naturel `n`, au sens du filtre `multiples`, `P n`.
        Dans `multiples`, Lean n'affiche pas l'argument `k`, qui vaut ici `3`.",
        "
        For almost every natural number `n`, in the sense of the filter `multiples`, `P n`.
        In `multiples`, Lean does not show the argument `k`, which is `3` here.",
        &[FILTER],
    );
    // So are its parts, when the words replace it.
    for filter in [
        near("F", Side::Below),
        near("a", within("F")),
        near("F", within("s")),
        measure("F"),
    ] {
        let tree = theorem([], evt(filter, obj("x", "T"), a("P x")));
        let text = read(
            named("t", Kind::Theorem),
            &hides(&[("F", "n", "1")], tree),
            Lang::En,
        );
        let note = "\nIn `F`, Lean does not show the argument `n`, which is `1` here.";
        assert!(text.contains(note), "{text}");
    }
}

/// The variable of `∀ᶠ` is one like the others: its name, its type.
#[test]
fn the_variable_of_a_filter() {
    let along =
        |filter: fn(Filter, _, _) -> _, name, ty, p: &str| filter(Filter::Top, obj(name, ty), a(p));
    for filter in [evt, frq] {
        // The argument `b` of `F` is not the variable `b`.
        let tree = theorem([], along(filter, "b", "ℕ", "F x"));
        let text = read(
            named("t", Kind::Theorem),
            &hides(&[("F", "b", "0")], tree),
            Lang::En,
        );
        let note = "\nIn `F`, an argument that Lean does not show is `0` here.";
        assert!(text.contains(note), "{text}");
        // `F` is written twice: once in the type.
        let tree = theorem([], along(filter, "x", "F", "F y"));
        let text = read(
            named("t", Kind::Theorem),
            &hides(&[("F", "n", "1")], tree),
            Lang::En,
        );
        let note =
            "\nIn `F`, Lean does not show the argument `n`, which is `1` in at least one place.";
        assert!(text.contains(note), "{text}");
        // The hypothesis uses the name `x` for something else, although no formula shows it. The
        // argument `x` stays below.
        let hypothesis = hyp("h", along(filter, "x", "ℕ", "P"));
        let tree = theorem([hypothesis, obj("x", "ℝ")], a("Q x"));
        let text = read(named("t", Kind::Theorem), &tree, Lang::En);
        let (first, last) = text.split_once("Let `x` be a real number.").unwrap();
        assert!(first.contains("(`h`)") && !last.contains("(`h`)"), "{text}");
    }
}

// ---------------------------------------------------------------- variables that disappear

/// `ratios_distinct` and `selected_impossible`, in the abc proof.
#[test]
fn a_variable_that_the_formulas_do_not_show() {
    let p = || unshown(obj("p", "ℕ"));
    let ready = || all([fact("", "Fact p.Prime")], a("Ready c"));
    check_notes(
        named("t", Kind::Theorem),
        &theorem([obj("c", "T")], evt(Filter::Top, p(), ready())),
        "
        Soit `c` de type `T`.
        Alors pour tout entier naturel `p` assez grand, si `Fact p.Prime`, alors `Ready c`.
        Au moins un des énoncés écrits après `p` dépend aussi de `p`, que Lean n'y affiche pas.",
        "
        Let `c` be of type `T`.
        Then for every large enough natural number `p`, if `Fact p.Prime`, then `Ready c`.
        At least one of the statements written after `p` also depends on `p`, which Lean does not show there.",
        &[LARGE],
    );
    // In a hypothesis, far from the note. The type is written after the name.
    check(
        &theorem(
            [hyp(
                "h",
                frq(Filter::Top, unshown(obj("n", "Count")), a("Ready")),
            )],
            a("False"),
        ),
        "
        On suppose :
        - (`h`) au-delà de n'importe quel seuil, il existe `n : Count` tel que `Ready`
        Alors on obtient une contradiction (`False`).
        Au moins un des énoncés écrits après `n` dépend aussi de `n`, que Lean n'y affiche pas.",
        "
        Suppose:
        - (`h`) beyond any given bound, there exists `n : Count` such that `Ready`
        Then we reach a contradiction (`False`).
        At least one of the statements written after `n` also depends on `n`, which Lean does not show there.",
    );
}

/// The tree of a structure is empty: the note comes from its constructor.
#[test]
fn a_variable_that_a_field_does_not_show() {
    let field = evt(Filter::Top, unshown(obj("p", "ℕ")), a("A"));
    let constructor = Tree {
        binders: vec![obj("c", "ℕ"), hyp("h", field)],
        ..Tree::default()
    };
    let subject = Subject {
        tag: Some("structure"),
        stmt: Some("T : Type"),
        constructor: Some(&constructor),
        ..named("T", Kind::Inductive)
    };
    check_notes(
        subject,
        &Tree::default(),
        "
        Un `T` est la donnée de :
        - un entier naturel `c`
        vérifiant :
        - (`h`) pour tout entier naturel `p` assez grand, `A`
        Au moins un des énoncés écrits après `p` dépend aussi de `p`, que Lean n'y affiche pas.",
        "
        A `T` consists of:
        - a natural number `c`
        satisfying:
        - (`h`) for every large enough natural number `p`, `A`
        At least one of the statements written after `p` also depends on `p`, which Lean does not show there.",
        &[LARGE],
    );
}

#[test]
fn one_note_for_each_variable_that_disappears() {
    let count = |tree: &Tree| {
        let text = read(named("t", Kind::Theorem), tree, Lang::En);
        text.matches("which Lean does not show there.").count()
    };
    let p = |body| evt(Filter::Top, unshown(obj("p", "ℕ")), body);
    let q = |body| evt(along("l"), unshown(obj("q", "ℕ")), body);
    assert_eq!(count(&theorem([], p(a("A")))), 1);
    assert_eq!(count(&theorem([], p(q(a("A"))))), 2);
    // One name, two variables.
    assert_eq!(count(&theorem([], imp(p(a("A")), p(a("B"))))), 1);
    // An entry about another statement tells nothing about this one. The extractor compares them.
    let both = and([a("Ready c"), p(a("A"))]);
    assert_eq!(count(&hides(&[("Ready", "p", "p")], theorem([], both))), 1);
    // Nothing to tell.
    let shown = evt(Filter::Top, obj("p", "ℕ"), a("A"));
    assert_eq!(count(&theorem([], shown)), 0);
    // No name, no note.
    let bare = evt(Filter::Top, unshown(obj("", "ℕ")), a("A"));
    assert_eq!(count(&theorem([], bare)), 0);
    // The reading shows the formula of the signature, not these words.
    let subject = Subject {
        stmt: Some("t : (∀ᶠ p in atTop, A ∧ B ∧ C) ↔ D"),
        ..named("t", Kind::Theorem)
    };
    let flat = || and([a("A"), a("B"), p(a("C"))]);
    let text = read(subject, &theorem([], iff(flat(), flat())), Lang::Fr);
    assert_eq!(text, "`(∀ᶠ p in atTop, A ∧ B ∧ C) ↔ D`.");
}

// ---------------------------------------------------------------- words that need a sentence

/// What the extractor writes for `usual_filter`, in `extractor/Tests.lean`: `atTop` for the order `i`,
/// then for the usual one. Lean prints both as `atTop`.
#[test]
fn phrase_of_two_orders() {
    let along = |at: &str, filter: &str| {
        format!(
            r#"{{"t":"evt","at":"{at}","s":"{filter}","b":[{{"n":"x","ty":"Nat","bi":"explicit",
                "cls":"obj","num":"nat"}}],"a":[{{"t":"atom","s":"P x"}}]}}"#
        )
    };
    let hypothesis = |name: &str, p: String| {
        format!(
            r#"{{"n":"{name}","ty":"Filter.Eventually P Filter.atTop","bi":"explicit",
                "cls":"prop","p":{p}}}"#
        )
    };
    let json = format!(
        r#"{{"binders":[{{"n":"i","ty":"Preorder Nat","bi":"explicit","cls":"inst"}},
            {{"n":"P","ty":"Nat → Prop","bi":"explicit","cls":"fn"}},{},{}],
            "concl":{{"t":"atom","s":"True"}}}}"#,
        hypothesis("h", along("other", "@Filter.atTop Nat i")),
        hypothesis("k", along("top", "Filter.atTop")),
    );
    check_notes(
        named("t", Kind::Theorem),
        &Tree::parse(&json).unwrap(),
        "
        On suppose la structure `Preorder Nat` (`i`).
        Soit `P` une fonction de type `Nat → Prop`.
        On suppose :
        - (`h`) pour presque tout entier naturel `x`, au sens du filtre `@Filter.atTop Nat i`, `P x`
        - (`k`) pour tout entier naturel `x` assez grand, `P x`
        Alors `True`.",
        "
        Assume the structure `Preorder Nat` (`i`).
        Let `P` be a function of type `Nat → Prop`.
        Suppose:
        - (`h`) for almost every natural number `x`, in the sense of the filter `@Filter.atTop Nat i`, `P x`
        - (`k`) for every large enough natural number `x`, `P x`
        Then `True`.",
        &[LARGE, FILTER],
    );
}

/// Each sentence once, after the operations, and for a word of the reading only.
#[test]
fn words_are_explained_once() {
    let last = |tree: &Tree| {
        let text = read(named("t", Kind::Theorem), tree, Lang::Fr);
        let known = [LARGE, CLOSE, LARGE_AND_CLOSE, MEASURE, FILTER].map(|note| note[0]);
        let notes = text.lines().filter(|l| known.contains(l));
        notes.map(str::to_owned).collect::<Vec<_>>()
    };
    let one = |filter| evt(filter, obj("x", "ℝ"), a("P x"));
    let top = || one(Filter::Top);
    let close = || one(near("a", Side::Around));
    let other = || one(along("l"));
    for (node, notes) in [
        (and([top(), top()]), &[LARGE][..]),
        (and([close(), one(near("a", Side::Except))]), &[CLOSE]),
        (and([close(), top()]), &[LARGE_AND_CLOSE]),
        (and([other(), other()]), &[FILTER]),
        (and([other(), close(), top()]), &[LARGE_AND_CLOSE, FILTER]),
        (one(Filter::Cofinite), &[]),
        (and([one(measure("μ")), one(measure("ν"))]), &[MEASURE]),
        (and([other(), one(measure("μ"))]), &[MEASURE, FILTER]),
        (frq(Filter::Top, obj("x", "ℝ"), a("P x")), &[]),
        // Not words of the reading.
        (
            a("f «assez grand» «au sens du filtre» «au sens de la mesure»"),
            &[],
        ),
    ] {
        let want: Vec<&str> = notes.iter().map(|note| note[0]).collect();
        assert_eq!(last(&theorem([], node)), want);
    }
    check_notes(
        named("t", Kind::Theorem),
        &computes([Op::NatSub], theorem([], top())),
        "
        Pour tout réel `x` assez grand, `P x`.
        Entre entiers naturels, la soustraction s'arrête à 0 : `2 - 3` vaut `0`.",
        "
        For every large enough real number `x`, `P x`.
        Between natural numbers, subtraction stops at 0: `2 - 3` is `0`.",
        &[LARGE],
    );
}

/// `Fin.cast h` and `Fin.cast ⋯` in one value: the entry is about the second one only, the first
/// one shows its argument. "is `m` here" would be false.
#[test]
fn a_function_in_several_places() {
    let near = || hides(&[("Near", "f", "1")], theorem([], a("Near x ∧ Near y")));
    check(
        &near(),
        "
        `Near x ∧ Near y`.
        Dans `Near`, Lean n'affiche pas l'argument `f`, qui vaut `1` à un endroit au moins.",
        "
        `Near x ∧ Near y`.
        In `Near`, Lean does not show the argument `f`, which is `1` in at least one place.",
    );
    // Every part of the tree counts, and so do the values.
    let once = "which is `1` here.";
    let last = |tree: &Tree| {
        let text = read(named("t", Kind::Theorem), tree, Lang::En);
        text.lines().last().unwrap().to_owned()
    };
    let f = [("F", "n", "1")];
    let one = theorem([obj("x", "T x")], a("F x"));
    assert!(last(&hides(&f, one)).ends_with(once));
    for tree in [
        // The two variables are declared together: `F` is written once.
        hides(&f, theorem([obj("x", "F"), obj("y", "F")], a("P x y"))),
        hides(&f, theorem([hyp("h", not(a("F x")))], a("y.F"))),
        hides(&f, theorem([], ex([obj("x", "F")], a("F x")))),
        hides(
            &[("G", "g", "F 2"), ("F", "n", "1")],
            theorem([], a("G = F 3")),
        ),
    ] {
        let last = last(&tree);
        assert!(last.starts_with("In `F`, "), "{last}");
        assert!(
            last.ends_with("which is `1` in at least one place."),
            "{last}"
        );
    }
}

/// The argument `b` of `contract` is not the variable `b`: "`b`, which is `b + 1`" would be absurd.
#[test]
fn a_hidden_argument_named_like_a_variable() {
    let of = |value| {
        let entries = [("contract", "b", value)];
        hides(&entries, theorem([obj("b", "ℕ")], a("P (contract x)")))
    };
    check(
        &of("b + 1"),
        "
        Soit `b` un entier naturel.
        Alors `P (contract x)`.
        Dans `contract`, un argument que Lean n'affiche pas vaut ici `b + 1`.",
        "
        Let `b` be a natural number.
        Then `P (contract x)`.
        In `contract`, an argument that Lean does not show is `b + 1` here.",
    );
    // The variable itself: "`b`, which is `b` here" would tell nothing.
    check(
        &of("b"),
        "
        Soit `b` un entier naturel.
        Alors `P (contract x)`.
        `contract` dépend aussi de `b`, que Lean n'affiche pas.",
        "
        Let `b` be a natural number.
        Then `P (contract x)`.
        `contract` also depends on `b`, which Lean does not show.",
    );
    let last = |tree: &Tree, lang| {
        let text = read(named("t", Kind::Theorem), tree, lang);
        text.lines().last().unwrap().to_owned()
    };
    let twice = |values: &[&str]| {
        let entries: Vec<_> = values.iter().map(|v| ("F", "b", *v)).collect();
        hides(&entries, theorem([obj("b", "ℕ")], a("F x = F y")))
    };
    assert_eq!(
        last(&twice(&["b"]), Lang::Fr),
        "`F` dépend aussi de `b`, que Lean n'affiche pas, à un endroit au moins."
    );
    assert_eq!(
        last(&twice(&["b", "b + 1"]), Lang::En),
        "In `F`, an argument that Lean does not show is `b` and `b + 1` in different places."
    );
    // A variable of a quantifier is one too.
    let inner = theorem([], all([obj("b", "ℕ")], a("F x")));
    assert_eq!(
        last(&hides(&[("F", "b", "0")], inner), Lang::Fr),
        "Dans `F`, un argument que Lean n'affiche pas vaut ici `0`."
    );
}

/// "is `1` here", then "is `2` here", would be false.
#[test]
fn a_hidden_argument_with_several_values() {
    let entries = [
        ("F", "n", "1"),
        ("G", "n", "3"),
        ("F", "n", "2"),
        ("F", "m", "1"),
    ];
    check(
        &hides(&entries, theorem([], a("F = F ∧ G"))),
        "
        `F = F ∧ G`.
        Dans `F`, Lean n'affiche pas l'argument `n`, qui vaut `1` et `2` à des endroits différents.
        Dans `G`, Lean n'affiche pas l'argument `n`, qui vaut ici `3`.
        Dans `F`, Lean n'affiche pas l'argument `m`, qui vaut `1` à un endroit au moins.",
        "
        `F = F ∧ G`.
        In `F`, Lean does not show the argument `n`, which is `1` and `2` in different places.
        In `G`, Lean does not show the argument `n`, which is `3` here.
        In `F`, Lean does not show the argument `m`, which is `1` in at least one place.",
    );
}

/// `{ ofNat := one }` is an `OfNat.mk` in Lean. The reader does not see that name.
#[test]
fn hidden_arguments_of_a_name_that_is_not_written() {
    let entries = [("OfNat.mk", "x", "1"), ("F", "n", "G 2"), ("G", "g", "3")];
    check_as(
        def("one", "one : T"),
        &hides(
            &entries,
            Tree {
                value: Some("{ ofNat := F }".to_owned()),
                ..Tree::default()
            },
        ),
        "
        `one`, de type `T`, vaut `{ ofNat := F }`.
        Dans `F`, Lean n'affiche pas l'argument `n`, qui vaut ici `G 2`.
        Dans `G`, Lean n'affiche pas l'argument `g`, qui vaut ici `3`.",
        "
        `one`, of type `T`, equals `{ ofNat := F }`.
        In `F`, Lean does not show the argument `n`, which is `G 2` here.
        In `G`, Lean does not show the argument `g`, which is `3` here.",
    );
}

#[test]
fn many_hidden_arguments() {
    let entries = ["a", "b", "c", "d", "e", "f"].map(|n| ("F", n, "0"));
    let read = |count: usize, lang| {
        let tree = hides(&entries[..count], theorem([], a("F x")));
        read(named("t", Kind::Theorem), &tree, lang)
    };
    for count in [4, 5, 6] {
        let (fr, en) = (read(count, Lang::Fr), read(count, Lang::En));
        assert_eq!(fr.matches("\nDans `F`").count(), 4, "{fr}");
        assert_eq!(en.matches("\nIn `F`").count(), 4, "{en}");
        let end = match count {
            4 => ("qui vaut ici `0`.", "which is `0` here."),
            5 => (
                "\nLean n'affiche pas non plus un autre argument de ce genre.",
                "\nLean does not show one more argument of this kind either.",
            ),
            _ => (
                "\nLean n'affiche pas non plus deux autres arguments de ce genre.",
                "\nLean does not show two more arguments of this kind either.",
            ),
        };
        assert!(fr.ends_with(end.0), "{fr}");
        assert!(en.ends_with(end.1), "{en}");
    }
}

/// The name that Lean made for a proof tells nothing.
#[test]
fn a_proof_inside_a_hidden_value() {
    let tree = hides(&[("F", "x", "⟨1, t._proof_2⟩")], theorem([], a("F y")));
    let text = read(named("t", Kind::Theorem), &tree, Lang::Fr);
    assert!(text.ends_with("qui vaut ici `⟨1, ⋯⟩`."), "{text}");
}

/// The type of a definition is in its signature, its value is not always in the reading.
#[test]
fn hidden_arguments_of_a_type_and_of_a_value() {
    let long = hides(
        &[("F", "n", "3"), ("Box", "m", "4")],
        Tree {
            binders: vec![obj("x", "T")],
            ..Tree::default()
        },
    );
    check_as(
        def("f", "f (x : T) : Box x"),
        &long,
        "
        Soit `x` de type `T`.
        `f x` est de type `Box x`.
        Dans `Box`, Lean n'affiche pas l'argument `m`, qui vaut ici `4`.",
        "
        Let `x` be of type `T`.
        `f x` is of type `Box x`.
        In `Box`, Lean does not show the argument `m`, which is `4` here.",
    );
    let valued = |value: &str| {
        let tree = Tree {
            value: Some(value.to_owned()),
            ..long.clone()
        };
        read(def("f", "f (x : T) : Box x"), &tree, Lang::En)
    };
    let lead = "Let `x` be of type `T`.\n`f x`, of type `Box x`, equals";
    let of_f = "In `F`, Lean does not show the argument `n`, which is `3` here.";
    let of_box = "In `Box`, Lean does not show the argument `m`, which is";
    assert_eq!(
        valued("F x"),
        format!("{lead} `F x`.\n{of_f}\n{of_box} `4` here.")
    );
    // The type or the value: nothing tells which one.
    assert_eq!(
        valued("Box.mk (F x) = Box x"),
        format!("{lead} `Box.mk (F x) = Box x`.\n{of_f}\n{of_box} `4` in at least one place.")
    );
    // The value does not show `x`, so the reading leaves it out. The entry can be about it.
    assert_eq!(
        valued("Box F"),
        "Let `x` be of type `T`.\n`f x` is of type `Box x`."
    );
}

/// The fields are those of the constructor, and so is what Lean hides in them.
#[test]
fn hidden_arguments_of_the_fields() {
    let constructor = computes(
        [Op::NatSub],
        hides(
            &[("Near", "flavor", "Flavor.dyadic")],
            Tree {
                binders: vec![obj("n", "ℕ"), hyp("h", a("Near 0 (n - 1)"))],
                ..Tree::default()
            },
        ),
    );
    check_as(
        Subject {
            tag: Some("structure"),
            stmt: Some("T : Type"),
            constructor: Some(&constructor),
            ..named("T", Kind::Inductive)
        },
        &Tree::default(),
        "
        Un `T` est la donnée de :
        - un entier naturel `n`
        vérifiant :
        - (`h`) `Near 0 (n - 1)`
        Dans `Near`, Lean n'affiche pas l'argument `flavor`, qui vaut ici `Flavor.dyadic`.
        Entre entiers naturels, la soustraction s'arrête à 0 : `2 - 3` vaut `0`.",
        "
        A `T` consists of:
        - a natural number `n`
        satisfying:
        - (`h`) `Near 0 (n - 1)`
        In `Near`, Lean does not show the argument `flavor`, which is `Flavor.dyadic` here.
        Between natural numbers, subtraction stops at 0: `2 - 3` is `0`.",
    );
}

// ---------------------------------------------------------------- operations

#[test]
fn whole_number_operations() {
    let subtraction = [
        "Entre entiers naturels, la soustraction s'arrête à 0 : `2 - 3` vaut `0`.",
        "Between natural numbers, subtraction stops at 0: `2 - 3` is `0`.",
    ];
    let division = [
        "Entre entiers, la division donne le quotient entier : `7 / 2` vaut `3`.",
        "Between whole numbers, division gives the whole quotient: `7 / 2` is `3`.",
    ];
    let says = |tree: &Tree, sentences: &[[&str; 2]]| {
        let text = |lang: usize| {
            let lines = sentences.iter().map(|s| s[lang]);
            [&["`A x`."], &lines.collect::<Vec<_>>()[..]]
                .concat()
                .join("\n")
        };
        check(tree, &text(0), &text(1));
    };
    let statement = || theorem([], a("A x"));
    says(&computes([Op::NatSub], statement()), &[subtraction]);
    says(&computes([Op::NatDiv], statement()), &[division]);
    says(&computes([Op::IntDiv], statement()), &[division]);
    // One sentence for both divisions, always in the same order.
    says(
        &computes([Op::IntDiv, Op::NatDiv, Op::NatSub], statement()),
        &[subtraction, division],
    );
    // An operation that this version does not know.
    says(&computes([Op::Other], statement()), &[]);
}

/// The operation is in a value that the reading does not repeat: the card shows it further down.
#[test]
fn operations_of_a_value_that_is_not_written() {
    let of = |ty: &str, value: Option<&str>| {
        let tree = Tree {
            binders: vec![obj("n", "ℕ")],
            value: value.map(str::to_owned),
            ops: vec![Op::NatSub, Op::NatDiv],
            ..Tree::default()
        };
        let stmt = format!("f (n : ℕ) : {ty}");
        read(def("f", &stmt), &tree, Lang::En)
    };
    let lead = "Let `n` be a natural number.\n`f n`";
    let subtraction = "Between natural numbers, subtraction stops at 0: `2 - 3` is `0`.";
    let division = "Between whole numbers, division gives the whole quotient: `7 / 2` is `3`.";
    let below =
        [subtraction, division].map(|s| s.replace("Between", "In the Lean definition, between"));
    let [subtraction_below, division_below] = below;
    assert_eq!(
        of("T", None),
        format!("{lead} is of type `T`.\n{subtraction_below}\n{division_below}")
    );
    assert_eq!(
        of("Fin (n - 1)", None),
        format!("{lead} is of type `Fin (n - 1)`.\n{subtraction}\n{division_below}")
    );
    assert_eq!(
        of("T", Some("g (n - n / 2)")),
        format!("{lead}, of type `T`, equals `g (n - n / 2)`.\n{subtraction}\n{division}")
    );
}

// ---------------------------------------------------------------- statements known by a name

#[test]
fn a_statement_that_is_one_name() {
    let tree = theorem([], a("Spec"));
    assert_eq!(lone_name(&tree), Some("Spec"));
    check(
        &tree,
        "L'énoncé `Spec` est vrai.",
        "The statement `Spec` holds.",
    );
    // The name of the definition, when the statement tells which one it is.
    let longer = Subject {
        proves: Some("Decoder.Spec"),
        ..named("t", Kind::Theorem)
    };
    check_as(
        longer,
        &hides(&[("Spec", "f", "1")], tree.clone()),
        "
        L'énoncé `Decoder.Spec` est vrai.
        Dans `Decoder.Spec`, Lean n'affiche pas l'argument `f`, qui vaut ici `1`.",
        "
        The statement `Decoder.Spec` holds.
        In `Decoder.Spec`, Lean does not show the argument `f`, which is `1` here.",
    );
    // An axiom is accepted: nothing shows that it holds.
    check_as(
        Subject {
            proves: Some("Decoder.Spec"),
            ..named("ax", Kind::Axiom)
        },
        &tree,
        "Axiome : admis sans démonstration.\n`Decoder.Spec`.",
        "Axiom: accepted without proof.\n`Decoder.Spec`.",
    );
}

/// A formula, a variable, or the false statement.
#[test]
fn statements_that_are_not_one_name() {
    let of_n = theorem([obj("n", "ℕ")], a("Spec"));
    for tree in [
        theorem([], a("Spec 3")),
        theorem([], a("False")),
        theorem([], not(a("Spec"))),
        of_n.clone(),
    ] {
        assert_eq!(lone_name(&tree), None);
    }
    check(
        &of_n,
        "Soit `n` un entier naturel.\nAlors `Spec`.",
        "Let `n` be a natural number.\nThen `Spec`.",
    );
    says(a("False"), "`False`.", "`False`.");
}

/// Nothing to prove: whoever builds a `Param` gives this fact.
#[test]
fn a_condition_of_a_structure() {
    let subject = Subject {
        condition_of: Some("Rational.Param"),
        ..named("Rational.Param.klim", Kind::Theorem)
    };
    let tree = theorem([obj("self", "Param")], a("self.s ≤ self.k - 1"));
    check_as(
        subject,
        &computes([Op::NatSub], tree),
        "
        Soit `self` de type `Param`.
        Alors `self.s ≤ self.k - 1`.
        C'est la condition `klim`, exigée par la définition de `Rational.Param`.
        Entre entiers naturels, la soustraction s'arrête à 0 : `2 - 3` vaut `0`.",
        "
        Let `self` be of type `Param`.
        Then `self.s ≤ self.k - 1`.
        This is the condition `klim`, required by the definition of `Rational.Param`.
        Between natural numbers, subtraction stops at 0: `2 - 3` is `0`.",
    );
}

// ---------------------------------------------------------------- equivalences

/// The words of both sides are the same, their formulas are not: the formula is shown.
#[test]
fn equivalences_that_words_would_lose() {
    let reads = |stmt: &str, left, right| {
        let subject = Subject {
            stmt: Some(stmt),
            ..named("t", Kind::Theorem)
        };
        let mut prop = implicit("a", "Prop");
        prop.name = Some("p".to_owned());
        read(subject, &theorem([prop], iff(left, right)), Lang::En)
    };
    let flat = || and([a("p"), a("q"), a("r")]);
    assert_eq!(
        reads("t {p : Prop} : (p ∧ q) ∧ r ↔ p ∧ q ∧ r", flat(), flat()),
        "Let `p` be a proposition.\nThen `(p ∧ q) ∧ r ↔ p ∧ q ∧ r`."
    );
    let flat = || or([a("p"), a("q"), a("r")]);
    assert_eq!(
        reads("t {p : Prop} : (p ∨ q) ∨ r ↔ p ∨ q ∨ r", flat(), flat()),
        "Let `p` be a proposition.\nThen `(p ∨ q) ∨ r ↔ p ∨ q ∨ r`."
    );
    assert_eq!(
        reads(
            "t {p : Prop} : p ∧ q → r ↔ p → q → r",
            imp(and([a("p"), a("q")]), a("r")),
            imp(a("p"), imp(a("q"), a("r"))),
        ),
        "Let `p` be a proposition.\nThen `p ∧ q → r ↔ p → q → r`."
    );
    // `Filter.frequently_cofinite_iff_infinite`
    assert_eq!(
        reads(
            "t {p : Prop} : (∃ᶠ x in cofinite, q x) ↔ {x | q x}.Infinite",
            frq(Filter::Cofinite, obj("x", "ℕ"), a("q x")),
            inf([obj("x", "ℕ")], a("q x")),
        ),
        "Let `p` be a proposition.\nThen `(∃ᶠ x in cofinite, q x) ↔ {x | q x}.Infinite`."
    );
    // The words tell it all: `a ↔ a`, or two sides that differ.
    assert_eq!(
        reads("t {p : Prop} : p ↔ p", a("p"), a("p")),
        "Let `p` be a proposition.\nThen `p` if and only if `p`."
    );
    let text = reads(
        "t {p : Prop} : p ∧ q ↔ q ∧ p",
        and([a("p"), a("q")]),
        and([a("q"), a("p")]),
    );
    assert!(!text.contains('↔'), "{text}");
    // No signature: the words are all there is.
    let tree = theorem([], iff(flat(), flat()));
    let text = read(named("t", Kind::Theorem), &tree, Lang::En);
    assert!(!text.contains('↔'), "{text}");
}
