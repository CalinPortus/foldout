//! Order of the arguments and hypotheses of a declaration.
//!
//! - Hypotheses keep their order and never move up.
//! - A variable or a structure moves above the hypotheses that it does not mention: the reader
//!   gets one list of hypotheses.
//! - A variable stays below the structures written before it, because its type can depend on them
//!   without showing it. A variable whose type is fixed (`ℝ`, `Type`) moves above them too.
//! - Mentions are looked up in the printed types. A proof hidden by the printer (`⋯`) can come from
//!   any hypothesis, so such a type stays where it is.
//! - A variable `x` stays below a hypothesis that uses the name `x` for something else, as in
//!   `(h : ∀ x, P x) (x : ℝ)`: above it, the reader would take one for the other.

use super::mention::{Names, identifiers};
use super::phrase::Clause;
use super::words::{Group, Sort, fragment};
use crate::tree::{Binder, Class, Info, Node};
use std::collections::HashSet;

#[derive(Debug, PartialEq)]
pub enum Paragraph<'a> {
    Variables(Vec<Group<'a>>),
    /// Type classes. `data` add operations, `properties` only assume facts.
    Structures {
        data: Vec<String>,
        properties: Vec<String>,
    },
    Hypotheses(Vec<Clause<'a>>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Variable,
    Structure,
    Hypothesis,
}

fn role(binder: &Binder) -> Role {
    match binder.class {
        Class::Inst => Role::Structure,
        Class::Prop
            if binder.info == Info::Inst && matches!(binder.p, None | Some(Node::Atom(_))) =>
        {
            Role::Structure
        }
        Class::Prop => Role::Hypothesis,
        _ => Role::Variable,
    }
}

struct Block<'a> {
    role: Role,
    binders: Vec<&'a Binder>,
}

/// `names`: those of the whole tree. An automatic name is shown when a formula uses it.
pub fn plan<'a>(binders: &'a [Binder], names: &Names) -> Vec<Paragraph<'a>> {
    let mut blocks: Vec<Block> = Vec::new();
    for binder in binders {
        let role = role(binder);
        let at = place(&blocks, binder, role);
        match at {
            Place::In(i) => blocks[i].binders.push(binder),
            Place::Before(i) => blocks.insert(
                i,
                Block {
                    role,
                    binders: vec![binder],
                },
            ),
        }
    }
    blocks.into_iter().map(|b| paragraph(b, names)).collect()
}

enum Place {
    In(usize),
    Before(usize),
}

fn place(blocks: &[Block], binder: &Binder, role: Role) -> Place {
    let end = blocks.len();
    if role == Role::Hypothesis {
        return match blocks.last() {
            Some(b) if b.role == role => Place::In(end - 1),
            _ => Place::Before(end),
        };
    }
    // Last block that has to stay above.
    let words: HashSet<&str> = identifiers(&binder.ty).collect();
    let mentions = |b: &Block| {
        b.binders
            .iter()
            .any(|o| o.name.as_deref().is_some_and(|n| words.contains(n)))
    };
    // `binder` is not declared yet in these blocks: its name means something else there.
    let reuses = |b: &Block| {
        binder.name.as_deref().is_some_and(|n| {
            let mut names = Names::default();
            b.binders.iter().for_each(|o| names.add_type(o));
            names.contains(n)
        })
    };
    let hidden_proof = binder.ty.contains('⋯');
    let closed = role == Role::Variable && Sort::of_binder(binder).is_closed();
    let floor = blocks.iter().rposition(|b| match b.role {
        Role::Hypothesis => hidden_proof || mentions(b) || reuses(b),
        Role::Structure if role == Role::Variable && !closed => true,
        _ => mentions(b) || reuses(b),
    });
    // Inside a block of structures, properties are written after the data.
    let after_property = |b: &Block| {
        binder.class == Class::Inst
            && b.binders.iter().any(|o| {
                o.class == Class::Prop && o.name.as_deref().is_some_and(|n| words.contains(n))
            })
    };
    let first = floor.map_or(0, |f| {
        if blocks[f].role == role && !after_property(&blocks[f]) {
            f
        } else {
            f + 1
        }
    });
    if let Some(i) = (first..end).rev().find(|&i| blocks[i].role == role) {
        return Place::In(i);
    }
    match blocks.last() {
        Some(b) if b.role == Role::Hypothesis && first < end => Place::Before(end - 1),
        _ => Place::Before(end),
    }
}

fn paragraph<'a>(block: Block<'a>, names: &Names) -> Paragraph<'a> {
    match block.role {
        Role::Variable => Paragraph::Variables(Group::collect(block.binders)),
        Role::Hypothesis => Paragraph::Hypotheses(
            block
                .binders
                .into_iter()
                .map(Clause::of_hypothesis)
                .collect(),
        ),
        Role::Structure => {
            let show = |b: &&Binder| match b.name.as_deref() {
                Some(n) if !is_automatic(n) || names.used.contains(n) => {
                    format!("{} ({})", fragment(&b.ty), fragment(n))
                }
                _ => fragment(&b.ty),
            };
            let (data, properties): (Vec<&Binder>, Vec<&Binder>) = block
                .binders
                .into_iter()
                .partition(|b| b.class == Class::Inst);
            Paragraph::Structures {
                data: data.iter().map(show).collect(),
                properties: properties.iter().map(show).collect(),
            }
        }
    }
}

/// Name given by Lean to an instance argument without one: `inst`, `inst_1`.
fn is_automatic(name: &str) -> bool {
    name.strip_prefix("inst").is_some_and(|rest| {
        rest.is_empty()
            || rest
                .strip_prefix('_')
                .is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit()))
    })
}
