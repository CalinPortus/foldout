//! Names found in a printed statement.
//!
//! A name is not unique in a tree: two hypotheses can both bind `x`. A name found in a text is
//! therefore a possible mention, never a proof of one. The callers keep the order of the source,
//! or a longer text, when a name is found.

use crate::tree::{Binder, Node, Tree};
use std::collections::HashSet;

/// Identifiers of a printed term. `h.le` gives `h` and `le`: a false mention only costs a longer
/// text.
pub fn identifiers(lean: &str) -> impl Iterator<Item = &str> {
    words(lean).map(|w| w.text)
}

/// One name, dotted or not: `S`, `c.base`, `«my set»`.
pub fn is_name(lean: &str) -> bool {
    let whole = |part: &&str| words(part).next().is_some_and(|w| w.text == *part);
    crate::names::components(lean).iter().all(whole)
}

/// Number of times that `text` can hold the constant `name`: whole, or as in `h.toFinset` for
/// `Set.Finite.toFinset`. Never too low: `A.Near` counts for `Near`, nothing tells whether `A` is a
/// namespace.
pub fn occurrences(text: &str, name: &str) -> usize {
    let last = crate::names::last_component(name);
    let alone = last == name;
    let found = text.match_indices(last).filter(|(at, _)| {
        let before = text[..*at].chars().next_back();
        let after = text[at + last.len()..].chars().next();
        let starts = before == Some('.') || alone && !before.is_some_and(is_identifier_char);
        starts && !after.is_some_and(is_identifier_char)
    });
    found.count()
}

/// Texts between the backticks of a reading.
pub fn fragments(reading: &str) -> impl Iterator<Item = &str> {
    reading.split('`').skip(1).step_by(2)
}

/// Words of a reading, without its fragments.
pub fn prose(reading: &str) -> impl Iterator<Item = &str> {
    reading.split('`').step_by(2)
}

/// Every printed text of a tree: formulas, types of the variables, value.
pub fn for_each_text<'a>(tree: &'a Tree, see: &mut impl FnMut(&'a str)) {
    tree.binders.iter().for_each(|b| text_of_binder(b, see));
    let nodes = tree.concl.iter().chain(&tree.body);
    nodes.for_each(|n| text_of_node(n, see));
    if let Some(set) = &tree.set {
        text_of_binder(&set.binder, see);
        text_of_node(&set.condition, see);
    }
    tree.value.iter().for_each(|v| see(v));
}

/// Every variable and hypothesis that a tree declares.
pub fn for_each_binder<'a>(tree: &'a Tree, see: &mut impl FnMut(&'a Binder)) {
    let binders = tree
        .binders
        .iter()
        .chain(tree.set.iter().map(|set| &set.binder));
    binders.for_each(|b| binders_of_binder(b, see));
    let nodes = tree.concl.iter().chain(&tree.body);
    let nodes = nodes.chain(tree.set.iter().map(|set| &set.condition));
    nodes.for_each(|n| binders_of_node(n, see));
}

fn binders_of_binder<'a>(binder: &'a Binder, see: &mut impl FnMut(&'a Binder)) {
    see(binder);
    binder.p.iter().for_each(|p| binders_of_node(p, see));
}

fn binders_of_node<'a>(node: &'a Node, see: &mut impl FnMut(&'a Binder)) {
    match node {
        Node::Atom(_) => {}
        Node::Not(a) => binders_of_node(a, see),
        Node::And(a) | Node::Or(a) => a.iter().for_each(|n| binders_of_node(n, see)),
        Node::Iff(a) | Node::Imp(a) => a.iter().for_each(|n| binders_of_node(n, see)),
        Node::All(b, a)
        | Node::Ex(b, a)
        | Node::ExUnique(b, a)
        | Node::Finite(b, a)
        | Node::Infinite(b, a) => {
            b.iter().for_each(|b| binders_of_binder(b, see));
            binders_of_node(a, see);
        }
        Node::Eventually(_, b, a) | Node::Frequently(_, b, a) => {
            binders_of_binder(b, see);
            binders_of_node(a, see);
        }
    }
}

fn text_of_binder<'a>(binder: &'a Binder, see: &mut impl FnMut(&'a str)) {
    match &binder.p {
        Some(p) => text_of_node(p, see),
        None => see(&binder.ty),
    }
}

fn text_of_node<'a>(node: &'a Node, see: &mut impl FnMut(&'a str)) {
    match node {
        Node::Atom(s) => see(s),
        Node::And(a) | Node::Or(a) => a.iter().for_each(|n| text_of_node(n, see)),
        Node::Not(a) => text_of_node(a, see),
        Node::Iff(a) | Node::Imp(a) => a.iter().for_each(|n| text_of_node(n, see)),
        Node::All(b, a)
        | Node::Ex(b, a)
        | Node::ExUnique(b, a)
        | Node::Finite(b, a)
        | Node::Infinite(b, a) => {
            b.iter().for_each(|b| text_of_binder(b, see));
            text_of_node(a, see);
        }
        Node::Eventually(filter, b, a) | Node::Frequently(filter, b, a) => {
            filter.texts().for_each(&mut *see);
            text_of_binder(b, see);
            text_of_node(a, see);
        }
    }
}

/// `⟨1 / 2, half._proof_1⟩` becomes `⟨1 / 2, ⋯⟩`. Lean prints `⋯` for any proof but these, whose
/// name it made. They never have arguments.
pub fn hide_proofs(lean: &str) -> String {
    const MARK: &str = "._proof_";
    let mut out = String::new();
    let mut rest = lean;
    while let Some(at) = rest.find(MARK) {
        let (before, after) = (&rest[..at], &rest[at + MARK.len()..]);
        let number = |c: char| c == '_' || c.is_ascii_digit();
        rest = after.trim_start_matches(number);
        if rest.len() == after.len() {
            out.push_str(before);
            out.push_str(MARK);
        } else {
            let in_name = |c: char| c == '.' || is_identifier_char(c);
            out.push_str(before.trim_end_matches(in_name));
            out.push('⋯');
        }
    }
    out + rest
}

struct Word<'a> {
    text: &'a str,
    /// Follows a dot: `fst` in `p.fst`. The bounds of `a..b` do not.
    field: bool,
}

/// `«a b»` is one word, whatever it contains.
fn words(lean: &str) -> impl Iterator<Item = Word<'_>> {
    let mut at = 0;
    std::iter::from_fn(move || {
        loop {
            let (before, rest) = lean.split_at(at);
            let first = rest.chars().next()?;
            let len = match first {
                '«' => rest.find('»').map_or(0, |end| end + '»'.len_utf8()),
                _ => rest.find(|c| !is_identifier_char(c)).unwrap_or(rest.len()),
            };
            if len == 0 {
                at += first.len_utf8();
                continue;
            }
            at += len;
            return Some(Word {
                text: &rest[..len],
                field: before.ends_with('.') && !before.ends_with(".."),
            });
        }
    })
}

/// `isIdRest` of Lean. `ᵀ` or `⁻¹` after a name are notations, not letters.
fn is_identifier_char(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(c, '_' | '\'' | '!' | '?' | '✝')
        || matches!(c as u32,
            0x3b1..=0x3c9 | 0x391..=0x3a9 | 0x3ca..=0x3fb | 0x1f00..=0x1ffe
            | 0x2100..=0x214f | 0x1d49c..=0x1d59f | 0xc0..=0xff | 0x100..=0x17f
            | 0x2080..=0x2089 | 0x2090..=0x209c | 0x1d62..=0x1d6a | 0x2c7c)
            && !matches!(c, 'λ' | 'Π' | 'Σ' | '×' | '÷')
}

#[derive(Default)]
pub struct Names<'a> {
    /// Identifiers of the formulas and of the types.
    pub used: HashSet<&'a str>,
    /// Same, without the fields: `p.fst` shows `p`, not a variable `fst`.
    shown: HashSet<&'a str>,
    /// Names of the variables and of the hypotheses introduced inside.
    pub bound: HashSet<&'a str>,
}

impl<'a> Names<'a> {
    pub fn of_tree(tree: &'a Tree) -> Names<'a> {
        let mut names = Names::of_content(tree);
        tree.binders.iter().for_each(|b| names.add_type(b));
        names
    }

    /// What follows the binders.
    pub fn of_content(tree: &'a Tree) -> Names<'a> {
        let mut names = Names::default();
        tree.concl
            .iter()
            .chain(&tree.body)
            .for_each(|n| names.add(n));
        if let Some(set) = &tree.set {
            names.add_binder(&set.binder);
            names.add(&set.condition);
        }
        tree.value.iter().for_each(|v| names.add_text(v));
        names
    }

    /// Fields of a structure.
    pub fn of_binders(binders: &'a [Binder]) -> Names<'a> {
        let mut names = Names::default();
        binders.iter().for_each(|b| names.add_binder(b));
        names
    }

    pub fn contains(&self, name: &str) -> bool {
        self.used.contains(name) || self.bound.contains(name)
    }

    /// The variable `name` can be seen. A field with the same name does not count.
    pub fn shows(&self, name: &str) -> bool {
        self.shown.contains(name) || self.bound.contains(name)
    }

    fn add_text(&mut self, lean: &'a str) {
        for word in words(lean) {
            self.used.insert(word.text);
            if !word.field {
                self.shown.insert(word.text);
            }
        }
    }

    /// The type of `binder`, its own name excluded.
    pub fn add_type(&mut self, binder: &'a Binder) {
        self.add_text(&binder.ty);
        if let Some(p) = &binder.p {
            self.add(p);
        }
    }

    fn add_binder(&mut self, binder: &'a Binder) {
        self.bound.extend(binder.name.as_deref());
        self.add_type(binder);
    }

    pub fn add(&mut self, node: &'a Node) {
        match node {
            Node::Atom(s) => self.add_text(s),
            Node::And(a) | Node::Or(a) => a.iter().for_each(|n| self.add(n)),
            Node::Not(a) => self.add(a),
            Node::Iff(a) | Node::Imp(a) => a.iter().for_each(|n| self.add(n)),
            Node::All(b, a)
            | Node::Ex(b, a)
            | Node::ExUnique(b, a)
            | Node::Finite(b, a)
            | Node::Infinite(b, a) => {
                b.iter().for_each(|b| self.add_binder(b));
                self.add(a);
            }
            Node::Eventually(filter, b, a) | Node::Frequently(filter, b, a) => {
                filter.texts().for_each(|s| self.add_text(s));
                self.add_binder(b);
                self.add(a);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_in_a_text() {
        for (name, text, count) in [
            ("Near", "`Near 0 x`", 1),
            ("Near", "`¬Near ∧ (Near)`", 2),
            ("Near", "`p.Near x`, `Near.f x`", 2),
            ("Near", "`Nearly`, `isNear`, `Near'`", 0),
            ("Near", "", 0),
            ("Fin.cast", "{ a := Fin.cast eq, b := Fin.cast ⋯ }", 2),
            ("Fin.cast", "i.cast + Fin.cast ⋯ i", 2),
            ("Fin.cast", "cast h x + Fin.cast_eq + Fin.castLE", 0),
            ("Set.Finite.toFinset", "↑⋯.toFinset.card", 1),
            ("Fin.mk", "⟨0, ⋯⟩", 0),
        ] {
            assert_eq!(occurrences(text, name), count, "{name} in {text}");
        }
    }

    #[test]
    fn proofs_that_lean_named() {
        for (lean, want) in [
            ("⟨1 / 2, CAT.half._proof_1⟩", "⟨1 / 2, ⋯⟩"),
            (
                "{ a := x, b := f._proof_1_4, c := f._proof_2 }",
                "{ a := x, b := ⋯, c := ⋯ }",
            ),
            ("f a._proof_1 y", "f ⋯ y"),
            ("f x._proof x._proof_of y", "f x._proof x._proof_of y"),
            ("x ^ 2", "x ^ 2"),
        ] {
            assert_eq!(hide_proofs(lean), want);
        }
    }
}
