//! Exact readings, in both languages.

mod common;
use common::*;
use foldout_core::jsonl::Kind;
use foldout_core::translate::{Lang, Subject};
use foldout_core::tree::{Binder, Class, Filter, Info, Side, Tree};

// ---------------------------------------------------------------- arguments

#[test]
fn whole_theorem() {
    check(
        &theorem(
            [
                implicit("k", "ℕ"),
                obj("s", "ℝ"),
                hyp("hs", a("0 < s")),
                obj("r", "ℝ"),
                fun("center", "I → X"),
                hyp(
                    "hcover",
                    all(
                        [obj("x", "X")],
                        ex([obj("i", "I")], a("dist x (center i) ≤ r")),
                    ),
                ),
            ],
            a("s ≤ r"),
        ),
        "
        Soit `k` un entier naturel.
        Soient `s` et `r` deux réels.
        Soit `center` une fonction de type `I → X`.
        On suppose :
        - (`hs`) `0 < s`
        - (`hcover`) pour tout `x : X`, il existe `i : I` tel que `dist x (center i) ≤ r`
        Alors `s ≤ r`.",
        "
        Let `k` be a natural number.
        Let `s` and `r` be real numbers.
        Let `center` be a function of type `I → X`.
        Suppose:
        - (`hs`) `0 < s`
        - (`hcover`) for every `x : X`, there exists `i : I` such that `dist x (center i) ≤ r`
        Then `s ≤ r`.",
    );
}

#[test]
fn every_simple_type() {
    check(
        &theorem(
            [
                obj("n", "ℕ"),
                obj("m", "ℤ"),
                obj("q", "ℚ"),
                obj("x", "ℝ"),
                obj("z", "ℂ"),
                obj("p", "Prop"),
                sort("X"),
                obj("s", "Set X"),
            ],
            a("P"),
        ),
        "
        Soit `n` un entier naturel.
        Soit `m` un entier relatif.
        Soit `q` un rationnel.
        Soit `x` un réel.
        Soit `z` un complexe.
        Soit `p` une proposition.
        Soit `X` un type.
        Soit `s` de type `Set X`.
        Alors `P`.",
        "
        Let `n` be a natural number.
        Let `m` be an integer.
        Let `q` be a rational number.
        Let `x` be a real number.
        Let `z` be a complex number.
        Let `p` be a proposition.
        Let `X` be a type.
        Let `s` be of type `Set X`.
        Then `P`.",
    );
}

#[test]
fn groups_and_agreement() {
    check(
        &theorem(
            [
                obj("a", "ℤ"),
                obj("b", "ℤ"),
                obj("c", "ℤ"),
                obj("p", "Prop"),
                obj("q", "Prop"),
                fun("f", "ℕ → ℝ"),
                fun("g", "ℕ → ℝ"),
                obj("x", "X"),
                obj("y", "X"),
            ],
            a("P"),
        ),
        "
        Soient `a`, `b` et `c` trois entiers relatifs.
        Soient `p` et `q` deux propositions.
        Soient `f` et `g` deux fonctions de type `ℕ → ℝ`.
        Soient `x` et `y` de type `X`.
        Alors `P`.",
        "
        Let `a`, `b` and `c` be integers.
        Let `p` and `q` be propositions.
        Let `f` and `g` be functions of type `ℕ → ℝ`.
        Let `x` and `y` be of type `X`.
        Then `P`.",
    );
}

#[test]
fn more_than_ten_variables() {
    let names = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"];
    let tree = theorem(names.map(|n| obj(n, "ℝ")), a("P"));
    check(
        &tree,
        "
        Soient `a`, `b`, `c`, `d`, `e`, `f`, `g`, `h`, `i`, `j` et `k` 11 réels.
        Alors `P`.",
        "
        Let `a`, `b`, `c`, `d`, `e`, `f`, `g`, `h`, `i`, `j` and `k` be real numbers.
        Then `P`.",
    );
}

#[test]
fn anonymous_arguments() {
    check(
        &theorem(
            [
                obj("", "ℕ"),
                obj("", "ℕ"),
                obj("", "X"),
                fun("", "X → X"),
                hyp("", a("A")),
            ],
            a("B"),
        ),
        "
        On se donne deux entiers naturels.
        On se donne un objet de type `X`.
        On se donne une fonction de type `X → X`.
        On suppose :
        - `A`
        Alors `B`.",
        "
        Let two natural numbers be given.
        Let an object of type `X` be given.
        Let a function of type `X → X` be given.
        Suppose:
        - `A`
        Then `B`.",
    );
}

#[test]
fn structures_and_properties() {
    check(
        &theorem(
            [
                sort("E"),
                inst("inst", "NormedAddCommGroup E"),
                inst("", "NormedSpace ℝ E"),
                fact("inst_1", "CompleteSpace E"),
                sort("F"),
                inst("hF", "Fintype F"),
                obj("x", "E"),
            ],
            a("P"),
        ),
        "
        Soient `E` et `F` deux types.
        On suppose les structures `NormedAddCommGroup E`, `NormedSpace ℝ E` et `Fintype F` (`hF`), ainsi que la propriété `CompleteSpace E`.
        Soit `x` de type `E`.
        Alors `P`.",
        "
        Let `E` and `F` be types.
        Assume the structures `NormedAddCommGroup E`, `NormedSpace ℝ E` and `Fintype F` (`hF`), together with the property `CompleteSpace E`.
        Let `x` be of type `E`.
        Then `P`.",
    );
    check(
        &theorem([obj("p", "ℕ"), fact("", "Fact (Nat.Prime p)")], a("P")),
        "
        Soit `p` un entier naturel.
        On suppose la propriété `Fact (Nat.Prime p)`.
        Alors `P`.",
        "
        Let `p` be a natural number.
        Assume the property `Fact (Nat.Prime p)`.
        Then `P`.",
    );
    // The automatic name is shown when a formula uses it.
    check(
        &theorem(
            [sort("E"), inst("inst_1", "Group E")],
            a("@mul E inst_1 = f"),
        ),
        "
        Soit `E` un type.
        On suppose la structure `Group E` (`inst_1`).
        Alors `@mul E inst_1 = f`.",
        "
        Let `E` be a type.
        Assume the structure `Group E` (`inst_1`).
        Then `@mul E inst_1 = f`.",
    );
}

/// A variable whose type can use a structure is not declared before it.
#[test]
fn variable_stays_below_its_structures() {
    check(
        &theorem(
            [
                sort("X"),
                obj("x", "X"),
                hyp("h", a("x = x")),
                inst("", "TopologicalSpace X"),
                obj("f", "C(X, ℝ)"),
                obj("t", "ℝ"),
            ],
            a("P"),
        ),
        "
        Soit `X` un type.
        Soit `x` de type `X`.
        On suppose la structure `TopologicalSpace X`.
        Soit `f` de type `C(X, ℝ)`.
        Soit `t` un réel.
        On suppose :
        - (`h`) `x = x`
        Alors `P`.",
        "
        Let `X` be a type.
        Let `x` be of type `X`.
        Assume the structure `TopologicalSpace X`.
        Let `f` be of type `C(X, ℝ)`.
        Let `t` be a real number.
        Suppose:
        - (`h`) `x = x`
        Then `P`.",
    );
}

/// `y` depends on `h`: it stays below, and so do the hypotheses about `y`.
#[test]
fn dependent_variable_stays_below_the_hypothesis() {
    check(
        &theorem(
            [
                obj("x", "ℝ"),
                hyp("h", a("x ∈ S")),
                obj("n", "ℕ"),
                obj("y", "F ⟨x, h⟩"),
                hyp("hy", a("y = 0")),
                obj("z", "Fin n"),
            ],
            a("P"),
        ),
        "
        Soit `x` un réel.
        Soit `n` un entier naturel.
        On suppose :
        - (`h`) `x ∈ S`
        Soit `y` de type `F ⟨x, h⟩`.
        Soit `z` de type `Fin n`.
        On suppose :
        - (`hy`) `y = 0`
        Alors `P`.",
        "
        Let `x` be a real number.
        Let `n` be a natural number.
        Suppose:
        - (`h`) `x ∈ S`
        Let `y` be of type `F ⟨x, h⟩`.
        Let `z` be of type `Fin n`.
        Suppose:
        - (`hy`) `y = 0`
        Then `P`.",
    );
}

/// `h'` and `hᵀ`: only the second one mentions `h`. `⋯` can hide any hypothesis.
#[test]
fn mentions_are_whole_identifiers() {
    let fr = |ty: &str| {
        let tree = theorem([obj("x", "X"), hyp("h", a("A")), obj("y", ty)], a("P"));
        read(
            named("t", Kind::Theorem),
            &tree,
            foldout_core::translate::Lang::Fr,
        )
    };
    assert!(fr("F h'").find("`y`") < fr("F h'").find("(`h`)"));
    for ty in ["F hᵀ", "F h.le", "F ⟨x, ⋯⟩"] {
        assert!(fr(ty).find("`y`") > fr(ty).find("(`h`)"), "{ty}");
    }
}

/// `«λ»` is one name. The property is about it: it comes after.
#[test]
fn quoted_names_are_names() {
    for name in ["«λ»", "«Σ»", "«a b»"] {
        check(
            &theorem(
                [
                    sort("α"),
                    inst("", "Str α"),
                    fun(name, "ℕ → ℕ"),
                    fact("", &format!("Hom {name}")),
                ],
                a("P"),
            ),
            &format!(
                "
        Soit `α` un type.
        On suppose la structure `Str α`.
        Soit `{name}` une fonction de type `ℕ → ℕ`.
        On suppose la propriété `Hom {name}`.
        Alors `P`."
            ),
            &format!(
                "
        Let `α` be a type.
        Assume the structure `Str α`.
        Let `{name}` be a function of type `ℕ → ℕ`.
        Assume the property `Hom {name}`.
        Then `P`."
            ),
        );
    }
}

/// Lean prints `a ≤ b` for two orders, or `↑↑x` for two conversions.
#[test]
fn formulas_that_look_alike() {
    let alike = |formulas: &[&str], tree: Tree| Tree {
        alike: formulas.iter().map(|f| (*f).to_owned()).collect(),
        ..tree
    };
    let orders = || {
        [
            sort("α"),
            inst("i", "LE α"),
            inst("j", "LE α"),
            obj("a", "α"),
            obj("b", "α"),
            hyp("h", a("a ≤ b")),
        ]
    };
    check(
        &alike(&["a ≤ b"], theorem(orders(), a("a ≤ b"))),
        "
        Soit `α` un type.
        On suppose les structures `LE α` (`i`) et `LE α` (`j`).
        Soient `a` et `b` de type `α`.
        On suppose :
        - (`h`) `a ≤ b`
        Alors `a ≤ b`.
        `a ≤ b` apparaît plusieurs fois, mais Lean cache une différence : le sens n'est pas forcément le même partout.",
        "
        Let `α` be a type.
        Assume the structures `LE α` (`i`) and `LE α` (`j`).
        Let `a` and `b` be of type `α`.
        Suppose:
        - (`h`) `a ≤ b`
        Then `a ≤ b`.
        `a ≤ b` appears more than once, but Lean hides a difference: the meaning is not necessarily the same everywhere.",
    );
    // The two sides of a relation, on one line.
    check(
        &alike(&["↑↑x"], theorem([obj("x", "ℝ≥0")], a("↑↑x = ↑↑x"))),
        "
        Soit `x` de type `ℝ≥0`.
        Alors `↑↑x = ↑↑x`.
        `↑↑x` apparaît plusieurs fois, mais Lean cache une différence : le sens n'est pas forcément le même partout.",
        "
        Let `x` be of type `ℝ≥0`.
        Then `↑↑x = ↑↑x`.
        `↑↑x` appears more than once, but Lean hides a difference: the meaning is not necessarily the same everywhere.",
    );
    // One sentence, whatever the number of formulas.
    check(
        &alike(
            &["A", "B"],
            theorem([], iff(and([a("A"), a("B")]), and([a("A"), a("B")]))),
        ),
        "
        Les deux énoncés suivants sont équivalents :
        - `A` et `B`
        - `A` et `B`
        `A` et `B` apparaissent plusieurs fois, mais Lean cache une différence : le sens n'est pas forcément le même partout.",
        "
        The following two statements are equivalent:
        - `A` and `B`
        - `A` and `B`
        `A` and `B` appear more than once, but Lean hides a difference: the meaning is not necessarily the same everywhere.",
    );
    // Two filters.
    let along = |p: &str| evt(along("atTop"), obj("x", "α"), a(p));
    check_notes(
        named("t", Kind::Theorem),
        &alike(&["atTop"], theorem([], imp(along("P x"), along("Q x")))),
        "
        Si (pour presque tout `x : α`, au sens du filtre `atTop`, `P x`), alors pour presque tout `x : α`, au sens du filtre `atTop`, `Q x`.
        `atTop` apparaît plusieurs fois, mais Lean cache une différence : le sens n'est pas forcément le même partout.",
        "
        If (for almost every `x : α`, in the sense of the filter `atTop`, `P x`), then for almost every `x : α`, in the sense of the filter `atTop`, `Q x`.
        `atTop` appears more than once, but Lean hides a difference: the meaning is not necessarily the same everywhere.",
        &[FILTER],
    );
    // Nothing is said of a formula that the reading does not repeat.
    says_only(&alike(&["a ≤ b"], theorem([], a("a ≤ b"))), "`a ≤ b`.");
    says_only(&theorem([], imp(a("A"), a("A"))), "Si `A`, alors `A`.");
}

#[track_caller]
fn says_only(tree: &Tree, fr: &str) {
    let lang = foldout_core::translate::Lang::Fr;
    assert_eq!(read(named("t", Kind::Theorem), tree, lang), fr);
}

#[test]
fn contradiction() {
    check(
        &theorem([hyp("h", a("A"))], a("False")),
        "
        On suppose :
        - (`h`) `A`
        Alors on obtient une contradiction (`False`).",
        "
        Suppose:
        - (`h`) `A`
        Then we reach a contradiction (`False`).",
    );
}

// ---------------------------------------------------------------- quantifiers

#[test]
fn quantified_simple_types() {
    says(
        all([obj("x", "ℝ")], ex([obj("n", "ℕ")], a("x < n"))),
        "Pour tout réel `x`, il existe un entier naturel `n` tel que `x < n`.",
        "For every real number `x`, there exists a natural number `n` such that `x < n`.",
    );
    says(
        all([obj("p", "Prop")], exu([obj("m", "ℤ")], a("P"))),
        "Pour toute proposition `p`, il existe un unique entier relatif `m` tel que `P`.",
        "For every proposition `p`, there exists a unique integer `m` such that `P`.",
    );
    says(
        all([sort("X")], ex([fun("f", "X → ℝ")], a("P"))),
        "Pour tout type `X`, il existe une fonction `f : X → ℝ` telle que `P`.",
        "For every type `X`, there exists a function `f : X → ℝ` such that `P`.",
    );
}

#[test]
fn quantified_groups() {
    says(
        all([obj("x", "ℝ"), obj("y", "ℝ"), obj("i", "I")], a("P")),
        "Pour tous réels `x` et `y` et tout `i : I`, `P`.",
        "For all real numbers `x` and `y` and every `i : I`, `P`.",
    );
    says(
        all(
            [
                obj("x", "X"),
                obj("y", "X"),
                fun("f", "T"),
                fun("g", "T"),
                obj("n", "ℕ"),
            ],
            a("P"),
        ),
        "Pour tous `x` et `y` de type `X`, toutes fonctions `f` et `g` de type `T` et tout entier naturel `n`, `P`.",
        "For all `x` and `y` of type `X`, all functions `f` and `g` of type `T` and every natural number `n`, `P`.",
    );
    says(
        ex([obj("a", "ℝ"), obj("b", "ℝ")], a("P")),
        "Il existe des réels `a` et `b` tels que `P`.",
        "There exist real numbers `a` and `b` such that `P`.",
    );
    says(
        ex([fun("f", "T"), obj("p", "Prop")], a("P")),
        "Il existe une fonction `f : T` et une proposition `p` telles que `P`.",
        "There exist a function `f : T` and a proposition `p` such that `P`.",
    );
    says(
        ex([obj("x", "X"), fun("f", "T")], a("P")),
        "Il existe `x : X` et une fonction `f : T` tels que `P`.",
        "There exist `x : X` and a function `f : T` such that `P`.",
    );
}

#[test]
fn quantified_anonymous() {
    says(
        ex([obj("", "ℕ")], a("P")),
        "Il existe un entier naturel tel que `P`.",
        "There exists a natural number such that `P`.",
    );
    says(
        all([obj("", "T")], a("P")),
        "Pour tout objet de type `T`, `P`.",
        "For every object of type `T`, `P`.",
    );
    says(
        ex([inst("", "Fintype X")], a("P")),
        "Il existe une structure `Fintype X` telle que `P`.",
        "There exists a structure `Fintype X` such that `P`.",
    );
    says(
        exu([obj("", "T")], a("P")),
        "Il existe un unique objet de type `T` tel que `P`.",
        "There exists a unique object of type `T` such that `P`.",
    );
}

#[test]
fn bounded_quantifiers() {
    says(
        all([obj("x", "X")], imp(a("x ∈ S"), a("P"))),
        "Pour tout `x ∈ S`, `P`.",
        "For every `x ∈ S`, `P`.",
    );
    says(
        all(
            [obj("ε", "ℝ")],
            imp(a("ε > 0"), ex([obj("δ", "ℝ")], and([a("δ > 0"), a("P")]))),
        ),
        "Pour tout réel `ε > 0`, il existe un réel `δ > 0` tel que `P`.",
        "For every real number `ε > 0`, there exists a real number `δ > 0` such that `P`.",
    );
    // The type of `x` is not visible in `x < y`: it is kept.
    says(
        all([obj("x", "α")], imp(a("x < y"), a("P"))),
        "Pour tout `x : α` vérifiant `x < y`, `P`.",
        "For every `x : α` satisfying `x < y`, `P`.",
    );
    // Only the last variable is bounded.
    says(
        all([obj("m", "ℕ"), obj("n", "ℕ")], imp(a("n ≥ m"), a("P"))),
        "Pour tout entier naturel `m` et tout entier naturel `n ≥ m`, `P`.",
        "For every natural number `m` and every natural number `n ≥ m`, `P`.",
    );
    says(
        exu([obj("x", "X")], and([a("x ∈ S"), a("P")])),
        "Il existe un unique `x ∈ S` tel que `P`.",
        "There exists a unique `x ∈ S` such that `P`.",
    );
    // A set with a name tells the type of `x`. A literal, an interval or `univ` does not.
    for set in ["c.base", "«my set»", "c.«my set»"] {
        says(
            all([obj("x", "X")], imp(a(&format!("x ∉ {set}")), a("P"))),
            &format!("Pour tout `x ∉ {set}`, `P`."),
            &format!("For every `x ∉ {set}`, `P`."),
        );
    }
    for set in [
        "[1, 2]",
        "Set.Icc 0 1",
        "Set.univ",
        "univ",
        "∅",
        "f y",
        "S ∩ T",
    ] {
        says(
            ex([obj("x", "Fin 3")], and([a(&format!("x ∈ {set}")), a("P")])),
            &format!("Il existe `x : Fin 3` vérifiant `x ∈ {set}` tel que `P`."),
            &format!("There exists `x : Fin 3` satisfying `x ∈ {set}` such that `P`."),
        );
        // The noun tells it.
        says(
            all([obj("x", "ℝ")], imp(a(&format!("x ∈ {set}")), a("P"))),
            &format!("Pour tout réel `x ∈ {set}`, `P`."),
            &format!("For every real number `x ∈ {set}`, `P`."),
        );
    }
    says(
        all([obj("x", "X")], imp(a("x ∈ S"), imp(a("A"), a("P")))),
        "Pour tout `x ∈ S`, si `A`, alors `P`.",
        "For every `x ∈ S`, if `A`, then `P`.",
    );
}

#[test]
fn not_a_bound() {
    for (atom, note) in [
        ("0 < x", "variable on the right"),
        ("x + 1 < y", "expression"),
        ("x' < y", "other variable"),
        ("x = y", "equality"),
    ] {
        says(
            all([obj("x", "ℝ")], imp(a(atom), a("P"))),
            &format!("Pour tout réel `x`, si `{atom}`, alors `P`."),
            &format!("For every real number `x`, if `{atom}`, then `P`."),
        );
        let _ = note;
    }
    // The first variable is not the one just introduced.
    says(
        all([obj("x", "ℝ"), obj("y", "ℝ")], imp(a("x < y"), a("P"))),
        "Pour tous réels `x` et `y`, si `x < y`, alors `P`.",
        "For all real numbers `x` and `y`, if `x < y`, then `P`.",
    );
    // Nothing would be left to say.
    says(
        ex([obj("x", "X")], a("x ∈ S")),
        "Il existe `x : X` tel que `x ∈ S`.",
        "There exists `x : X` such that `x ∈ S`.",
    );
}

/// `∃! x, ∃! y, P` is weaker than a unique pair.
#[test]
fn nested_uniqueness() {
    says(
        exu([obj("x", "ℝ"), obj("y", "ℝ")], a("P")),
        "Il existe un unique réel `x` tel qu'il existe un unique réel `y` tel que `P`.",
        "There exists a unique real number `x` such that there exists a unique real number `y` such that `P`.",
    );
}

#[test]
fn hypotheses_inside_quantifiers() {
    says(
        all(
            [obj("x", "X"), hyp("h", a("x ∈ S")), obj("y", "F h")],
            a("P"),
        ),
        "Pour tout `x : X`, si `x ∈ S` (`h`), alors pour tout `y : F h`, `P`.",
        "For every `x : X`, if `x ∈ S` (`h`), then for every `y : F h`, `P`.",
    );
    says(
        ex([obj("x", "X"), hyp("h", a("x ∈ S"))], a("P h")),
        "
        Il existe `x : X` tel que :
        - (`h`) `x ∈ S`
        - `P h`",
        "
        There exists `x : X` such that:
        - (`h`) `x ∈ S`
        - `P h`",
    );
    says(
        all([hyp("h", or([a("A"), a("B")]))], a("P h")),
        "Si (`A` ou `B`) (`h`), alors `P h`.",
        "If (`A` or `B`) (`h`), then `P h`.",
    );
    says(
        exu([hyp("h", a("A"))], a("P h")),
        "`A` (`h`) et `P h`.",
        "`A` (`h`) and `P h`.",
    );
}

// ---------------------------------------------------------------- precedence

#[test]
fn connectives_alone() {
    says(and([a("A"), a("B")]), "`A` et `B`.", "`A` and `B`.");
    says(
        and([a("A"), a("B"), a("C")]),
        "`A`, `B` et `C`.",
        "`A`, `B` and `C`.",
    );
    says(or([a("A"), a("B")]), "`A` ou `B`.", "`A` or `B`.");
    // A comma would sound like "and".
    says(
        or([a("A"), a("B"), a("C")]),
        "`A` ou `B` ou `C`.",
        "`A` or `B` or `C`.",
    );
    says(
        not(a("A")),
        "Il n'est pas vrai que `A`.",
        "It is not true that `A`.",
    );
    says(
        iff(a("A"), a("B")),
        "`A` si et seulement si `B`.",
        "`A` if and only if `B`.",
    );
    says(
        imp(a("A"), a("B")),
        "Si `A`, alors `B`.",
        "If `A`, then `B`.",
    );
}

/// "A et B ou C" never appears: a mixed list is written as a list.
#[test]
fn and_or_mixed() {
    says(
        or([and([a("A"), a("B")]), a("C")]),
        "
        Au moins un des énoncés suivants est vrai :
        - `A` et `B`
        - `C`",
        "
        At least one of the following statements is true:
        - `A` and `B`
        - `C`",
    );
    says(
        and([a("A"), or([a("B"), a("C")])]),
        "
        Tous les énoncés suivants sont vrais :
        - `A`
        - `B` ou `C`",
        "
        All of the following statements are true:
        - `A`
        - `B` or `C`",
    );
    says(
        and([or([a("A"), and([a("B"), or([a("C"), a("D")])])]), a("E")]),
        "
        Tous les énoncés suivants sont vrais :
        - au moins un des énoncés suivants est vrai :
          - `A`
          - tous les énoncés suivants sont vrais :
            - `B`
            - `C` ou `D`
        - `E`",
        "
        All of the following statements are true:
        - at least one of the following statements is true:
          - `A`
          - all of the following statements are true:
            - `B`
            - `C` or `D`
        - `E`",
    );
}

/// "si A alors B et C" never appears.
#[test]
fn implication_scope() {
    says(
        imp(a("A"), and([a("B"), a("C")])),
        "
        Si `A`, alors tous les énoncés suivants sont vrais :
        - `B`
        - `C`",
        "
        If `A`, then all of the following statements are true:
        - `B`
        - `C`",
    );
    says(
        and([imp(a("A"), a("B")), a("C")]),
        "
        Tous les énoncés suivants sont vrais :
        - si `A`, alors `B`
        - `C`",
        "
        All of the following statements are true:
        - if `A`, then `B`
        - `C`",
    );
    says(
        imp(and([a("A"), a("B")]), a("C")),
        "Si `A` et `B`, alors `C`.",
        "If `A` and `B`, then `C`.",
    );
    says(
        imp(a("A"), imp(a("B"), a("C"))),
        "Si `A` et `B`, alors `C`.",
        "If `A` and `B`, then `C`.",
    );
    says(
        imp(or([a("A"), a("B")]), a("C")),
        "Si `A` ou `B`, alors `C`.",
        "If `A` or `B`, then `C`.",
    );
    says(
        imp(or([a("A"), a("B")]), imp(a("C"), a("D"))),
        "Si (`A` ou `B`) et `C`, alors `D`.",
        "If (`A` or `B`) and `C`, then `D`.",
    );
    says(
        imp(imp(a("A"), a("B")), a("C")),
        "Si (si `A`, alors `B`), alors `C`.",
        "If (if `A`, then `B`), then `C`.",
    );
    says(
        imp(iff(a("A"), a("B")), a("C")),
        "Si (`A` si et seulement si `B`), alors `C`.",
        "If (`A` if and only if `B`), then `C`.",
    );
    says(
        imp(a("A"), iff(a("B"), a("C"))),
        "
        Si `A`, alors les deux énoncés suivants sont équivalents :
        - `B`
        - `C`",
        "
        If `A`, then the following two statements are equivalent:
        - `B`
        - `C`",
    );
    says(
        imp(ex([obj("x", "X")], a("A")), a("B")),
        "S'il existe `x : X` tel que `A`, alors `B`.",
        "If there exists `x : X` such that `A`, then `B`.",
    );
    says(
        imp(all([obj("x", "X")], a("A")), a("B")),
        "Si (pour tout `x : X`, `A`), alors `B`.",
        "If (for every `x : X`, `A`), then `B`.",
    );
    says(
        imp(not(a("A")), a("B")),
        "S'il n'est pas vrai que `A`, alors `B`.",
        "If it is not true that `A`, then `B`.",
    );
}

/// "il n'est pas vrai que A et B" never appears.
#[test]
fn negation_scope() {
    says(
        not(and([a("A"), a("B")])),
        "
        L'énoncé suivant est faux :
        - `A` et `B`",
        "
        The following statement is false:
        - `A` and `B`",
    );
    says(
        not(or([a("A"), a("B")])),
        "
        L'énoncé suivant est faux :
        - `A` ou `B`",
        "
        The following statement is false:
        - `A` or `B`",
    );
    says(
        not(imp(a("A"), a("B"))),
        "
        L'énoncé suivant est faux :
        - si `A`, alors `B`",
        "
        The following statement is false:
        - if `A`, then `B`",
    );
    says(
        not(iff(a("A"), a("B"))),
        "
        L'énoncé suivant est faux :
        - `A` si et seulement si `B`",
        "
        The following statement is false:
        - `A` if and only if `B`",
    );
    says(
        not(not(a("A"))),
        "
        L'énoncé suivant est faux :
        - il n'est pas vrai que `A`",
        "
        The following statement is false:
        - it is not true that `A`",
    );
    says(
        not(ex([obj("x", "X")], a("A"))),
        "Il n'est pas vrai qu'il existe `x : X` tel que `A`.",
        "It is not true that there exists `x : X` such that `A`.",
    );
    says(
        and([not(a("A")), a("B")]),
        "
        Tous les énoncés suivants sont vrais :
        - il n'est pas vrai que `A`
        - `B`",
        "
        All of the following statements are true:
        - it is not true that `A`
        - `B`",
    );
}

/// "pour tout x, A et B" never appears.
#[test]
fn quantifier_scope() {
    says(
        all([obj("x", "X")], and([a("A"), a("B")])),
        "
        Pour tout `x : X`, tous les énoncés suivants sont vrais :
        - `A`
        - `B`",
        "
        For every `x : X`, all of the following statements are true:
        - `A`
        - `B`",
    );
    says(
        all([obj("x", "X")], or([a("A"), a("B")])),
        "
        Pour tout `x : X`, au moins un des énoncés suivants est vrai :
        - `A`
        - `B`",
        "
        For every `x : X`, at least one of the following statements is true:
        - `A`
        - `B`",
    );
    says(
        all([obj("x", "X")], iff(a("A"), a("B"))),
        "
        Pour tout `x : X`, les deux énoncés suivants sont équivalents :
        - `A`
        - `B`",
        "
        For every `x : X`, the following two statements are equivalent:
        - `A`
        - `B`",
    );
    says(
        ex([obj("x", "X")], and([a("A"), a("B")])),
        "
        Il existe `x : X` tel que :
        - `A`
        - `B`",
        "
        There exists `x : X` such that:
        - `A`
        - `B`",
    );
    says(
        ex([obj("x", "X")], not(a("A"))),
        "Il existe `x : X` tel qu'il ne soit pas vrai que `A`.",
        "There exists `x : X` such that it is not true that `A`.",
    );
    // "tel que" asks for the subjunctive, "alors" does not.
    says(
        ex([obj("x", "X")], imp(a("A"), not(a("B")))),
        "Il existe `x : X` tel que si `A`, alors il n'est pas vrai que `B`.",
        "There exists `x : X` such that if `A`, then it is not true that `B`.",
    );
    says(
        ex([obj("x", "X")], imp(a("A"), or([a("B"), a("C"), a("D"), a("E")]))),
        "
        Il existe `x : X` tel que si `A`, alors au moins un des énoncés suivants est vrai :
        - `B`
        - `C`
        - `D`
        - `E`",
        "
        There exists `x : X` such that if `A`, then at least one of the following statements is true:
        - `B`
        - `C`
        - `D`
        - `E`",
    );
    says(
        ex([obj("x", "X")], all([obj("y", "Y")], a("A"))),
        "Il existe `x : X` tel que pour tout `y : Y`, `A`.",
        "There exists `x : X` such that for every `y : Y`, `A`.",
    );
    says(
        iff(a("A"), ex([obj("x", "X")], a("B"))),
        "
        Les deux énoncés suivants sont équivalents :
        - `A`
        - il existe `x : X` tel que `B`",
        "
        The following two statements are equivalent:
        - `A`
        - there exists `x : X` such that `B`",
    );
    says(
        iff(all([obj("x", "X")], a("A")), a("B")),
        "(pour tout `x : X`, `A`) si et seulement si `B`.",
        "(for every `x : X`, `A`) if and only if `B`.",
    );
}

// ---------------------------------------------------------------- lists

#[test]
fn many_operands_become_a_list() {
    check(
        &theorem([obj("x", "ℝ")], and([a("A"), a("B"), a("C"), a("D")])),
        "
        Soit `x` un réel.
        Alors :
        - `A`
        - `B`
        - `C`
        - `D`",
        "
        Let `x` be a real number.
        Then:
        - `A`
        - `B`
        - `C`
        - `D`",
    );
    check(
        &theorem([obj("x", "ℝ")], or([a("A"), a("B"), a("C"), a("D")])),
        "
        Soit `x` un réel.
        Alors au moins un des énoncés suivants est vrai :
        - `A`
        - `B`
        - `C`
        - `D`",
        "
        Let `x` be a real number.
        Then at least one of the following statements is true:
        - `A`
        - `B`
        - `C`
        - `D`",
    );
}

#[test]
fn lists_after_a_quantifier() {
    let four = || and([a("A"), a("B"), a("C"), a("D")]);
    let any = || or([a("A"), a("B"), a("C"), a("D")]);
    says(
        ex([obj("x", "X")], four()),
        "
        Il existe `x : X` tel que :
        - `A`
        - `B`
        - `C`
        - `D`",
        "
        There exists `x : X` such that:
        - `A`
        - `B`
        - `C`
        - `D`",
    );
    says(
        ex([obj("x", "X")], any()),
        "
        Il existe `x : X` tel qu'au moins un des énoncés suivants soit vrai :
        - `A`
        - `B`
        - `C`
        - `D`",
        "
        There exists `x : X` such that at least one of the following statements is true:
        - `A`
        - `B`
        - `C`
        - `D`",
    );
    says(
        ex([obj("x", "X")], all([obj("y", "Y")], four())),
        "
        Il existe `x : X` tel que pour tout `y : Y`, tous les énoncés suivants soient vrais :
        - `A`
        - `B`
        - `C`
        - `D`",
        "
        There exists `x : X` such that for every `y : Y`, all of the following statements are true:
        - `A`
        - `B`
        - `C`
        - `D`",
    );
    says(
        imp(a("H"), any()),
        "
        Si `H`, alors au moins un des énoncés suivants est vrai :
        - `A`
        - `B`
        - `C`
        - `D`",
        "
        If `H`, then at least one of the following statements is true:
        - `A`
        - `B`
        - `C`
        - `D`",
    );
    says(
        not(four()),
        "
        L'énoncé suivant est faux :
        - tous les énoncés suivants sont vrais :
          - `A`
          - `B`
          - `C`
          - `D`",
        "
        The following statement is false:
        - all of the following statements are true:
          - `A`
          - `B`
          - `C`
          - `D`",
    );
}

#[test]
fn long_equivalence_and_implication() {
    let any = || or([a("A"), a("B"), a("C"), a("D")]);
    says(
        iff(any(), a("E")),
        "
        Les deux énoncés suivants sont équivalents :
        - au moins un des énoncés suivants est vrai :
          - `A`
          - `B`
          - `C`
          - `D`
        - `E`",
        "
        The following two statements are equivalent:
        - at least one of the following statements is true:
          - `A`
          - `B`
          - `C`
          - `D`
        - `E`",
    );
    says(
        all([obj("x", "X"), hyp("h", any())], a("E")),
        "
        Pour tout `x : X`, l'implication suivante est vraie :
        - hypothèse (`h`) : au moins un des énoncés suivants est vrai :
          - `A`
          - `B`
          - `C`
          - `D`
        - conclusion : `E`",
        "
        For every `x : X`, the following implication is true:
        - hypothesis (`h`): at least one of the following statements is true:
          - `A`
          - `B`
          - `C`
          - `D`
        - conclusion: `E`",
    );
}

#[test]
fn long_formula_stays_whole() {
    let long = "x + ".repeat(60) + "x = 0";
    says(a(&long), &format!("`{long}`."), &format!("`{long}`."));
    says(
        and([a(&long), a("B")]),
        &format!("Tous les énoncés suivants sont vrais :\n- `{long}`\n- `B`"),
        &format!("All of the following statements are true:\n- `{long}`\n- `B`"),
    );
}

// ---------------------------------------------------------------- finite and infinite sets

/// `{n | p}.Finite`, one variable of each kind.
#[test]
fn finitely_many() {
    let elements = [
        (
            obj("n", "ℕ"),
            "d'entiers naturels `n`",
            "natural numbers `n`",
        ),
        (obj("n", "ℤ"), "d'entiers relatifs `n`", "integers `n`"),
        (obj("q", "ℚ"), "de rationnels `q`", "rational numbers `q`"),
        (obj("x", "ℝ"), "de réels `x`", "real numbers `x`"),
        (obj("z", "ℂ"), "de complexes `z`", "complex numbers `z`"),
        (obj("s", "Set ℝ"), "de `s : Set ℝ`", "`s : Set ℝ`"),
        (obj("", "ℕ"), "d'entiers naturels", "natural numbers"),
        (obj("", "T"), "d'objets de type `T`", "objects of type `T`"),
        (sort("α"), "de types `α`", "types `α`"),
    ];
    for (binder, fr, en) in elements {
        says(
            fin([binder.clone()], a("P")),
            &format!("Il n'y a qu'un nombre fini {fr} tels que `P`."),
            &format!("There are only finitely many {en} such that `P`."),
        );
        says(
            inf([binder], a("P")),
            &format!("Il y a une infinité {fr} tels que `P`."),
            &format!("There are infinitely many {en} such that `P`."),
        );
    }
    // Feminine nouns.
    says(
        fin([fun("f", "ℕ → ℕ")], a("P f")),
        "Il n'y a qu'un nombre fini de fonctions `f : ℕ → ℕ` telles que `P f`.",
        "There are only finitely many functions `f : ℕ → ℕ` such that `P f`.",
    );
    says(
        inf([obj("p", "Prop")], not(a("p"))),
        "Il y a une infinité de propositions `p` telles qu'il ne soit pas vrai que `p`.",
        "There are infinitely many propositions `p` such that it is not true that `p`.",
    );
}

#[test]
fn finitely_many_tuples() {
    let abc = || ["a", "b", "c"].map(|n| obj(n, "ℕ"));
    says(
        fin(abc(), and([a("a + b = c"), a("C < c")])),
        "
        Il n'y a qu'un nombre fini de triplets d'entiers naturels `(a, b, c)` tels que :
        - `a + b = c`
        - `C < c`",
        "
        There are only finitely many triples of natural numbers `(a, b, c)` such that:
        - `a + b = c`
        - `C < c`",
    );
    says(
        inf([obj("x", "ℝ"), obj("y", "ℝ")], a("x < y")),
        "Il y a une infinité de couples de réels `(x, y)` tels que `x < y`.",
        "There are infinitely many pairs of real numbers `(x, y)` such that `x < y`.",
    );
    let [a_, b, c] = abc();
    says(
        fin([a_, b, c, obj("d", "ℕ")], a("P a b c d")),
        "Il n'y a qu'un nombre fini de valeurs de `(a, b, c, d)`, avec `a`, `b`, `c` et `d` quatre \
         entiers naturels, telles que `P a b c d`.",
        "There are only finitely many values of `(a, b, c, d)`, with `a`, `b`, `c` and `d` natural \
         numbers, such that `P a b c d`.",
    );
    // Each type is told when there are several, or when it has no noun.
    says(
        fin([obj("n", "ℕ"), obj("x", "ℝ")], a("n < x")),
        "Il n'y a qu'un nombre fini de valeurs de `(n, x)`, avec `n` un entier naturel et `x` un \
         réel, telles que `n < x`.",
        "There are only finitely many values of `(n, x)`, with `n` a natural number and `x` a real \
         number, such that `n < x`.",
    );
    says(
        inf([obj("s", "T"), obj("t", "T")], a("s ≤ t")),
        "Il y a une infinité de valeurs de `(s, t)`, avec `s` et `t` de type `T`, telles que \
         `s ≤ t`.",
        "There are infinitely many values of `(s, t)`, with `s` and `t` of type `T`, such that \
         `s ≤ t`.",
    );
    says(
        fin([fun("f", "ℕ → ℕ"), obj("", "ℤ")], a("P f")),
        "Il n'y a qu'un nombre fini de valeurs de `(f, _)`, avec `f` une fonction de type `ℕ → ℕ` \
         et `_` un entier relatif, telles que `P f`.",
        "There are only finitely many values of `(f, _)`, with `f` a function of type `ℕ → ℕ` and \
         `_` an integer, such that `P f`.",
    );
    says(
        fin([fun("f", "ℕ → ℕ"), fun("g", "ℕ → ℕ")], a("P f g")),
        "Il n'y a qu'un nombre fini de valeurs de `(f, g)`, avec `f` et `g` deux fonctions de type \
         `ℕ → ℕ`, telles que `P f g`.",
        "There are only finitely many values of `(f, g)`, with `f` and `g` functions of type `ℕ → ℕ`, \
         such that `P f g`.",
    );
    // A type of the proof that prints as `ℕ`.
    let [a_, b, c] = abc().map(not_a_number);
    says(
        fin([a_, b, c], a("P")),
        "Il n'y a qu'un nombre fini de valeurs de `(a, b, c)`, avec `a`, `b` et `c` de type `ℕ`, \
         telles que `P`.",
        "There are only finitely many values of `(a, b, c)`, with `a`, `b` and `c` of type `ℕ`, such \
         that `P`.",
    );
}

/// The first condition joins the variable, as after "there exists". A part of a tuple keeps it in
/// the list: `c > 0` alone would not say which element is counted.
#[test]
fn finitely_many_with_a_bound() {
    says(
        fin([obj("n", "ℕ")], and([a("n > 3"), a("P n")])),
        "Il n'y a qu'un nombre fini d'entiers naturels `n > 3` tels que `P n`.",
        "There are only finitely many natural numbers `n > 3` such that `P n`.",
    );
    says(
        inf([obj("x", "X")], and([a("x ∈ S"), a("P x"), a("Q x")])),
        "
        Il y a une infinité de `x ∈ S` tels que :
        - `P x`
        - `Q x`",
        "
        There are infinitely many `x ∈ S` such that:
        - `P x`
        - `Q x`",
    );
    says(
        fin(
            [obj("a", "ℕ"), obj("b", "ℕ")],
            and([a("b > 0"), a("P a b")]),
        ),
        "
        Il n'y a qu'un nombre fini de couples d'entiers naturels `(a, b)` tels que :
        - `b > 0`
        - `P a b`",
        "
        There are only finitely many pairs of natural numbers `(a, b)` such that:
        - `b > 0`
        - `P a b`",
    );
}

#[test]
fn finitely_many_inside_a_statement() {
    let few = || fin([obj("n", "ℕ")], a("P n"));
    let many = || inf([obj("n", "ℕ")], a("P n"));
    check(
        &theorem([obj("k", "ℕ")], few()),
        "Soit `k` un entier naturel.\n\
         Alors il n'y a qu'un nombre fini d'entiers naturels `n` tels que `P n`.",
        "Let `k` be a natural number.\n\
         Then there are only finitely many natural numbers `n` such that `P n`.",
    );
    check(
        &theorem([hyp("h", many()), hyp("", few())], a("Q")),
        "
        On suppose :
        - (`h`) il y a une infinité d'entiers naturels `n` tels que `P n`
        - il n'y a qu'un nombre fini d'entiers naturels `n` tels que `P n`
        Alors `Q`.",
        "
        Suppose:
        - (`h`) there are infinitely many natural numbers `n` such that `P n`
        - there are only finitely many natural numbers `n` such that `P n`
        Then `Q`.",
    );
    // In Mathlib, `s.Infinite` is `¬ s.Finite`.
    says(
        not(few()),
        "Il y a une infinité d'entiers naturels `n` tels que `P n`.",
        "There are infinitely many natural numbers `n` such that `P n`.",
    );
    says(
        not(many()),
        "Il n'y a qu'un nombre fini d'entiers naturels `n` tels que `P n`.",
        "There are only finitely many natural numbers `n` such that `P n`.",
    );
    // Elision of "si", then the mood after "tel que".
    says(
        imp(few(), many()),
        "S'il n'y a qu'un nombre fini d'entiers naturels `n` tels que `P n`, alors il y a une \
         infinité d'entiers naturels `n` tels que `P n`.",
        "If there are only finitely many natural numbers `n` such that `P n`, then there are \
         infinitely many natural numbers `n` such that `P n`.",
    );
    says(
        ex([obj("x", "ℝ")], few()),
        "Il existe un réel `x` tel qu'il n'y ait qu'un nombre fini d'entiers naturels `n` tels que \
         `P n`.",
        "There exists a real number `x` such that there are only finitely many natural numbers `n` \
         such that `P n`.",
    );
    says(
        ex([obj("x", "ℝ")], many()),
        "Il existe un réel `x` tel qu'il y ait une infinité d'entiers naturels `n` tels que `P n`.",
        "There exists a real number `x` such that there are infinitely many natural numbers `n` such \
         that `P n`.",
    );
    says(
        all([obj("x", "ℝ")], or([few(), a("Q")])),
        "
        Pour tout réel `x`, au moins un des énoncés suivants est vrai :
        - il n'y a qu'un nombre fini d'entiers naturels `n` tels que `P n`
        - `Q`",
        "
        For every real number `x`, at least one of the following statements is true:
        - there are only finitely many natural numbers `n` such that `P n`
        - `Q`",
    );
}

// ---------------------------------------------------------------- filters

/// Variables of every kind: "tout …" in French, "every …" in English.
const VARIABLES: [(&str, &str, &str, &str); 7] = [
    ("n", "ℕ", "tout entier naturel `n`", "natural number `n`"),
    ("n", "ℤ", "tout entier relatif `n`", "integer `n`"),
    ("q", "ℚ", "tout rationnel `q`", "rational number `q`"),
    ("x", "ℝ", "tout réel `x`", "real number `x`"),
    ("", "ℕ", "tout entier naturel", "natural number"),
    // An abbreviation of a number type has no noun.
    ("n", "Count", "tout `n : Count`", "`n : Count`"),
    (
        "",
        "Count",
        "tout objet de type `Count`",
        "object of type `Count`",
    ),
];

/// `∀ᶠ n in atTop, p`.
#[test]
fn large_enough() {
    for (name, ty, fr, en) in VARIABLES {
        says_with(
            &[LARGE],
            evt(Filter::Top, obj(name, ty), a("P")),
            &format!("Pour {fr} assez grand, `P`."),
            &format!("For every large enough {en}, `P`."),
        );
    }
}

/// `∃ᶠ n in atTop, p`: for each bound, there is one. Nothing says that what follows is the same for
/// all of them.
#[test]
fn beyond_any_bound() {
    for (binder, fr, en) in [
        (
            obj("T", "ℕ"),
            "un entier naturel `T`",
            "a natural number `T`",
        ),
        (obj("n", "ℤ"), "un entier relatif `n`", "an integer `n`"),
        (obj("q", "ℚ"), "un rationnel `q`", "a rational number `q`"),
        (obj("x", "ℝ"), "un réel `x`", "a real number `x`"),
        (obj("", "ℕ"), "un entier naturel", "a natural number"),
        (obj("n", "Count"), "`n : Count`", "`n : Count`"),
        (
            obj("", "Count"),
            "un objet de type `Count`",
            "an object of type `Count`",
        ),
    ] {
        says(
            frq(Filter::Top, binder, a("P")),
            &format!("Au-delà de n'importe quel seuil, il existe {fr} tel que `P`."),
            &format!("Beyond any given bound, there exists {en} such that `P`."),
        );
    }
}

/// `∀ᶠ x in cofinite, p`.
#[test]
fn all_but_finitely_many() {
    for (binder, fr, en) in [
        (obj("w", "Place K"), "tout `w : Place K`", "`w : Place K`"),
        (
            obj("n", "ℕ"),
            "tout entier naturel `n`",
            "natural number `n`",
        ),
        (obj("", "T"), "tout objet de type `T`", "object of type `T`"),
        (obj("", "ℕ"), "tout entier naturel", "natural number"),
        (
            fun("f", "ℕ → ℕ"),
            "toute fonction `f : ℕ → ℕ`",
            "function `f : ℕ → ℕ`",
        ),
    ] {
        says(
            evt(Filter::Cofinite, binder, a("P")),
            &format!("Pour {fr} sauf peut-être un nombre fini, `P`."),
            &format!("For every {en} except possibly finitely many, `P`."),
        );
    }
}

/// `∃ᶠ x in cofinite, p` is `{x | p}.Infinite`.
#[test]
fn frequently_along_cofinite() {
    for (binder, body) in [
        (obj("n", "ℕ"), a("P n")),
        (obj("", "T"), a("P")),
        (obj("x", "X"), and([a("x ∈ S"), a("P x"), a("Q x")])),
    ] {
        let frequent = theorem([], frq(Filter::Cofinite, binder.clone(), body.clone()));
        let infinite = theorem([], inf([binder], body));
        for lang in [Lang::Fr, Lang::En] {
            let read = |tree| read(named("t", Kind::Theorem), tree, lang);
            assert_eq!(read(&frequent), read(&infinite));
        }
    }
    says(
        not(frq(Filter::Cofinite, obj("n", "ℕ"), a("P n"))),
        "Il n'y a qu'un nombre fini d'entiers naturels `n` tels que `P n`.",
        "There are only finitely many natural numbers `n` such that `P n`.",
    );
}

/// `∀ᶠ y in 𝓝 a, p` and `∀ᶠ y in 𝓝[s] a, p`.
#[test]
fn close_enough() {
    let sides = [
        (Side::Around, "", ""),
        (within("s"), "appartenant à `s` et ", "that is in `s` and "),
        (
            Side::Above,
            "strictement supérieur à `a` et ",
            "strictly greater than `a` and ",
        ),
        (
            Side::Below,
            "strictement inférieur à `a` et ",
            "strictly less than `a` and ",
        ),
        (
            Side::Except,
            "différent de `a` et ",
            "different from `a` and ",
        ),
    ];
    for (side, which_fr, which_en) in &sides {
        for (name, ty, fr, en) in VARIABLES {
            says_with(
                &[CLOSE],
                evt(near("a", side.clone()), obj(name, ty), a("P")),
                &format!("Pour {fr} {which_fr}assez proche de `a`, `P`."),
                &format!("For every {en} {which_en}close enough to `a`, `P`."),
            );
        }
    }
    // Agreement of the adjectives.
    for (side, which) in [
        (Side::Around, ""),
        (within("s"), "appartenant à `s` et "),
        (Side::Above, "strictement supérieure à `g` et "),
        (Side::Below, "strictement inférieure à `g` et "),
        (Side::Except, "différente de `g` et "),
    ] {
        let tree = theorem([], evt(near("g", side), fun("f", "F"), a("P")));
        let text = read(named("t", Kind::Theorem), &tree, Lang::Fr);
        let start = format!("Pour toute fonction `f : F` {which}assez proche de `g`, `P`.\n");
        assert!(text.starts_with(&start), "{text}");
    }
}

/// `∀ᵐ x ∂μ, p`.
#[test]
fn almost_every_for_a_measure() {
    for (binder, fr, en) in [
        (obj("g", "Plane"), "tout `g : Plane`", "`g : Plane`"),
        (obj("x", "ℝ"), "tout réel `x`", "real number `x`"),
        (obj("", "T"), "tout objet de type `T`", "object of type `T`"),
        (fun("f", "T"), "toute fonction `f : T`", "function `f : T`"),
    ] {
        says_with(
            &[MEASURE],
            evt(measure("μ"), binder, a("P")),
            &format!("Pour presque {fr}, au sens de la mesure `μ`, `P`."),
            &format!("For almost every {en}, in the sense of the measure `μ`, `P`."),
        );
    }
}

/// `∀ᶠ x in l, p`.
#[test]
fn almost_every() {
    for (binder, fr, en) in [
        (obj("x", "I"), "tout `x : I`", "`x : I`"),
        (obj("ε", "ℝ"), "tout réel `ε`", "real number `ε`"),
        (obj("", "ℕ"), "tout entier naturel", "natural number"),
        (obj("", "T"), "tout objet de type `T`", "object of type `T`"),
        (fun("f", "T"), "toute fonction `f : T`", "function `f : T`"),
    ] {
        says_with(
            &[FILTER],
            evt(along("comap f l"), binder, a("P")),
            &format!("Pour presque {fr}, au sens du filtre `comap f l`, `P`."),
            &format!("For almost every {en}, in the sense of the filter `comap f l`, `P`."),
        );
    }
    // The extractor writes no such node. The words are those of the definition.
    says_with(
        &[FILTER],
        frq(along("l"), obj("x", "I"), a("P")),
        "Il n'est pas vrai que pour presque tout `x : I`, au sens du filtre `l`, il n'est pas vrai \
         que `P`.",
        "It is not true that for almost every `x : I`, in the sense of the filter `l`, it is not \
         true that `P`.",
    );
    says_with(
        &[CLOSE],
        frq(near("a", Side::Around), obj("x", "I"), a("P")),
        "Il n'est pas vrai que pour tout `x : I` assez proche de `a`, il n'est pas vrai que `P`.",
        "It is not true that for every `x : I` close enough to `a`, it is not true that `P`.",
    );
}

/// "Assez grand" is about the variable alone: a condition next to it would be read as part of it.
#[test]
fn no_bound_next_to_a_filter() {
    let n = || obj("n", "ℕ");
    says_with(
        &[LARGE],
        evt(Filter::Top, n(), imp(a("n ∈ S"), a("P n"))),
        "Pour tout entier naturel `n` assez grand, si `n ∈ S`, alors `P n`.",
        "For every large enough natural number `n`, if `n ∈ S`, then `P n`.",
    );
    says(
        evt(Filter::Cofinite, n(), imp(a("n > 3"), a("P n"))),
        "Pour tout entier naturel `n` sauf peut-être un nombre fini, si `n > 3`, alors `P n`.",
        "For every natural number `n` except possibly finitely many, if `n > 3`, then `P n`.",
    );
    says_with(
        &[FILTER],
        evt(along("l"), n(), imp(a("n > 3"), a("P n"))),
        "Pour presque tout entier naturel `n`, au sens du filtre `l`, si `n > 3`, alors `P n`.",
        "For almost every natural number `n`, in the sense of the filter `l`, if `n > 3`, then \
         `P n`.",
    );
    says(
        frq(Filter::Top, n(), and([a("n ∈ S"), a("P n")])),
        "
        Au-delà de n'importe quel seuil, il existe un entier naturel `n` tel que :
        - `n ∈ S`
        - `P n`",
        "
        Beyond any given bound, there exists a natural number `n` such that:
        - `n ∈ S`
        - `P n`",
    );
}

#[test]
fn filters_inside_a_statement() {
    let large = || evt(Filter::Top, obj("n", "ℕ"), a("P n"));
    let often = || frq(Filter::Top, obj("n", "ℕ"), a("P n"));
    // Not the same as "beyond any given bound, there exists `n` such that not `P n`" for the reader.
    says_with(
        &[LARGE],
        not(large()),
        "Il n'est pas vrai que pour tout entier naturel `n` assez grand, `P n`.",
        "It is not true that for every large enough natural number `n`, `P n`.",
    );
    says(
        not(often()),
        "Il n'est pas vrai qu'au-delà de n'importe quel seuil, il existe un entier naturel `n` tel \
         que `P n`.",
        "It is not true that beyond any given bound, there exists a natural number `n` such that `P n`.",
    );
    says(
        not(evt(Filter::Cofinite, obj("n", "ℕ"), a("P n"))),
        "Il n'est pas vrai que pour tout entier naturel `n` sauf peut-être un nombre fini, `P n`.",
        "It is not true that for every natural number `n` except possibly finitely many, `P n`.",
    );
    // The comma after "seuil" is not the one before "alors".
    says_with(
        &[LARGE],
        imp(often(), large()),
        "Si (au-delà de n'importe quel seuil, il existe un entier naturel `n` tel que `P n`), alors \
         pour tout entier naturel `n` assez grand, `P n`.",
        "If (beyond any given bound, there exists a natural number `n` such that `P n`), then for every \
         large enough natural number `n`, `P n`.",
    );
    says_with(
        &[LARGE],
        imp(large(), a("Q")),
        "Si (pour tout entier naturel `n` assez grand, `P n`), alors `Q`.",
        "If (for every large enough natural number `n`, `P n`), then `Q`.",
    );
    says_with(
        &[LARGE],
        ex([obj("x", "ℝ")], large()),
        "Il existe un réel `x` tel que pour tout entier naturel `n` assez grand, `P n`.",
        "There exists a real number `x` such that for every large enough natural number `n`, `P n`.",
    );
    says(
        ex([obj("x", "ℝ")], often()),
        "Il existe un réel `x` tel qu'au-delà de n'importe quel seuil, il existe un entier naturel \
         `n` tel que `P n`.",
        "There exists a real number `x` such that beyond any given bound, there exists a natural number \
         `n` such that `P n`.",
    );
    says_with(
        &[LARGE],
        evt(
            Filter::Top,
            obj("n", "ℕ"),
            or([a("A"), a("B"), a("C"), a("D")]),
        ),
        "
        Pour tout entier naturel `n` assez grand, au moins un des énoncés suivants est vrai :
        - `A`
        - `B`
        - `C`
        - `D`",
        "
        For every large enough natural number `n`, at least one of the following statements is true:
        - `A`
        - `B`
        - `C`
        - `D`",
    );
    // Two variables, one after the other: they are not declared together. One note.
    says_with(
        &[LARGE],
        evt(Filter::Top, obj("m", "ℕ"), large()),
        "Pour tout entier naturel `m` assez grand, pour tout entier naturel `n` assez grand, `P n`.",
        "For every large enough natural number `m`, for every large enough natural number `n`, `P n`.",
    );
    // One note for the two words.
    says_with(
        &[LARGE_AND_CLOSE],
        evt(
            Filter::Top,
            obj("R", "ℝ"),
            evt(near("0", Side::Above), obj("ε", "ℝ"), a("P R ε")),
        ),
        "Pour tout réel `R` assez grand, pour tout réel `ε` strictement supérieur à `0` et assez \
         proche de `0`, `P R ε`.",
        "For every large enough real number `R`, for every real number `ε` strictly greater than \
         `0` and close enough to `0`, `P R ε`.",
    );
}

/// Shape of `Seed.GivesProbes`, in the abc proof. `d` depends on `T`.
#[test]
fn beyond_any_bound_inside_one_another() {
    let inner = frq(Filter::Top, obj("p", "ℕ"), and([a("Prime p"), a("Q d p")]));
    says(
        frq(
            Filter::Top,
            obj("T", "ℕ"),
            ex([obj("d", "Data")], and([a("P d T"), inner])),
        ),
        "
        Au-delà de n'importe quel seuil, il existe un entier naturel `T` tel qu'il existe `d : Data` tel que :
        - `P d T`
        - au-delà de n'importe quel seuil, il existe un entier naturel `p` tel que :
          - `Prime p`
          - `Q d p`",
        "
        Beyond any given bound, there exists a natural number `T` such that there exists `d : Data` such that:
        - `P d T`
        - beyond any given bound, there exists a natural number `p` such that:
          - `Prime p`
          - `Q d p`",
    );
}

// ---------------------------------------------------------------- definitions

fn definition<'a>(name: &'a str, stmt: &'a str) -> Subject<'a> {
    Subject {
        stmt: Some(stmt),
        ..named(name, Kind::Def)
    }
}

#[test]
fn propositional_definition() {
    let tree = Tree {
        binders: vec![obj("k", "ℕ"), implicit("x", "ℝ"), obj("", "ℕ")],
        body: Some(ex(
            [fun("c", "Plane → Fin k")],
            all(
                [obj("p", "Plane"), obj("q", "Plane")],
                imp(a("dist p q = 1"), a("c p ≠ c q")),
            ),
        )),
        ..Tree::default()
    };
    check_as(
        named("ProperColoring", Kind::Def),
        &tree,
        "
        Soit `k` un entier naturel.
        Soit `x` un réel.
        On se donne un entier naturel.
        `ProperColoring k (x := x) _` signifie : il existe une fonction `c : Plane → Fin k` telle que pour tous `p` et `q` de type `Plane`, si `dist p q = 1`, alors `c p ≠ c q`.",
        "
        Let `k` be a natural number.
        Let `x` be a real number.
        Let a natural number be given.
        `ProperColoring k (x := x) _` means: there exists a function `c : Plane → Fin k` such that for all `p` and `q` of type `Plane`, if `dist p q = 1`, then `c p ≠ c q`.",
    );
    let tree = Tree {
        body: Some(and([a("A"), a("B"), a("C"), a("D")])),
        ..Tree::default()
    };
    check_as(
        named("Good", Kind::Def),
        &tree,
        "
        `Good` signifie :
        - `A`
        - `B`
        - `C`
        - `D`",
        "
        `Good` means:
        - `A`
        - `B`
        - `C`
        - `D`",
    );
}

#[test]
fn other_definitions() {
    let tree = Tree {
        binders: vec![obj("x", "ℝ"), implicit("n", "ℕ")],
        num: number("ℝ"),
        ..Tree::default()
    };
    check_as(
        definition("A.f", "A.f (x : ℝ) {n : ℕ} : ℝ"),
        &tree,
        "
        Soit `x` un réel.
        Soit `n` un entier naturel.
        `A.f x` est un réel.",
        "
        Let `x` be a real number.
        Let `n` be a natural number.
        `A.f x` is a real number.",
    );
    // The argument after the colon belongs to the type of the result. `num` is the type of `g n`.
    let tree = Tree {
        num: number("ℕ"),
        binders: vec![obj("n", "ℕ")],
        ..Tree::default()
    };
    check_as(
        definition("g", "g : ℕ → ℕ"),
        &tree,
        "`g` est de type `ℕ → ℕ`.",
        "`g` is of type `ℕ → ℕ`.",
    );
    // Signature absent: no claim about the result.
    let tree = Tree { num: None, ..tree };
    check_as(
        named("g", Kind::Def),
        &tree,
        "
        Soit `n` un entier naturel.
        `g n` est défini par son code Lean.",
        "
        Let `n` be a natural number.
        `g n` is defined by its Lean code.",
    );
    check_as(
        definition("Plane", "Plane : Type"),
        &Tree::default(),
        "`Plane` est un type.",
        "`Plane` is a type.",
    );
    check_as(
        Subject {
            tag: Some("instance"),
            ..definition("i", "i : Fintype X")
        },
        &Tree::default(),
        "`i` fournit la structure `Fintype X`.",
        "`i` provides the structure `Fintype X`.",
    );
}

#[test]
fn inductive_types() {
    let tree = Tree {
        binders: vec![obj("n", "ℕ")],
        ..Tree::default()
    };
    for (tag, stmt, fr, en) in [
        (
            None,
            "T (n : ℕ) : Type",
            "un type défini par ses constructeurs",
            "a type defined by its constructors",
        ),
        (
            Some("structure"),
            "T (n : ℕ) : Type 1",
            "un type défini par ses champs",
            "a type defined by its fields",
        ),
        (
            Some("class"),
            "T (n : ℕ) : Prop",
            "une proposition définie par ses champs",
            "a proposition defined by its fields",
        ),
    ] {
        check_as(
            Subject {
                tag,
                stmt: Some(stmt),
                ..named("T", Kind::Inductive)
            },
            &tree,
            &format!("Soit `n` un entier naturel.\n`T n` est {fr}."),
            &format!("Let `n` be a natural number.\n`T n` is {en}."),
        );
    }
    check_as(
        named("T", Kind::Inductive),
        &tree,
        "Soit `n` un entier naturel.\n`T n` est défini par ses constructeurs.",
        "Let `n` be a natural number.\n`T n` is defined by its constructors.",
    );
}

#[test]
fn axioms() {
    check_as(
        named("propext", Kind::Axiom),
        &theorem(
            [
                obj("a", "Prop"),
                obj("b", "Prop"),
                hyp("", iff(a("a"), a("b"))),
            ],
            a("a = b"),
        ),
        "
        Axiome : admis sans démonstration.
        Soient `a` et `b` deux propositions.
        On suppose :
        - `a` si et seulement si `b`
        Alors `a = b`.",
        "
        Axiom: accepted without proof.
        Let `a` and `b` be propositions.
        Suppose:
        - `a` if and only if `b`
        Then `a = b`.",
    );
}

#[test]
fn markup_is_safe() {
    let tree = theorem(
        [binder("x", "A\n  → B", Info::Explicit, Class::Fn, None)],
        a("f `x`\n  = 0"),
    );
    check(
        &tree,
        "Soit `x` une fonction de type `A → B`.\nAlors `f ‘x‘ = 0`.",
        "Let `x` be a function of type `A → B`.\nThen `f ‘x‘ = 0`.",
    );
}

/// Both are proved in Lean. With one space, they would be false.
#[test]
fn spaces_of_a_string_are_kept() {
    for lean in [r#""a  b".length = 4"#, r#""a  b" ≠ "a b""#] {
        says(a(lean), &format!("`{lean}`."), &format!("`{lean}`."));
    }
    check_as(
        definition("g", r#"g : Fin "a  b".length"#),
        &Tree::default(),
        r#"`g` est de type `Fin "a  b".length`."#,
        r#"`g` is of type `Fin "a  b".length`."#,
    );
}

/// `Real` or `ℝ` can be a type of the proof: only the mark of the extractor gives the noun.
#[test]
fn numbers_of_the_proof_are_not_the_usual_ones() {
    check(
        &theorem(
            [
                not_a_number(obj("x", "Real")),
                not_a_number(obj("y", "ℝ")),
                obj("z", "ℝ"),
            ],
            all([not_a_number(obj("n", "Nat"))], a("P")),
        ),
        "
        Soit `x` de type `Real`.
        Soit `y` de type `ℝ`.
        Soit `z` un réel.
        Alors pour tout `n : Nat`, `P`.",
        "
        Let `x` be of type `Real`.
        Let `y` be of type `ℝ`.
        Let `z` be a real number.
        Then for every `n : Nat`, `P`.",
    );
    // The mark is enough, whatever the text.
    let marked = |name, ty| Binder {
        num: number("ℂ"),
        ..obj(name, ty)
    };
    check(
        &theorem(
            [marked("z", "Complex"), marked("w", "_root_.Complex")],
            a("P"),
        ),
        "Soit `z` un complexe.\nSoit `w` un complexe.\nAlors `P`.",
        "Let `z` be a complex number.\nLet `w` be a complex number.\nThen `P`.",
    );
}

/// `Complex` of the proof, a simplicial complex, and `ℂ` do not make "two complex numbers".
#[test]
fn neighbours_of_different_types_are_not_grouped() {
    check(
        &theorem(
            [
                not_a_number(obj("X", "Complex")),
                obj("z", "ℂ"),
                obj("w", "ℂ"),
            ],
            a("P"),
        ),
        "
        Soit `X` de type `Complex`.
        Soient `z` et `w` deux complexes.
        Alors `P`.",
        "
        Let `X` be of type `Complex`.
        Let `z` and `w` be complex numbers.
        Then `P`.",
    );
    // The universe of a type is not shown.
    let of = |name, ty| binder(name, ty, Info::Implicit, Class::Sort, None);
    check(
        &theorem([of("α", "Type u_1"), of("β", "Type u_2")], a("P")),
        "Soient `α` et `β` deux types.\nAlors `P`.",
        "Let `α` and `β` be types.\nThen `P`.",
    );
}
