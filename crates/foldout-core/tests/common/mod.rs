//! Short constructors for statement trees.
#![allow(dead_code)]

use foldout_core::jsonl::Kind;
use foldout_core::translate::{Lang, Subject, translate};
use foldout_core::tree::{Binder, Class, Filter, Info, Node, Num, Side, Tree};

pub fn a(s: &str) -> Node {
    Node::Atom(s.to_owned())
}
pub fn and<const N: usize>(nodes: [Node; N]) -> Node {
    Node::And(nodes.into())
}
pub fn or<const N: usize>(nodes: [Node; N]) -> Node {
    Node::Or(nodes.into())
}
pub fn not(node: Node) -> Node {
    Node::Not(Box::new(node))
}
pub fn iff(left: Node, right: Node) -> Node {
    Node::Iff(Box::new([left, right]))
}
pub fn imp(left: Node, right: Node) -> Node {
    Node::Imp(Box::new([left, right]))
}
pub fn all<const N: usize>(binders: [Binder; N], body: Node) -> Node {
    Node::All(binders.into(), Box::new(body))
}
pub fn ex<const N: usize>(binders: [Binder; N], body: Node) -> Node {
    Node::Ex(binders.into(), Box::new(body))
}
pub fn exu<const N: usize>(binders: [Binder; N], body: Node) -> Node {
    Node::ExUnique(binders.into(), Box::new(body))
}
pub fn fin<const N: usize>(binders: [Binder; N], body: Node) -> Node {
    Node::Finite(binders.into(), Box::new(body))
}
pub fn inf<const N: usize>(binders: [Binder; N], body: Node) -> Node {
    Node::Infinite(binders.into(), Box::new(body))
}
pub fn evt(filter: Filter, binder: Binder, body: Node) -> Node {
    Node::Eventually(filter, Box::new(binder), Box::new(body))
}
pub fn frq(filter: Filter, binder: Binder, body: Node) -> Node {
    Node::Frequently(filter, Box::new(binder), Box::new(body))
}
/// A filter known by its text.
pub fn along(filter: &str) -> Filter {
    Filter::Other(filter.to_owned())
}
pub fn near(point: &str, side: Side) -> Filter {
    Filter::Near(point.to_owned(), side)
}
pub fn within(set: &str) -> Side {
    Side::Within(set.to_owned())
}
pub fn measure(measure: &str) -> Filter {
    Filter::Measure(measure.to_owned())
}
/// The formulas depend on the variable and do not show it.
pub fn unshown(binder: Binder) -> Binder {
    Binder {
        unshown: true,
        ..binder
    }
}

/// Number type behind the symbols of Mathlib, as the extractor writes it.
pub fn number(ty: &str) -> Option<Num> {
    Some(match ty {
        "ℕ" => Num::Nat,
        "ℤ" => Num::Int,
        "ℚ" => Num::Rat,
        "ℝ" => Num::Real,
        "ℂ" => Num::Complex,
        _ => return None,
    })
}
/// A type of the proof that prints as a standard number type.
pub fn not_a_number(binder: Binder) -> Binder {
    Binder {
        num: None,
        ..binder
    }
}

/// The empty name is an anonymous binder.
pub fn binder(name: &str, ty: &str, info: Info, class: Class, p: Option<Node>) -> Binder {
    let name = (!name.is_empty()).then(|| name.to_owned());
    Binder {
        name,
        ty: ty.to_owned(),
        info,
        class,
        num: number(ty),
        p,
        unshown: false,
    }
}
pub fn obj(name: &str, ty: &str) -> Binder {
    binder(name, ty, Info::Explicit, Class::Obj, None)
}
pub fn implicit(name: &str, ty: &str) -> Binder {
    binder(name, ty, Info::Implicit, Class::Obj, None)
}
pub fn sort(name: &str) -> Binder {
    binder(name, "Type u_1", Info::Implicit, Class::Sort, None)
}
pub fn fun(name: &str, ty: &str) -> Binder {
    binder(name, ty, Info::Explicit, Class::Fn, None)
}
pub fn inst(name: &str, ty: &str) -> Binder {
    binder(name, ty, Info::Inst, Class::Inst, None)
}
/// Instance argument that is a proposition, as `[Fact p.Prime]`.
pub fn fact(name: &str, ty: &str) -> Binder {
    binder(name, ty, Info::Inst, Class::Prop, Some(a(ty)))
}
pub fn hyp(name: &str, p: Node) -> Binder {
    binder(name, "(type)", Info::Explicit, Class::Prop, Some(p))
}

pub fn theorem<const N: usize>(binders: [Binder; N], concl: Node) -> Tree {
    Tree {
        binders: binders.into(),
        concl: Some(concl),
        ..Tree::default()
    }
}

/// The result of the definition, all the arguments given, is of type `ty`.
pub fn result(ty: &str, tree: Tree) -> Tree {
    Tree {
        num: number(ty),
        ..tree
    }
}

pub fn read(subject: Subject, tree: &Tree, lang: Lang) -> String {
    translate(&subject, tree, lang)
}

pub fn named<'a>(name: &'a str, kind: Kind) -> Subject<'a> {
    Subject {
        name,
        kind,
        tag: None,
        stmt: None,
        constructor: None,
        proves: None,
        condition_of: None,
        cases: &[],
    }
}

/// Sentences that explain a word, in French and in English.
pub type Note = [&'static str; 2];
pub const LARGE: Note = [
    "Assez grand : à partir d'un certain seuil. Ce seuil peut dépendre de ce qui est introduit \
     avant la variable, jamais de la variable ni de ce qui est introduit après elle.",
    "Large enough: from some bound on. This bound may depend on what is introduced before the \
     variable, never on the variable or on what is introduced after it.",
];
pub const CLOSE: Note = [
    "Assez proche : dans une certaine zone autour du point. Cette zone peut dépendre du point et \
     de ce qui est introduit avant la variable, jamais de la variable ni de ce qui est introduit \
     après elle.",
    "Close enough: in some zone around the point. This zone may depend on the point and on what \
     is introduced before the variable, never on the variable or on what is introduced after it.",
];
pub const LARGE_AND_CLOSE: Note = [
    "Assez grand : à partir d'un certain seuil. Assez proche : dans une certaine zone autour du \
     point. Le seuil peut dépendre de ce qui est introduit avant la variable. La zone aussi, \
     ainsi que du point. Aucun des deux ne dépend de la variable, ni de ce qui est introduit \
     après elle.",
    "Large enough: from some bound on. Close enough: in some zone around the point. The bound \
     may depend on what is introduced before the variable. So may the zone, and on the point \
     too. Neither depends on the variable, nor on what is introduced after it.",
];
pub const MEASURE: Note = [
    "Au sens d'une mesure : les exceptions forment un ensemble de mesure nulle, qui peut être \
     infini.",
    "In the sense of a measure: the exceptions form a set of measure zero, which can be infinite.",
];
pub const FILTER: Note = [
    "Filtre : en Lean, ce qui fixe le sens de « presque tout ». Ce sens peut être loin du sens \
     courant.",
    "Filter: in Lean, what sets the meaning of \"almost every\". This meaning can be far from the \
     usual one.",
];

/// `notes`: the last lines of the reading.
#[track_caller]
pub fn check_notes(subject: Subject, tree: &Tree, fr: &str, en: &str, notes: &[Note]) {
    let trim = |s: &str| {
        let lines: Vec<&str> = s.trim_matches('\n').lines().collect();
        let margin = lines[0].len() - lines[0].trim_start().len();
        lines
            .iter()
            .map(|l| l.get(margin..).unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n")
            .trim_end()
            .to_owned()
    };
    for (i, (lang, want)) in [(Lang::Fr, fr), (Lang::En, en)].into_iter().enumerate() {
        let got = read(subject, tree, lang);
        let notes = notes.iter().map(|note| format!("\n{}", note[i]));
        let want = trim(want) + &notes.collect::<String>();
        assert!(got == want, "{lang:?}\n--- got\n{got}\n--- want\n{want}\n");
    }
}

#[track_caller]
pub fn check_as(subject: Subject, tree: &Tree, fr: &str, en: &str) {
    check_notes(subject, tree, fr, en, &[]);
}

#[track_caller]
pub fn check(tree: &Tree, fr: &str, en: &str) {
    check_as(named("t", Kind::Theorem), tree, fr, en);
}

/// A statement without arguments.
#[track_caller]
pub fn says(node: Node, fr: &str, en: &str) {
    check(&theorem([], node), fr, en);
}

/// Same, with the notes that follow.
#[track_caller]
pub fn says_with(notes: &[Note], node: Node, fr: &str, en: &str) {
    check_notes(named("t", Kind::Theorem), &theorem([], node), fr, en, notes);
}
