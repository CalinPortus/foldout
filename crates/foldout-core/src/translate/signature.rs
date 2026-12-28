//! Reads the arguments and the type of the result in a printed signature:
//! `f {α : Type u} (x y : α) [Fintype α] : Set α`.

use super::words::one_line;
use crate::tree::{Binder, Tree};

#[derive(Debug, PartialEq)]
pub struct Header {
    /// Number of arguments before the colon.
    pub arguments: usize,
    /// Type after the colon, on one line.
    pub result: String,
}

impl Header {
    /// Type of the declaration applied to `count` arguments. `f : ℕ → Fin 3` gives `Fin 3` for one.
    /// `None` when the arguments after the colon are not those of the tree.
    pub fn applied(&self, tree: &Tree, count: usize) -> Option<String> {
        let mut rest = self.result.as_str();
        for binder in tree.binders.get(self.arguments..count)? {
            rest = after_arrow(rest, binder)?;
        }
        Some(rest.to_owned())
    }
}

/// `ty → rest`, `(x : ty) → rest` and the other brackets.
fn after_arrow<'a>(text: &'a str, binder: &Binder) -> Option<&'a str> {
    let ty = &binder.ty;
    let typed = binder.name.as_ref().map(|n| format!("{n} : {ty}"));
    let shapes = [ty.clone(), format!("({ty})"), format!("[{ty}]")]
        .into_iter()
        .chain(typed.into_iter().flat_map(|t| {
            [('(', ')'), ('{', '}'), ('[', ']'), ('⦃', '⦄')]
                .map(|(open, close)| format!("{open}{t}{close}"))
        }));
    shapes
        .filter_map(|s| text.strip_prefix(s.as_str())?.strip_prefix(" → "))
        .next()
}

/// `None` when the signature is not understood, or does not match the binders of the tree.
/// The caller then says nothing about the result.
pub fn parse(stmt: &str, tree: &Tree) -> Option<Header> {
    let mut rest = after_name(stmt)?;
    let mut arguments = 0;
    let mut hidden = false;
    loop {
        rest = rest.trim_start();
        let first = rest.chars().next()?;
        if first == ':' {
            let result = rest[1..].trim();
            let clear = !result.is_empty() && !(hidden && result.contains('✝'));
            let result = one_line(result);
            return clear.then_some(Header { arguments, result });
        }
        let inside_len = matching(rest)?;
        let inside = &rest[first.len_utf8()..inside_len];
        let names: Vec<Option<&str>> = match top_level_colon(inside) {
            Some(at) => inside[..at].split_whitespace().map(Some).collect(),
            None if first == '[' => vec![None],
            None => return None,
        };
        for name in names {
            let binder = tree.binders.get(arguments)?;
            // `x✝`: the author gave no name, the tree has another one or none.
            let made = name.is_some_and(|n| n.contains('✝'));
            hidden |= made;
            // Another name means another variable: the result would refer to unknown names.
            if first != '[' && !made && name != binder.name.as_deref() {
                return None;
            }
            arguments += 1;
        }
        rest = &rest[inside_len + rest[inside_len..].chars().next()?.len_utf8()..];
    }
}

/// Skips the name and its universe list `.{u, v}`.
fn after_name(stmt: &str) -> Option<&str> {
    let mut depth = 0i32;
    let mut quoted = false;
    for (i, c) in stmt.trim_start().char_indices() {
        match c {
            '«' => quoted = true,
            '»' => quoted = false,
            '{' if !quoted => depth += 1,
            '}' if !quoted => depth -= 1,
            c if c.is_whitespace() && depth == 0 && !quoted => {
                return Some(&stmt.trim_start()[i..]);
            }
            _ => {}
        }
    }
    None
}

fn closing(c: char) -> Option<char> {
    Some(match c {
        '(' => ')',
        '{' => '}',
        '[' => ']',
        '⦃' => '⦄',
        '⟨' => '⟩',
        _ => return None,
    })
}

/// Byte offset of the bracket that closes the first character.
fn matching(s: &str) -> Option<usize> {
    let mut stack = Vec::new();
    for (i, c) in s.char_indices() {
        if let Some(close) = closing(c) {
            stack.push(close);
        } else if stack.last() == Some(&c) {
            stack.pop();
            if stack.is_empty() {
                return Some(i);
            }
        } else if stack.is_empty() {
            return None;
        }
    }
    None
}

/// Colon outside brackets, `:=` excluded.
fn top_level_colon(s: &str) -> Option<usize> {
    let mut stack = Vec::new();
    for (i, c) in s.char_indices() {
        if let Some(close) = closing(c) {
            stack.push(close);
        } else if stack.last() == Some(&c) {
            stack.pop();
        } else if c == ':' && stack.is_empty() && s[i + 1..].starts_with(char::is_whitespace) {
            return Some(i);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::{Binder, Class, Info};

    fn tree(names: &[&str]) -> Tree {
        let binders = names
            .iter()
            .map(|n| Binder {
                name: (!n.is_empty()).then(|| (*n).to_owned()),
                ty: "T".to_owned(),
                info: Info::Explicit,
                class: Class::Obj,
                num: None,
                p: None,
                unshown: false,
            })
            .collect();
        Tree {
            binders,
            ..Tree::default()
        }
    }

    #[test]
    fn arguments_and_result() {
        let parse = |s: &'static str, names: &[&str]| {
            parse(s, &tree(names)).map(|h| (h.arguments, h.result))
        };
        let of = |n: usize, result: &str| Some((n, result.to_owned()));
        assert_eq!(parse("f : ℕ", &[]), of(0, "ℕ"));
        assert_eq!(parse("f : ℕ → ℕ", &["n"]), of(0, "ℕ → ℕ"));
        assert_eq!(
            parse(
                "A.f.{u, v} {α : Type u} (x y : α) [Fintype α] [h : Foo α]\n    ⦃z : (a : α) → β a⦄ : Set α",
                &["α", "x", "y", "", "h", "z"]
            ),
            of(6, "Set α")
        );
        assert_eq!(parse("«a b» (n : ℕ := 3) : Fin n", &["n"]), of(1, "Fin n"));
        assert_eq!(
            parse("f {inst✝ : LE α} (x : α) : Top α", &["", "x"]),
            of(2, "Top α")
        );
        assert_eq!(parse("f (x✝ : ℕ) : Fin x✝", &["x"]), None);
        assert_eq!(parse("f (x : ℕ) : ℕ", &["y"]), None);
        assert_eq!(parse("f (x : ℕ) : ℕ", &[]), None);
        assert_eq!(parse("f (x : ℕ", &["x"]), None);
        assert_eq!(parse("f", &[]), None);
    }

    #[test]
    fn arguments_after_the_colon() {
        let after = |s: &str, names: &[&str], count: usize| {
            let tree = tree(names);
            parse(s, &tree).unwrap().applied(&tree, count)
        };
        let some = |s: &str| Some(s.to_owned());
        assert_eq!(after("f : T → ℕ", &["n"], 0), some("T → ℕ"));
        assert_eq!(after("f : T → ℕ", &["n"], 1), some("ℕ"));
        assert_eq!(
            after("f (x : T) : T → (y : T) → F y", &["x", "", "y"], 3),
            some("F y")
        );
        assert_eq!(after("f : {y : T} → F y", &["y"], 1), some("F y"));
        // The result uses the name of the signature, the reading uses the one of the tree.
        assert_eq!(after("f : (i : T) → F i", &["k"], 1), None);
        assert_eq!(after("f : Family", &["i"], 1), None);
        assert_eq!(after("f : T → ℕ", &["n"], 2), None);
    }
}
