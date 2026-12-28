//! Exact readings of definitions, sets and structures, in both languages.

mod common;
use common::*;
use foldout_core::jsonl::Kind;
use foldout_core::translate::Subject;
use foldout_core::tree::{Binder, Class, Filter, Info, Node, Set, Side, Tree};

/// A type given explicitly, as `(α : Type u)`.
fn sort_explicit(name: &str) -> Binder {
    Binder {
        info: Info::Explicit,
        ..sort(name)
    }
}

fn def<'a>(name: &'a str, stmt: &'a str) -> Subject<'a> {
    Subject {
        stmt: Some(stmt),
        ..named(name, Kind::Def)
    }
}

fn valued<const N: usize>(binders: [Binder; N], value: &str) -> Tree {
    Tree {
        binders: binders.into(),
        value: Some(value.to_owned()),
        ..Tree::default()
    }
}

fn set<const N: usize>(binders: [Binder; N], binder: Binder, condition: Node) -> Tree {
    Tree {
        binders: binders.into(),
        set: Some(Set { binder, condition }),
        ..Tree::default()
    }
}

fn data<const N: usize>(binders: [Binder; N]) -> Tree {
    Tree {
        binders: binders.into(),
        ..Tree::default()
    }
}

// ---------------------------------------------------------------- values

#[test]
fn value_of_a_type() {
    check_as(
        def("Plane", "OAI.Plane : Type"),
        &valued([], "EuclideanSpace ℝ (Fin 2)"),
        "`Plane` est le type `EuclideanSpace ℝ (Fin 2)`.",
        "`Plane` is the type `EuclideanSpace ℝ (Fin 2)`.",
    );
    check_as(
        def("Poly", "Poly (R : Type u) : Type u"),
        &valued([sort("R")], "ℕ → R"),
        "Soit `R` un type.\n`Poly` est le type `ℕ → R`.",
        "Let `R` be a type.\n`Poly` is the type `ℕ → R`.",
    );
}

#[test]
fn value_of_a_number() {
    check_as(
        def("normSq", "OAI.normSq (a b : ℤ) : ℤ"),
        &result(
            "ℤ",
            valued([obj("a", "ℤ"), obj("b", "ℤ")], "a ^ 2 + a * b + b ^ 2"),
        ),
        "
        Soient `a` et `b` deux entiers relatifs.
        `normSq a b` est l'entier relatif `a ^ 2 + a * b + b ^ 2`.",
        "
        Let `a` and `b` be integers.
        `normSq a b` is the integer `a ^ 2 + a * b + b ^ 2`.",
    );
    for (ty, fr, en) in [
        ("ℕ", "l'entier naturel", "the natural number"),
        ("ℚ", "le rationnel", "the rational number"),
        ("ℝ", "le réel", "the real number"),
        ("ℂ", "le complexe", "the complex number"),
        ("Prop", "la proposition", "the proposition"),
    ] {
        check_as(
            def("c", &format!("c : {ty}")),
            &result(ty, valued([], "v")),
            &format!("`c` est {fr} `v`."),
            &format!("`c` is {en} `v`."),
        );
    }
}

/// `Real` or `ℝ` can be a type of the proof, or a notation.
#[test]
fn value_of_a_type_that_looks_like_a_number() {
    for ty in ["Real", "ℝ"] {
        check_as(
            def("three", &format!("Toy.three : {ty}")),
            &valued([], "Real.only"),
            &format!("`three`, de type `{ty}`, vaut `Real.only`."),
            &format!("`three`, of type `{ty}`, equals `Real.only`."),
        );
        check_as(
            def("three", &format!("Toy.three : {ty}")),
            &data([]),
            &format!("`three` est de type `{ty}`."),
            &format!("`three` is of type `{ty}`."),
        );
    }
}

#[test]
fn value_of_another_type() {
    check_as(
        def("lattice", "OAI.lattice (a b : ℤ) : Plane"),
        &valued(
            [obj("a", "ℤ"), obj("b", "ℤ")],
            "!₂[4 / 5 * ↑a, 2 * √3 / 5 * ↑b]",
        ),
        "
        Soient `a` et `b` deux entiers relatifs.
        `lattice a b`, de type `Plane`, vaut `!₂[4 / 5 * ↑a, 2 * √3 / 5 * ↑b]`.",
        "
        Let `a` and `b` be integers.
        `lattice a b`, of type `Plane`, equals `!₂[4 / 5 * ↑a, 2 * √3 / 5 * ↑b]`.",
    );
    // The hypothesis is an argument.
    check_as(
        def("family", "family (ε : ℝ) (he : 0 < ε) : Finset ℕ"),
        &valued(
            [obj("ε", "ℝ"), hyp("he", a("0 < ε"))],
            "Finset.range ⌈1 / ε⌉₊",
        ),
        "
        Soit `ε` un réel.
        On suppose :
        - (`he`) `0 < ε`
        `family ε he`, de type `Finset ℕ`, vaut `Finset.range ⌈1 / ε⌉₊`.",
        "
        Let `ε` be a real number.
        Suppose:
        - (`he`) `0 < ε`
        `family ε he`, of type `Finset ℕ`, equals `Finset.range ⌈1 / ε⌉₊`.",
    );
    check_as(
        Subject {
            tag: Some("instance"),
            ..def("i", "i : Fintype X")
        },
        &valued([], "Fintype.ofFinite X"),
        "`i` fournit la structure `Fintype X`, définie par `Fintype.ofFinite X`.",
        "`i` provides the structure `Fintype X`, defined by `Fintype.ofFinite X`.",
    );
}

/// The value is the one of the function applied to every argument of the tree, those written after
/// the colon included.
#[test]
fn value_of_a_function() {
    check_as(
        def("g", "g : ℕ → ℤ"),
        &result("ℤ", valued([obj("n", "ℕ")], "↑n + 1")),
        "Soit `n` un entier naturel.\n`g n` est l'entier relatif `↑n + 1`.",
        "Let `n` be a natural number.\n`g n` is the integer `↑n + 1`.",
    );
    check_as(
        def("rows", "rows (k : ℕ) : Fin k →\n  Fin 3 → Space"),
        &valued(
            [obj("k", "ℕ"), obj("x", "Fin k"), obj("y", "Fin 3")],
            "![p k, q, r] x y",
        ),
        "
        Soit `k` un entier naturel.
        Soit `x` de type `Fin k`.
        Soit `y` de type `Fin 3`.
        `rows k x y`, de type `Space`, vaut `![p k, q, r] x y`.",
        "
        Let `k` be a natural number.
        Let `x` be of type `Fin k`.
        Let `y` be of type `Fin 3`.
        `rows k x y`, of type `Space`, equals `![p k, q, r] x y`.",
    );
    // The type of the result is hidden behind a name, or written with another variable name.
    for stmt in ["g : Family", "g : (i : ℕ) → F i"] {
        check_as(
            def("g", stmt),
            &valued([obj("n", "ℕ")], "h n"),
            "Soit `n` un entier naturel.\n`g n` vaut `h n`.",
            "Let `n` be a natural number.\n`g n` equals `h n`.",
        );
    }
}

/// When the value cannot be attached to the name for sure, the sentence gives the type only.
#[test]
fn unsettled_values_are_left_out() {
    check_as(
        def("g", "g : ℕ → ℕ"),
        &result("ℕ", valued([obj("", "ℕ")], "Nat.succ")),
        "`g` est de type `ℕ → ℕ`.",
        "`g` is of type `ℕ → ℕ`.",
    );
    check_as(
        def("g", "g (α : Type u) [Fintype α] : ℕ"),
        &result(
            "ℕ",
            valued([sort("α"), inst("", "Fintype α")], "@card α inst✝"),
        ),
        "
        Soit `α` un type.
        On suppose la structure `Fintype α`.
        `g` est un entier naturel.",
        "
        Let `α` be a type.
        Assume the structure `Fintype α`.
        `g` is a natural number.",
    );
    // A number is not an explanation.
    check_as(
        def("Box.side", "Box.side (self : Box) : ℝ"),
        &result("ℝ", valued([obj("self", "Box")], "self.1")),
        "Soit `self` de type `Box`.\n`Box.side self` est un réel.",
        "Let `self` be of type `Box`.\n`Box.side self` is a real number.",
    );
    // The formula does not show an argument: nothing tells whether it depends on it.
    check_as(
        def("three", "three (x✝ : ℕ) : ℕ"),
        &result("ℕ", valued([obj("", "ℕ")], "3")),
        "On se donne un entier naturel.\n`three _` est un entier naturel.",
        "Let a natural number be given.\n`three _` is a natural number.",
    );
    check_as(
        def("card", "card (α : Type u) [Fintype α] : ℕ"),
        &result(
            "ℕ",
            valued([sort_explicit("α"), inst("", "Fintype α")], "univ.card"),
        ),
        "
        Soit `α` un type.
        On suppose la structure `Fintype α`.
        `card α` est un entier naturel.",
        "
        Let `α` be a type.
        Assume the structure `Fintype α`.
        `card α` is a natural number.",
    );
    // An implicit argument is found from the others, and no formula shows a proof.
    check_as(
        def("g", "g {n : ℕ} (a : Fin n) (h : 0 < n) : ℕ"),
        &result(
            "ℕ",
            valued(
                [implicit("n", "ℕ"), obj("a", "Fin n"), hyp("h", a("0 < n"))],
                "↑a",
            ),
        ),
        "
        Soit `n` un entier naturel.
        Soit `a` de type `Fin n`.
        On suppose :
        - (`h`) `0 < n`
        `g a h` est l'entier naturel `↑a`.",
        "
        Let `n` be a natural number.
        Let `a` be of type `Fin n`.
        Suppose:
        - (`h`) `0 < n`
        `g a h` is the natural number `↑a`.",
    );
    // Values that Lean made.
    check_as(
        Subject {
            tag: Some("instance"),
            ..def("i", "i : Mul ℝ")
        },
        &valued([], "inferInstance"),
        "`i` fournit la structure `Mul ℝ`.",
        "`i` provides the structure `Mul ℝ`.",
    );
    for value in [
        "inferInstance",
        "let __src := s.toRing; { toMul := __src.toMul }",
        "i._aux_1 s",
        "{ mul := mul._aux_3 }",
    ] {
        check_as(
            Subject {
                tag: Some("instance"),
                ..def("i", "i (s : Box) : Mul s")
            },
            &valued([obj("s", "Box")], value),
            "Soit `s` de type `Box`.\n`i s` fournit la structure `Mul s`.",
            "Let `s` be of type `Box`.\n`i s` provides the structure `Mul s`.",
        );
    }
}

/// `⟨1 / 2, half._proof_1⟩`: Lean prints `⋯` for the other proofs.
#[test]
fn proofs_in_a_value() {
    check_as(
        def("half", "half : Time"),
        &valued([], "⟨1 / 2, half._proof_1⟩"),
        "`half`, de type `Time`, vaut `⟨1 / 2, ⋯⟩`.",
        "`half`, of type `Time`, equals `⟨1 / 2, ⋯⟩`.",
    );
}

/// The body and the set are kept, with a warning.
#[test]
fn arguments_that_lean_does_not_print() {
    let arguments = || [obj("s", "Set α"), obj("μ", "Measure α"), fun("f", "α → α")];
    check_as(
        def(
            "Null",
            "Null (s : Set α) (μ : Measure α) (f : α → α) : Prop",
        ),
        &Tree {
            binders: arguments().into(),
            body: Some(and([a("MeasurableSet s"), a("Small f")])),
            ..Tree::default()
        },
        "
        Soit `s` de type `Set α`.
        Soit `μ` de type `Measure α`.
        Soit `f` une fonction de type `α → α`.
        `Null s μ f` signifie : `MeasurableSet s` et `Small f`.
        `μ` n'apparaît pas dans cette définition telle que Lean l'affiche.",
        "
        Let `s` be of type `Set α`.
        Let `μ` be of type `Measure α`.
        Let `f` be a function of type `α → α`.
        `Null s μ f` means: `MeasurableSet s` and `Small f`.
        `μ` does not appear in this definition as Lean prints it.",
    );
    check_as(
        def("S", "S (s : Set α) (μ : Measure α) (f : α → α) : Set ℝ"),
        &set(arguments(), obj("x", "ℝ"), a("x ∈ closure s")),
        "
        Soit `s` de type `Set α`.
        Soit `μ` de type `Measure α`.
        Soit `f` une fonction de type `α → α`.
        `S s μ f` est l'ensemble des réels `x` tels que `x ∈ closure s`.
        `μ` et `f` n'apparaissent pas dans cette définition telle que Lean l'affiche.",
        "
        Let `s` be of type `Set α`.
        Let `μ` be of type `Measure α`.
        Let `f` be a function of type `α → α`.
        `S s μ f` is the set of all real numbers `x` such that `x ∈ closure s`.
        `μ` and `f` do not appear in this definition as Lean prints it.",
    );
}

/// A filter in words shows no name. The text of another one does.
#[test]
fn an_argument_named_by_a_filter() {
    let of = |filter| Tree {
        binders: vec![obj("l", "Filter ℕ")],
        body: Some(evt(filter, obj("n", "ℕ"), a("0 < n"))),
        ..Tree::default()
    };
    check_notes(
        def("Positive", "Positive (l : Filter ℕ) : Prop"),
        &of(along("l")),
        "
        Soit `l` de type `Filter ℕ`.
        `Positive l` signifie : pour presque tout entier naturel `n`, au sens du filtre `l`, `0 < n`.",
        "
        Let `l` be of type `Filter ℕ`.
        `Positive l` means: for almost every natural number `n`, in the sense of the filter `l`, `0 < n`.",
        &[FILTER],
    );
    // The point, the set and the measure are texts too.
    for filter in [
        near("l", Side::Around),
        near("l", Side::Above),
        near("0", within("l")),
        near("l", within("s")),
        measure("l"),
    ] {
        let text = read(
            def("Positive", "Positive (l : Filter ℕ) : Prop"),
            &of(filter),
            foldout_core::translate::Lang::Fr,
        );
        assert!(!text.contains("n'apparaît pas"), "{text}");
    }
    check_notes(
        def("Positive", "Positive (l : Filter ℕ) : Prop"),
        &of(Filter::Top),
        "
        Soit `l` de type `Filter ℕ`.
        `Positive l` signifie : pour tout entier naturel `n` assez grand, `0 < n`.
        `l` n'apparaît pas dans cette définition telle que Lean l'affiche.",
        "
        Let `l` be of type `Filter ℕ`.
        `Positive l` means: for every large enough natural number `n`, `0 < n`.
        `l` does not appear in this definition as Lean prints it.",
        &[LARGE],
    );
}

/// Definition of a proposition by one formula.
fn meaning<const N: usize>(binders: [Binder; N], body: &str) -> Tree {
    Tree {
        binders: binders.into(),
        body: Some(a(body)),
        ..Tree::default()
    }
}

/// `«λ»` is one name. `fst` after a dot is a field, not the argument.
#[test]
fn an_argument_is_seen_by_its_name() {
    let absent = "n'apparaît pas dans cette définition telle que Lean l'affiche.";
    let fr = |binders: [Binder; 2], body: &str| {
        let lang = foldout_core::translate::Lang::Fr;
        read(named("P", Kind::Def), &meaning(binders, body), lang)
    };
    for name in ["«λ»", "«Σ»", "«a b»"] {
        let two = || [fun("A", "ℕ → ℕ"), obj(name, "ℕ")];
        assert!(!fr(two(), &format!("A v = {name} * v")).contains("apparaît"));
        assert!(fr(two(), "A v = v").ends_with(&format!("\n`{name}` {absent}")));
        // The value shows all the arguments.
        check_as(
            def("scale", &format!("scale ({name} x : ℕ) : ℕ")),
            &result(
                "ℕ",
                valued([obj(name, "ℕ"), obj("x", "ℕ")], &format!("{name} * x")),
            ),
            &format!(
                "Soient `{name}` et `x` deux entiers naturels.\n\
                 `scale {name} x` est l'entier naturel `{name} * x`."
            ),
            &format!(
                "Let `{name}` and `x` be natural numbers.\n\
                 `scale {name} x` is the natural number `{name} * x`."
            ),
        );
    }
    let two = || [obj("p", "ℕ × ℕ"), obj("fst", "ℕ")];
    assert!(fr(two(), "p.fst = 0").ends_with(&format!("\n`fst` {absent}")));
    assert!(!fr(two(), "p.fst = fst").contains("apparaît"));
    // The end of an interval is not a field.
    let two = || [obj("x", "ℝ"), obj("y", "ℝ")];
    assert!(!fr(two(), "∫ t in x..y, f t = 0").contains("apparaît"));
}

/// Lean never prints a structure: `a ≤ b` does not say which order it is about.
#[test]
fn structures_given_as_arguments() {
    let order = |name| binder(name, "LE α", Info::Explicit, Class::Inst, None);
    let absent = "n'apparaissent pas dans cette définition telle que Lean l'affiche";
    let missing = "do not appear in this definition as Lean prints it";
    let body = "∀ a b, a ≤ b → a ≤ b";
    let lead = (
        "Soit `α` un type.\nOn suppose les structures `LE α` (`i`) et `LE α` (`j`).",
        "Let `α` be a type.\nAssume the structures `LE α` (`i`) and `LE α` (`j`).",
    );
    let finer = meaning([sort("α"), order("i"), order("j")], body);
    check_as(
        named("Finer", Kind::Def),
        &finer,
        &format!(
            "{}\n`Finer i j` signifie : `{body}`.\n`i` et `j` {absent}.",
            lead.0
        ),
        &format!(
            "{}\n`Finer i j` means: `{body}`.\n`i` and `j` {missing}.",
            lead.1
        ),
    );
    check_as(
        def("meet", "meet {α : Type u_1} (i j : LE α) : LE α"),
        &valued(
            [sort("α"), order("i"), order("j")],
            "{ le := fun a b ↦ a ≤ b ∧ a ≤ b }",
        ),
        &format!(
            "{}\n`meet i j`, de type `LE α`, vaut `{{ le := fun a b ↦ a ≤ b ∧ a ≤ b }}`.\n\
             `i` et `j` {absent}.",
            lead.0
        ),
        &format!(
            "{}\n`meet i j`, of type `LE α`, equals `{{ le := fun a b ↦ a ≤ b ∧ a ≤ b }}`.\n\
             `i` and `j` {missing}.",
            lead.1
        ),
    );
    // The same definition, as a structure. Its formulas are those of the constructor.
    let mut constructor = data([sort("α"), order("i"), order("j"), hyp("le", a(body))]);
    constructor.alike = vec!["a ≤ b".to_owned()];
    check_as(
        structure(
            "Finer",
            "structure",
            "Finer {α : Type u_1} (i j : LE α) : Prop",
            &constructor,
        ),
        &data([sort("α"), order("i"), order("j")]),
        &format!(
            "{}\n`Finer i j` signifie :\n- (`le`) `{body}`\n`i` et `j` {absent}.\n\
             `a ≤ b` apparaît plusieurs fois, mais Lean cache une différence : le sens n'est pas \
             forcément le même partout.",
            lead.0
        ),
        &format!(
            "{}\n`Finer i j` means:\n- (`le`) `{body}`\n`i` and `j` {missing}.\n\
             `a ≤ b` appears more than once, but Lean hides a difference: the meaning is not \
             necessarily the same everywhere.",
            lead.1
        ),
    );
}

/// `Big` alone would be the text of a different proposition for each `n`.
#[test]
fn implicit_arguments_that_nothing_settles() {
    let term = |binders: Vec<Binder>, body: &str| {
        let tree = Tree {
            binders,
            ..meaning([], body)
        };
        let lang = foldout_core::translate::Lang::Fr;
        let text = read(named("Big", Kind::Def), &tree, lang);
        let line = text.lines().find(|l| l.contains("signifie")).unwrap();
        line.split('`').nth(1).unwrap().to_owned()
    };
    let n = || implicit("n", "ℕ");
    assert_eq!(term(vec![n()], "3 < n"), "Big (n := n)");
    assert_eq!(term(vec![n(), obj("x", "ℕ")], "x < n"), "Big (n := n) x");
    // An argument, or an argument of an argument, tells which `n`.
    assert_eq!(term(vec![n(), obj("x", "Fin n")], "↑x < n"), "Big x");
    let y = || implicit("y", "Fin n");
    assert_eq!(
        term(vec![n(), y(), obj("z", "F y")], "↑y < n ∧ P z"),
        "Big z"
    );
    assert_eq!(term(vec![n(), y()], "↑y < n"), "Big (y := y)");
    // Lean can hide it in the formula too: `HostDiagonal` with a `flavor`.
    assert_eq!(term(vec![n()], "Q"), "Big (n := n)");
    let color = || binder("c", "ℕ → ℕ", Info::Implicit, Class::Fn, None);
    assert_eq!(term(vec![color()], "Q"), "Big (c := c)");
    // The formulas tell the type.
    assert_eq!(term(vec![sort("α")], "Finite α"), "Big");
    assert_eq!(term(vec![sort("α")], "Q"), "Big");
    // The type of the result settles it too.
    let value = |ty: &str| {
        let stmt = format!("half {{n : ℕ}} : {ty}");
        let lang = foldout_core::translate::Lang::En;
        read(def("half", &stmt), &valued([n()], "F n"), lang)
    };
    assert!(value("T").contains("\n`half (n := n)`, of type `T`, equals `F n`."));
    assert!(value("Fin n").contains("\n`half`, of type `Fin n`, equals `F n`."));
}

/// `Eq : α → α → Prop` is neither a type nor a proposition.
#[test]
fn inductive_relations() {
    check_as(
        Subject {
            stmt: Some("Le (n : ℕ) : ℕ → Prop"),
            ..named("Le", Kind::Inductive)
        },
        &Tree {
            binders: vec![obj("n", "ℕ"), obj("", "ℕ")],
            ..Tree::default()
        },
        "Soit `n` un entier naturel.\n`Le n` est défini par ses constructeurs.",
        "Let `n` be a natural number.\n`Le n` is defined by its constructors.",
    );
}

/// An automatic name is shown when only the value or the condition uses it.
#[test]
fn names_used_by_the_body_are_declared() {
    let binders = || [sort("G"), inst("inst_1", "Group G")];
    for tree in [
        valued(binders(), "@one G inst_1"),
        set(binders(), obj("x", "G"), a("@mul G inst_1 x x = x")),
        set(binders(), obj("x", "F inst_1"), a("P x")),
    ] {
        let text = read(def("e", "e : T"), &tree, foldout_core::translate::Lang::En);
        assert!(text.contains("`Group G` (`inst_1`)"), "{text}");
    }
}

#[test]
fn projections() {
    let constructor = data([
        obj("n", "ℕ"),
        obj("side", "ℝ"),
        hyp("pos", a("0 < side")),
        fun("color", "Fin n → ℕ"),
    ]);
    let of = |name, stmt| Subject {
        constructor: Some(&constructor),
        ..def(name, stmt)
    };
    let own = |value| valued([implicit("n", "ℕ"), obj("self", "Box n")], value);
    check_as(
        of("Box.side", "Box.side {n : ℕ} (self : Box n) : ℝ"),
        &result("ℝ", own("self.1")),
        "
        Soit `n` un entier naturel.
        Soit `self` de type `Box n`.
        `Box.side self` est le champ `side` de `self`, un réel.",
        "
        Let `n` be a natural number.
        Let `self` be of type `Box n`.
        `Box.side self` is the field `side` of `self`, a real number.",
    );
    // A field that is a function: its arguments are not those of the projection.
    let mut color = result("ℕ", own("self.3 x"));
    color.binders.push(obj("x", "Fin n"));
    check_as(
        of("Box.color", "Box.color {n : ℕ} (self : Box n) : Fin n → ℕ"),
        &color,
        "
        Soit `n` un entier naturel.
        Soit `self` de type `Box n`.
        `Box.color self` est le champ `color` de `self`, de type `Fin n → ℕ`.",
        "
        Let `n` be a natural number.
        Let `self` be of type `Box n`.
        `Box.color self` is the field `color` of `self`, of type `Fin n → ℕ`.",
    );
    // Another definition of the namespace.
    check_as(
        of("Box.first", "Box.first {n : ℕ} (self : Box n) : ℝ"),
        &result("ℝ", own("self.1")),
        "
        Soit `n` un entier naturel.
        Soit `self` de type `Box n`.
        `Box.first self` est un réel.",
        "
        Let `n` be a natural number.
        Let `self` be of type `Box n`.
        `Box.first self` is a real number.",
    );
    let constructor = data([sort("M"), fun("npow", "ℕ → M → M")]);
    check_as(
        Subject {
            constructor: Some(&constructor),
            ..def(
                "NPow.npow",
                "NPow.npow {M : Type u_2} [self : NPow M] : ℕ → M → M",
            )
        },
        &valued(
            [
                sort("M"),
                inst("self", "NPow M"),
                obj("x", "ℕ"),
                obj("y", "M"),
            ],
            "self.1 x y",
        ),
        "
        Soit `M` un type.
        On suppose la structure `NPow M` (`self`).
        `NPow.npow` est le champ `npow` de la structure `NPow M`, de type `ℕ → M → M`.",
        "
        Let `M` be a type.
        Assume the structure `NPow M` (`self`).
        `NPow.npow` is the field `npow` of the structure `NPow M`, of type `ℕ → M → M`.",
    );
}

/// The body of a field that is a proposition is a formula: `self.1 x`.
#[test]
fn projections_to_a_property() {
    let constructor = data([sort("X"), fun("rel", "X → X → Prop")]);
    let tree = |body: Node| Tree {
        binders: vec![
            sort("X"),
            obj("self", "Layout X"),
            obj("a", "X"),
            obj("a_1", "X"),
        ],
        body: Some(body),
        ..Tree::default()
    };
    let of = |name, stmt| Subject {
        constructor: Some(&constructor),
        ..def(name, stmt)
    };
    let subject = of(
        "Layout.rel",
        "Layout.rel {X : Type} (self : Layout X) : X → X → Prop",
    );
    check_as(
        subject,
        &tree(a("self.1 a a_1")),
        "
        Soit `X` un type.
        Soit `self` de type `Layout X`.
        `Layout.rel self` est le champ `rel` de `self`, de type `X → X → Prop`.",
        "
        Let `X` be a type.
        Let `self` be of type `Layout X`.
        `Layout.rel self` is the field `rel` of `self`, of type `X → X → Prop`.",
    );
    // Another definition of the namespace, and a body that says more than the field.
    let text = |subject, body| read(subject, &tree(body), foldout_core::translate::Lang::En);
    let stmt = "Layout.fits {X : Type} (self : Layout X) (a a_1 : X) : Prop";
    let other = text(of("Layout.fits", stmt), a("self.1 a a_1"));
    assert!(other.contains("means: `self.1 a a_1`."), "{other}");
    let more = text(subject, not(a("self.1 a a_1")));
    assert!(more.contains("means: it is not true"), "{more}");
}

/// `Box.color (self : Box) (x : α) : ℕ`: the signature names the arguments of the field, so the type
/// comes from the constructor.
#[test]
fn type_of_a_field_with_named_arguments() {
    let reads = |color: &str, more: Binder, constructor: &Tree| {
        let tree = Tree {
            binders: vec![implicit("n", "ℕ"), obj("self", "Box n"), more],
            value: Some("self.2 x".to_owned()),
            ..Tree::default()
        };
        let subject = Subject {
            constructor: Some(constructor),
            ..def("Box.color", color)
        };
        let text = read(subject, &tree, foldout_core::translate::Lang::En);
        text.lines().last().unwrap().to_owned()
    };
    let stmt = "Box.color {n : ℕ} (self : Box n) (x : Fin n) : T x";
    let of = |size: &str, ty: &str| data([implicit(size, "ℕ"), obj("side", "ℝ"), fun("color", ty)]);
    let x = || obj("x", "Fin n");
    assert_eq!(
        reads(stmt, x(), &of("n", "(x : Fin n) → T x")),
        "`Box.color self` is the field `color` of `self`, of type `(x : Fin n) → T x`."
    );
    // The type is written with a name that the reading does not have: another field, another
    // parameter, a variable without a name, a hidden proof.
    let short = "`Box.color self` is the field `color` of `self`.";
    for constructor in [
        of("n", "Fin side → T"),
        of("m", "Fin m → T"),
        of("n", "(x : n✝) → T"),
        of("n", "Fin ⟨n, ⋯⟩ → T"),
    ] {
        assert_eq!(reads(stmt, x(), &constructor), short);
    }
}

// ---------------------------------------------------------------- sets

#[test]
fn sets() {
    check_as(
        def("S", "S : Set ℝ"),
        &set([], obj("x", "ℝ"), a("x ^ 2 < 2")),
        "`S` est l'ensemble des réels `x` tels que `x ^ 2 < 2`.",
        "`S` is the set of all real numbers `x` such that `x ^ 2 < 2`.",
    );
    check_as(
        def("carrier", "carrier (c : Cylinder) : Set Space"),
        &set(
            [obj("c", "Cylinder")],
            obj("z", "Space"),
            ex(
                [obj("b", "Space")],
                and([
                    a("b ∈ c.base"),
                    ex([obj("r", "ℝ")], a("z = b + r • c.axis")),
                ]),
            ),
        ),
        "
        Soit `c` de type `Cylinder`.
        `carrier c` est l'ensemble des `z : Space` tels qu'il existe `b ∈ c.base` tel qu'il existe un réel `r` tel que `z = b + r • c.axis`.",
        "
        Let `c` be of type `Cylinder`.
        `carrier c` is the set of all `z : Space` such that there exists `b ∈ c.base` such that there exists a real number `r` such that `z = b + r • c.axis`.",
    );
    check_as(
        def("S", "S : Set (ℕ → ℝ)"),
        &set([], fun("f", "ℕ → ℝ"), not(a("Bounded f"))),
        "`S` est l'ensemble des fonctions `f : ℕ → ℝ` telles qu'il ne soit pas vrai que `Bounded f`.",
        "`S` is the set of all functions `f : ℕ → ℝ` such that it is not true that `Bounded f`.",
    );
    check_as(
        def("S", "S : Set X"),
        &set([], obj("", "X"), a("P")),
        "`S` est l'ensemble des objets de type `X` tels que `P`.",
        "`S` is the set of all objects of type `X` such that `P`.",
    );
}

#[test]
fn sets_with_lists() {
    check_as(
        def("K", "K : Set Space"),
        &set(
            [],
            obj("z", "Space"),
            ex(
                [obj("x", "ℝ"), obj("t", "ℝ")],
                and([a("0 ≤ t"), a("|x| ≤ 1 - t"), a("z = point x t")]),
            ),
        ),
        "
        `K` est l'ensemble des `z : Space` tels qu'il existe des réels `x` et `t` tels que :
        - `0 ≤ t`
        - `|x| ≤ 1 - t`
        - `z = point x t`",
        "
        `K` is the set of all `z : Space` such that there exist real numbers `x` and `t` such that:
        - `0 ≤ t`
        - `|x| ≤ 1 - t`
        - `z = point x t`",
    );
    check_as(
        def("K", "K : Set Space"),
        &set([], obj("z", "Space"), and([a("A"), a("B")])),
        "
        `K` est l'ensemble des `z : Space` tels que :
        - `A`
        - `B`",
        "
        `K` is the set of all `z : Space` such that:
        - `A`
        - `B`",
    );
    check_as(
        def("K", "K : Set Space"),
        &set([], obj("z", "Space"), or([a("A"), a("B")])),
        "
        `K` est l'ensemble des `z : Space` tels qu'au moins un des énoncés suivants soit vrai :
        - `A`
        - `B`",
        "
        `K` is the set of all `z : Space` such that at least one of the following statements is true:
        - `A`
        - `B`",
    );
}

#[test]
fn sets_with_a_bound() {
    check_as(
        def("S", "S : Set X"),
        &set([], obj("x", "X"), and([a("x ∈ T"), a("P")])),
        "`S` est l'ensemble des `x ∈ T` tels que `P`.",
        "`S` is the set of all `x ∈ T` such that `P`.",
    );
    check_as(
        def("S", "S : Set ℝ"),
        &set([], obj("x", "ℝ"), and([a("x > 0"), a("P"), a("Q")])),
        "
        `S` est l'ensemble des réels `x > 0` tels que :
        - `P`
        - `Q`",
        "
        `S` is the set of all real numbers `x > 0` such that:
        - `P`
        - `Q`",
    );
    // Nothing would be left to say.
    check_as(
        def("S", "S : Set X"),
        &set([], obj("x", "X"), a("x ∈ T")),
        "`S` est l'ensemble des `x : X` tels que `x ∈ T`.",
        "`S` is the set of all `x : X` such that `x ∈ T`.",
    );
}

// ---------------------------------------------------------------- structures

fn structure<'a>(name: &'a str, tag: &'a str, stmt: &'a str, constructor: &'a Tree) -> Subject<'a> {
    Subject {
        tag: Some(tag),
        stmt: Some(stmt),
        constructor: Some(constructor),
        ..named(name, Kind::Inductive)
    }
}

#[test]
fn structure_with_data_and_properties() {
    let constructor = data([
        obj("axis", "Space"),
        obj("base", "Set Space"),
        obj("height", "ℝ"),
        obj("index", "ℤ"),
        fun("color", "Space → Fin 3"),
        obj("good", "Prop"),
        sort("I"),
        hyp("unit_axis", a("‖axis‖ = 1")),
        hyp(
            "triangular",
            ex([fun("v", "Fin 3 → Space")], and([a("A v"), a("B v")])),
        ),
        hyp("either", or([a("C"), a("D")])),
    ]);
    check_as(
        structure(
            "Cylinder",
            "structure",
            "OAI.Cylinder : Type 1",
            &constructor,
        ),
        &Tree::default(),
        "
        Un `Cylinder` est la donnée de :
        - `axis` de type `Space`
        - `base` de type `Set Space`
        - un réel `height`
        - un entier relatif `index`
        - une fonction `color` de type `Space → Fin 3`
        - une proposition `good`
        - un type `I`
        vérifiant :
        - (`unit_axis`) `‖axis‖ = 1`
        - (`triangular`) il existe une fonction `v : Fin 3 → Space` telle que :
          - `A v`
          - `B v`
        - (`either`) `C` ou `D`",
        "
        A `Cylinder` consists of:
        - `axis` of type `Space`
        - `base` of type `Set Space`
        - a real number `height`
        - an integer `index`
        - a function `color` of type `Space → Fin 3`
        - a proposition `good`
        - a type `I`
        satisfying:
        - (`unit_axis`) `‖axis‖ = 1`
        - (`triangular`) there exists a function `v : Fin 3 → Space` such that:
          - `A v`
          - `B v`
        - (`either`) `C` or `D`",
    );
}

#[test]
fn structure_with_parameters() {
    let constructor = data([
        implicit("n", "ℕ"),
        inst("inst", "NeZero' n"),
        obj("val", "Fin n"),
        obj("inv", "Fin n"),
        hyp("val_inv", a("val * inv = 1")),
    ]);
    let tree = data([obj("n", "ℕ"), inst("", "NeZero' n")]);
    check_as(
        structure(
            "Inv",
            "structure",
            "Inv (n : ℕ) [NeZero' n] : Type",
            &constructor,
        ),
        &tree,
        "
        Soit `n` un entier naturel.
        On suppose la structure `NeZero' n`.
        Un `Inv n` est la donnée de :
        - `val` de type `Fin n`
        - `inv` de type `Fin n`
        vérifiant :
        - (`val_inv`) `val * inv = 1`",
        "
        Let `n` be a natural number.
        Assume the structure `NeZero' n`.
        An `Inv n` consists of:
        - `val` of type `Fin n`
        - `inv` of type `Fin n`
        satisfying:
        - (`val_inv`) `val * inv = 1`",
    );
}

#[test]
fn classes() {
    let alpha = || obj("α", "Type u");
    let constructor = data([
        binder("α", "Type u", Info::Implicit, Class::Sort, None),
        inst("toLE", "LE α"),
        inst("toLT", "LT α"),
        hyp("le_refl", all([obj("a", "α")], a("a ≤ a"))),
        binder("min", "α → α → α", Info::Explicit, Class::Fn, None),
        fact("toFine", "Fine α"),
    ]);
    let tree = data([Binder {
        class: Class::Sort,
        ..alpha()
    }]);
    check_as(
        structure(
            "Preorder",
            "class",
            "Preorder (α : Type u) : Type u",
            &constructor,
        ),
        &tree,
        "
        Soit `α` un type.
        Une structure `Preorder α` est la donnée de :
        - une structure `LE α` (`toLE`)
        - une structure `LT α` (`toLT`)
        - une fonction `min` de type `α → α → α`
        vérifiant :
        - (`le_refl`) pour tout `a : α`, `a ≤ a`
        - (`toFine`) `Fine α`",
        "
        Let `α` be a type.
        A structure `Preorder α` consists of:
        - a structure `LE α` (`toLE`)
        - a structure `LT α` (`toLT`)
        - a function `min` of type `α → α → α`
        satisfying:
        - (`le_refl`) for every `a : α`, `a ≤ a`
        - (`toFine`) `Fine α`",
    );
    let constructor = data([
        binder("α", "Type u", Info::Implicit, Class::Sort, None),
        fun("npow", "ℕ → α → α"),
    ]);
    check_as(
        structure("NPow", "class", "NPow (α : Type u) : Type u", &constructor),
        &tree,
        "
        Soit `α` un type.
        Une structure `NPow α` est la donnée de :
        - une fonction `npow` de type `ℕ → α → α`",
        "
        Let `α` be a type.
        A structure `NPow α` consists of:
        - a function `npow` of type `ℕ → α → α`",
    );
}

/// A structure that is a proposition holds when each of its fields does.
#[test]
fn propositional_structures() {
    let binders = || {
        [
            binder("M", "Type u", Info::Implicit, Class::Sort, None),
            inst("", "Monoid M"),
        ]
    };
    let mut tree = data(binders());
    tree.binders.push(obj("p", "M"));
    let mut constructor = data(binders());
    constructor.binders.extend([
        implicit("p", "M"),
        hyp("not_unit", not(a("IsUnit p"))),
        hyp(
            "unit_or",
            all(
                [obj("a", "M"), obj("b", "M")],
                imp(a("p = a * b"), or([a("IsUnit a"), a("IsUnit b")])),
            ),
        ),
    ]);
    check_as(
        structure(
            "Irreducible",
            "structure",
            "Irreducible {M : Type u} [Monoid M] (p : M) : Prop",
            &constructor,
        ),
        &tree,
        "
        Soit `M` un type.
        On suppose la structure `Monoid M`.
        Soit `p` de type `M`.
        `Irreducible p` signifie :
        - (`not_unit`) il n'est pas vrai que `IsUnit p`
        - (`unit_or`) pour tous `a` et `b` de type `M`, si `p = a * b`, alors au moins un des énoncés suivants est vrai :
          - `IsUnit a`
          - `IsUnit b`",
        "
        Let `M` be a type.
        Assume the structure `Monoid M`.
        Let `p` be of type `M`.
        `Irreducible p` means:
        - (`not_unit`) it is not true that `IsUnit p`
        - (`unit_or`) for all `a` and `b` of type `M`, if `p = a * b`, then at least one of the following statements is true:
          - `IsUnit a`
          - `IsUnit b`",
    );
}

/// The fields cannot be split into data, then properties, or do not say everything.
#[test]
fn structures_that_keep_the_short_sentence() {
    let n = || obj("n", "ℕ");
    let pos = || hyp("pos", a("0 < n"));
    let neutral = |tag, stmt: &str, binders: &[Binder], tree: &Tree, proposition: bool| {
        let constructor = Tree {
            binders: binders.to_vec(),
            ..Tree::default()
        };
        let (fr, en) = if proposition {
            ("une proposition définie", "a proposition defined")
        } else {
            ("un type défini", "a type defined")
        };
        let lead = |s| if tree.binders.is_empty() { "" } else { s };
        let argument = if tree.binders.is_empty() { "" } else { " k" };
        check_as(
            structure("T", tag, stmt, &constructor),
            tree,
            &format!(
                "{}`T{argument}` est {fr} par ses champs.",
                lead("Soit `k` un entier naturel.\n")
            ),
            &format!(
                "{}`T{argument}` is {en} by its fields.",
                lead("Let `k` be a natural number.\n")
            ),
        );
    };
    let alone = Tree::default();
    let of_k = data([obj("k", "ℕ")]);
    // The type of a datum uses a property written before it, openly or not.
    let linked = [n(), pos(), obj("i", "F n pos")];
    neutral("structure", "T : Type", &linked, &alone, false);
    let hidden = [n(), pos(), obj("i", "F ⟨n, ⋯⟩")];
    neutral("structure", "T : Type", &hidden, &alone, false);
    // The property binds `m`, a datum declared after it has this name.
    let reused = [
        n(),
        hyp("h", all([obj("m", "ℕ")], a("n ≤ m"))),
        obj("m", "ℕ"),
    ];
    neutral("structure", "T : Type", &reused, &alone, false);
    // "There exists `n`", without giving it.
    neutral("structure", "T : Prop", &[n(), pos()], &alone, true);
    // No data in a type.
    neutral("structure", "T : Type", &[hyp("h", a("A"))], &alone, false);
    // A parameter that no field shows is not a warning. An order is, see
    // `structures_given_as_arguments`.
    let hidden = data([n(), obj("x", "V")]);
    check_as(
        structure("T", "structure", "T (n : ℕ) : Type", &hidden),
        &data([n()]),
        "
        Soit `n` un entier naturel.
        Un `T n` est la donnée de :
        - `x` de type `V`",
        "
        Let `n` be a natural number.
        A `T n` consists of:
        - `x` of type `V`",
    );
    // The constructor has other parameters.
    neutral("structure", "T (k : ℕ) : Type", &[n(), pos()], &of_k, false);
    neutral("class", "T (k : ℕ) : Type", &[], &of_k, false);
    neutral(
        "structure",
        "T (k : ℕ) : Type",
        &[obj("k", "ℤ"), n()],
        &of_k,
        false,
    );
    // A field without a name.
    neutral("structure", "T : Type", &[n(), obj("", "ℕ")], &alone, false);
}

/// `class Working (f : Flavor) : Prop`: whoever reads "defined by its fields" looks for a condition.
#[test]
fn structures_without_a_field() {
    let constructor = data([implicit("k", "ℕ")]);
    let of = |tag, stmt| structure("T", tag, stmt, &constructor);
    let tree = data([obj("k", "ℕ")]);
    check_as(
        of("class", "T (k : ℕ) : Prop"),
        &tree,
        "
        Soit `k` un entier naturel.
        `T k` n'a aucun champ : cette propriété est toujours vraie.",
        "
        Let `k` be a natural number.
        `T k` has no field: this property always holds.",
    );
    check_as(
        of("structure", "T (k : ℕ) : Type"),
        &tree,
        "Soit `k` un entier naturel.\n`T k` n'a aucun champ.",
        "Let `k` be a natural number.\n`T k` has no field.",
    );
    // The constructor is not known: nothing tells that there is no field.
    let unknown = Subject {
        constructor: None,
        ..of("class", "T (k : ℕ) : Prop")
    };
    let text = read(unknown, &tree, foldout_core::translate::Lang::En);
    assert!(text.ends_with("`T k` is a proposition defined by its fields."));
}

// ---------------------------------------------------------------- scoped names

/// Both hypotheses bind `x`, then `x` is an argument: it stays below them.
#[test]
fn the_same_name_twice() {
    check(
        &theorem(
            [
                hyp("h₁", all([obj("x", "ℝ")], a("P x"))),
                hyp("h₂", ex([obj("x", "ℝ")], a("Q x"))),
                obj("x", "ℝ"),
                obj("y", "ℝ"),
                hyp("hx", a("0 < x")),
            ],
            all([obj("z", "ℝ")], a("R x y z")),
        ),
        "
        On suppose :
        - (`h₁`) pour tout réel `x`, `P x`
        - (`h₂`) il existe un réel `x` tel que `Q x`
        Soient `x` et `y` deux réels.
        On suppose :
        - (`hx`) `0 < x`
        Alors pour tout réel `z`, `R x y z`.",
        "
        Suppose:
        - (`h₁`) for every real number `x`, `P x`
        - (`h₂`) there exists a real number `x` such that `Q x`
        Let `x` and `y` be real numbers.
        Suppose:
        - (`hx`) `0 < x`
        Then for every real number `z`, `R x y z`.",
    );
}

/// `x` is bound inside the type class: the real number `x` is declared after it.
#[test]
fn a_type_class_with_the_same_name() {
    check(
        &theorem(
            [
                obj("y", "ℝ"),
                fact("inst", "Fact (∀ x, 0 ≤ f x)"),
                obj("x", "ℝ"),
            ],
            a("0 ≤ f x + y"),
        ),
        "
        Soit `y` un réel.
        On suppose la propriété `Fact (∀ x, 0 ≤ f x)`.
        Soit `x` un réel.
        Alors `0 ≤ f x + y`.",
        "
        Let `y` be a real number.
        Assume the property `Fact (∀ x, 0 ≤ f x)`.
        Let `x` be a real number.
        Then `0 ≤ f x + y`.",
    );
}

/// `h` names two different facts: the conjunctions are not merged.
#[test]
fn the_same_label_twice() {
    let part = |t: &str, u: &str| ex([hyp("h", a(t))], a(u));
    says(
        and([part("A", "B h"), part("C", "D h")]),
        "
        Tous les énoncés suivants sont vrais :
        - `A` (`h`) et `B h`
        - `C` (`h`) et `D h`",
        "
        All of the following statements are true:
        - `A` (`h`) and `B h`
        - `C` (`h`) and `D h`",
    );
    says(
        imp(part("A", "B h"), all([hyp("h", a("C"))], a("D h"))),
        "Si (`A` (`h`) et `B h`) et `C` (`h`), alors `D h`.",
        "If (`A` (`h`) and `B h`) and `C` (`h`), then `D h`.",
    );
    says(
        imp(part("A", "B h"), all([obj("h", "ℝ")], a("D h"))),
        "Si (`A` (`h`) et `B h`), alors pour tout réel `h`, `D h`.",
        "If (`A` (`h`) and `B h`), then for every real number `h`, `D h`.",
    );
    // Different names: one list.
    says(
        and([part("A", "B h"), a("C")]),
        "`A` (`h`), `B h` et `C`.",
        "`A` (`h`), `B h` and `C`.",
    );
}

/// The bound is read on the variable just introduced, not on another one with the same name.
#[test]
fn bounds_of_the_same_name() {
    let bounded = |s: &str| all([obj("x", "X")], imp(a(&format!("x ∈ {s}")), a("P x")));
    says(
        and([bounded("S"), bounded("T")]),
        "
        Tous les énoncés suivants sont vrais :
        - pour tout `x ∈ S`, `P x`
        - pour tout `x ∈ T`, `P x`",
        "
        All of the following statements are true:
        - for every `x ∈ S`, `P x`
        - for every `x ∈ T`, `P x`",
    );
}
