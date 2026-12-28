//! Logical structure of a proposition, and its layout.
//!
//! A phrase is written on one line when it is short and simple, as nested lists otherwise.
//!
//! Precedence on one line:
//! - an operand of "and", "or", "if and only if" is a formula or stands in parentheses;
//! - what follows a quantifier, "then" or "not" is never a bare "and", "or", "if and only if";
//! - "if … then" encloses its hypotheses.
//!
//! Parentheses need text after them: at the end of a line, a list replaces them.

use super::mention::{Names, is_name};
use super::words::{Bound, Group, Heading, Junction, Quantifier, Sort, Words, fragment};
use super::{Reading, Text};
use crate::tree::{Binder, Class, Filter, Node, Set};

#[derive(Debug, Clone, PartialEq)]
pub enum Phrase<'a> {
    Atom(&'a str),
    And(Vec<Clause<'a>>),
    Or(Vec<Phrase<'a>>),
    Not(Box<Phrase<'a>>),
    Iff(Box<[Phrase<'a>; 2]>),
    If(Vec<Clause<'a>>, Box<Phrase<'a>>),
    Quantified(Quantifier<'a>, Vec<Group<'a>>, Box<Phrase<'a>>),
    /// `true`: finitely many. The groups are the parts of one element.
    Counted(bool, Vec<Group<'a>>, Box<Phrase<'a>>),
}

/// A phrase that other phrases can name.
#[derive(Debug, Clone, PartialEq)]
pub struct Clause<'a> {
    pub label: Option<&'a str>,
    pub phrase: Phrase<'a>,
}

impl<'a> Clause<'a> {
    pub fn of_hypothesis(binder: &'a Binder) -> Clause<'a> {
        Clause {
            label: binder.name.as_deref(),
            phrase: binder
                .p
                .as_ref()
                .map_or(Phrase::Atom(&binder.ty), Phrase::new),
        }
    }
}

impl<'a> Phrase<'a> {
    pub fn new(node: &'a Node) -> Phrase<'a> {
        match node {
            Node::Atom(s) => Phrase::Atom(s),
            Node::And(nodes) => Phrase::And(
                nodes
                    .iter()
                    .enumerate()
                    .flat_map(|(i, n)| {
                        let others = nodes.iter().enumerate().filter(|(j, _)| *j != i);
                        Phrase::new(n).opened(others.map(|(_, n)| n))
                    })
                    .collect(),
            ),
            Node::Or(nodes) => Phrase::Or(
                nodes
                    .iter()
                    .flat_map(|n| match Phrase::new(n) {
                        Phrase::Or(inner) => inner,
                        other => vec![other],
                    })
                    .collect(),
            ),
            Node::Not(inner) => Phrase::new(inner).negated(),
            Node::Iff(sides) => {
                Phrase::Iff(Box::new([Phrase::new(&sides[0]), Phrase::new(&sides[1])]))
            }
            Node::Imp(sides) => implies(
                Phrase::new(&sides[0]).opened([&sides[1]]),
                Phrase::new(&sides[1]),
            ),
            Node::All(binders, body) => quantify(Quantifier::All, binders, Phrase::new(body)),
            Node::Ex(binders, body) => quantify(Quantifier::Exists, binders, Phrase::new(body)),
            // One "unique" per binder: `∃! x, ∃! y, p` does not say that the pair is unique.
            Node::ExUnique(binders, body) => binders
                .iter()
                .rev()
                .fold(Phrase::new(body), |body, binder| {
                    quantify(Quantifier::Unique, std::slice::from_ref(binder), body)
                }),
            Node::Finite(binders, body) => counted(true, binders, Phrase::new(body)),
            Node::Infinite(binders, body) => counted(false, binders, Phrase::new(body)),
            Node::Eventually(filter, binder, body) => {
                along(Quantifier::Almost(filter), binder, Phrase::new(body))
            }
            Node::Frequently(filter, binder, body) => match filter {
                Filter::Top => along(Quantifier::ArbitrarilyLarge, binder, Phrase::new(body)),
                Filter::Cofinite => counted(false, std::slice::from_ref(binder), Phrase::new(body)),
                // No words of its own: its definition.
                _ => {
                    let never = Phrase::new(body).negated();
                    along(Quantifier::Almost(filter), binder, never).negated()
                }
            },
        }
    }

    fn negated(self) -> Phrase<'a> {
        match self {
            // In Mathlib, `s.Infinite` is defined as `¬ s.Finite`.
            Phrase::Counted(finite, groups, body) => Phrase::Counted(!finite, groups, body),
            other => Phrase::Not(Box::new(other)),
        }
    }

    /// Same as [`Phrase::clauses`], next to other statements.
    ///
    /// Opened, `∃ (h : A), B` shows the name `h` to its neighbours. It stays closed when one of
    /// them uses that name: there it means something else.
    fn opened(self, others: impl IntoIterator<Item = &'a Node>) -> Vec<Clause<'a>> {
        if let Phrase::And(clauses) = &self
            && clauses.iter().any(|c| c.label.is_some())
        {
            let mut names = Names::default();
            others.into_iter().for_each(|n| names.add(n));
            let mut labels = clauses.iter().filter_map(|c| c.label);
            if labels.any(|l| names.contains(l)) {
                return vec![Clause {
                    label: None,
                    phrase: self,
                }];
            }
        }
        self.clauses()
    }

    /// Operands when the phrase is a conjunction, itself otherwise.
    fn clauses(self) -> Vec<Clause<'a>> {
        match self {
            Phrase::And(clauses) => clauses,
            phrase => vec![Clause {
                label: None,
                phrase,
            }],
        }
    }

    fn is_atom(&self) -> bool {
        matches!(self, Phrase::Atom(_))
    }
}

/// The words are the same on both sides of an equivalence, the formulas are not:
/// - `(a ∧ b) ∧ c ↔ a ∧ b ∧ c`: the tree is flat, two equal sides can come from there;
/// - `a ∧ b → c ↔ a → b → c`, `(∃ _ : a, b) ↔ a ∧ b`.
pub fn loses_an_equivalence(node: &Node) -> bool {
    let Node::Iff(sides) = node else {
        return false;
    };
    let (left, right) = (Phrase::new(&sides[0]), Phrase::new(&sides[1]));
    // The label of a hypothesis does not change what is said.
    let same = |a: &[Clause], b: &[Clause]| {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.phrase == b.phrase)
    };
    let same = match (&left, &right) {
        (Phrase::And(a), Phrase::And(b)) => same(a, b),
        (Phrase::If(a, x), Phrase::If(b, y)) => same(a, b) && x == y,
        (a, b) => a == b,
    };
    let flat = matches!(left, Phrase::And(_) | Phrase::Or(_));
    same && (flat || sides[0] != sides[1])
}

/// `A → B → C` is read "if A and B, then C".
fn implies<'a>(mut hypotheses: Vec<Clause<'a>>, conclusion: Phrase<'a>) -> Phrase<'a> {
    match conclusion {
        Phrase::If(more, conclusion) => {
            hypotheses.extend(more);
            Phrase::If(hypotheses, conclusion)
        }
        conclusion => Phrase::If(hypotheses, Box::new(conclusion)),
    }
}

/// `∀ᶠ x in f, p`, `∃ᶠ x in f, p`. The first condition stays in the phrase: "large enough" is about
/// the variable alone.
fn along<'a>(quantifier: Quantifier<'a>, binder: &'a Binder, body: Phrase<'a>) -> Phrase<'a> {
    Phrase::Quantified(quantifier, Group::collect([binder]), Box::new(body))
}

/// Splits the binders into runs of variables and runs of hypotheses:
/// - `∀ (h : A), B` is read "if A, then B";
/// - `∃ (h : A), B` is read "A and B", and so is `∃! (h : A), B`: a proposition has at most one
///   proof in Lean.
fn quantify<'a>(quantifier: Quantifier<'a>, binders: &'a [Binder], body: Phrase<'a>) -> Phrase<'a> {
    let runs: Vec<&[Binder]> = binders
        .chunk_by(|a, b| (a.class == Class::Prop) == (b.class == Class::Prop))
        .collect();
    runs.into_iter().rev().fold(body, |body, run| {
        if run[0].class == Class::Prop {
            let mut clauses: Vec<Clause> = run.iter().map(Clause::of_hypothesis).collect();
            return match quantifier {
                Quantifier::All => implies(clauses, body),
                _ => {
                    clauses.extend(body.clauses());
                    Phrase::And(clauses)
                }
            };
        }
        let mut groups = Group::collect(run);
        let body = absorb_bound(quantifier, &mut groups, body);
        Phrase::Quantified(quantifier, groups, Box::new(body))
    })
}

/// `{x : T | p}.Finite`, `{(x, y) : T × U | p}.Finite`. Two variables make one element: a condition
/// on the last one stays in the list.
fn counted<'a>(finite: bool, binders: &'a [Binder], body: Phrase<'a>) -> Phrase<'a> {
    let mut groups = Group::collect(binders);
    let body = match binders {
        [_] => absorb_bound(Quantifier::Exists, &mut groups, body),
        _ => body,
    };
    Phrase::Counted(finite, groups, Box::new(body))
}

/// `{x : T | p}`: the variable, with its bound, and the condition left.
pub fn members(set: &Set) -> (Group<'_>, Phrase<'_>) {
    let mut groups = Group::collect([&set.binder]);
    let condition = Phrase::new(&set.condition);
    let condition = absorb_bound(Quantifier::Exists, &mut groups, condition);
    (groups.remove(0), condition)
}

/// Bounded quantifier: moves the first condition into the group of the last variable.
fn absorb_bound<'a>(
    quantifier: Quantifier,
    groups: &mut Vec<Group<'a>>,
    body: Phrase<'a>,
) -> Phrase<'a> {
    let Some(last) = groups.last_mut() else {
        return body;
    };
    let Some(&Some(name)) = last.names.last() else {
        return body;
    };
    if matches!(last.sort, Sort::Prop | Sort::Type | Sort::Inst(_)) {
        return body;
    }
    let first_bound = |clauses: &[Clause<'a>]| match clauses.first() {
        Some(Clause {
            label: None,
            phrase: Phrase::Atom(atom),
        }) => bound(atom, name),
        _ => None,
    };
    let (bound, body) = match (quantifier, body) {
        (Quantifier::All, Phrase::If(mut hypotheses, conclusion)) => {
            let Some(bound) = first_bound(&hypotheses) else {
                return Phrase::If(hypotheses, conclusion);
            };
            hypotheses.remove(0);
            let rest = if hypotheses.is_empty() {
                *conclusion
            } else {
                Phrase::If(hypotheses, conclusion)
            };
            (bound, rest)
        }
        (Quantifier::Exists | Quantifier::Unique, Phrase::And(mut clauses)) => {
            let Some(bound) = first_bound(&clauses) else {
                return Phrase::And(clauses);
            };
            // One clause left with a label: the label has no place outside a conjunction.
            if clauses.len() == 2 && clauses[1].label.is_some() {
                return Phrase::And(clauses);
            }
            clauses.remove(0);
            let rest = if clauses.len() == 1 {
                clauses.remove(0).phrase
            } else {
                Phrase::And(clauses)
            };
            (bound, rest)
        }
        (_, body) => return body,
    };
    if last.count() > 1 {
        last.names.pop();
        let sort = last.sort;
        groups.push(Group {
            sort,
            names: vec![Some(name)],
            bound: Some(bound),
        });
    } else {
        last.bound = Some(bound);
    }
    body
}

/// `atom` is `name ∈ …` or a comparison with `name` on the left.
fn bound<'a>(atom: &'a str, name: &str) -> Option<Bound<'a>> {
    let rest = atom.strip_prefix(name)?.strip_prefix(' ')?;
    let (relation, set) = rest.split_once(' ')?;
    let membership = match relation {
        // `[1, 2]`, `Set.Icc 0 1` and `univ` exist for many types.
        "∈" | "∉" => is_name(set) && crate::names::last_component(set) != "univ",
        "<" | ">" | "≤" | "≥" | "≠" | "⊆" | "⊂" | "⊇" | "⊃" => false,
        _ => return None,
    };
    Some(Bound { atom, membership })
}

/// Longest phrase kept on one line, in characters.
const LINE: usize = 120;
/// Most operands kept on one line.
const OPERANDS: usize = 3;

struct Inline {
    text: String,
    /// Nesting of the parentheses.
    parens: usize,
    /// Too many operands somewhere.
    crowded: bool,
    /// Ends with a statement in parentheses.
    closed: bool,
}

impl Inline {
    fn wrapped(self) -> Inline {
        Inline {
            text: format!("({})", self.text),
            parens: self.parens + 1,
            closed: true,
            ..self
        }
    }

    fn map(self, f: impl FnOnce(&str) -> String) -> Inline {
        Inline {
            text: f(&self.text),
            ..self
        }
    }

    /// Good for one line, with text after it.
    fn fits(&self) -> bool {
        !self.crowded && self.parens <= 1 && self.text.chars().count() <= LINE
    }

    /// Good for the end of a line.
    fn ends(&self) -> bool {
        self.fits() && !self.closed
    }
}

impl<W: Words> Reading<'_, W> {
    /// A phrase at the start of a line, or after a colon.
    pub(super) fn statement(&self, phrase: &Phrase) -> Text {
        let line = self.inline(phrase, false);
        let junction = matches!(phrase, Phrase::And(_) | Phrase::Or(_));
        if phrase.is_atom() || (line.ends() && !(junction && line.parens > 0)) {
            Text::line(line.text)
        } else {
            self.list(phrase, false)
        }
    }

    /// Items of a conjunction that does not fit on one line. The caller writes the heading.
    pub(super) fn long_conjunction(&self, phrase: &Phrase) -> Option<Vec<Text>> {
        match phrase {
            Phrase::And(clauses) if !self.statement(phrase).items.is_empty() => {
                Some(clauses.iter().map(|c| self.item(c)).collect())
            }
            _ => None,
        }
    }

    pub(super) fn item(&self, clause: &Clause) -> Text {
        let text = self.statement(&clause.phrase);
        match clause.label {
            Some(label) => text.prefixed(&format!("({}) ", fragment(label))),
            None => text,
        }
    }

    /// A phrase that follows a quantifier or "then", on the same line.
    fn continuation(&self, phrase: &Phrase, dependent: bool) -> Text {
        let line = self.scope(phrase, dependent);
        if phrase.is_atom() || line.ends() {
            Text::line(line.text)
        } else {
            self.list(phrase, dependent)
        }
    }

    /// Layout of a phrase that does not fit on one line.
    fn list(&self, phrase: &Phrase, dependent: bool) -> Text {
        let heading = |h| self.words.heading(h, dependent).to_owned();
        match phrase {
            Phrase::Atom(s) => Text::line(fragment(s)),
            Phrase::And(clauses) => Text {
                head: heading(Heading::AllTrue),
                items: clauses.iter().map(|c| self.item(c)).collect(),
            },
            Phrase::Or(phrases) => Text {
                head: heading(Heading::OneTrue),
                items: phrases.iter().map(|p| self.statement(p)).collect(),
            },
            Phrase::Not(inner) => Text {
                head: heading(Heading::False),
                items: vec![self.statement(inner)],
            },
            Phrase::Iff(sides) => Text {
                head: heading(Heading::Equivalent),
                items: sides.iter().map(|p| self.statement(p)).collect(),
            },
            Phrase::If(hypotheses, conclusion) => {
                let line = self.hypotheses(hypotheses);
                if line.fits() {
                    // "tel que si A, alors il n'est pas vrai que B": no subjunctive after "si".
                    let mut text = self.continuation(conclusion, false);
                    text.head = self.words.if_then(&line.text, &text.head);
                    return text;
                }
                let colon = self.words.colon();
                let mut items: Vec<Text> = hypotheses
                    .iter()
                    .map(|c| {
                        let label = c
                            .label
                            .map(|l| format!(" ({})", fragment(l)))
                            .unwrap_or_default();
                        let lead = format!("{}{label}{colon} ", self.words.hypothesis());
                        self.statement(&c.phrase).prefixed(&lead)
                    })
                    .collect();
                let lead = format!("{}{colon} ", self.words.conclusion());
                items.push(self.statement(conclusion).prefixed(&lead));
                Text {
                    head: heading(Heading::Implication),
                    items,
                }
            }
            Phrase::Quantified(quantifier, groups, body) => {
                let lead = self.words.quantifier(*quantifier, groups);
                if quantifier.is_universal() {
                    return self
                        .continuation(body, dependent)
                        .prefixed(&format!("{lead}, "));
                }
                self.such_that(lead, body)
            }
            Phrase::Counted(finite, groups, body) => {
                self.such_that(self.words.amount(*finite, groups, dependent), body)
            }
        }
    }

    /// `lead` ends with "such that".
    pub(super) fn such_that(&self, lead: String, body: &Phrase) -> Text {
        if let Phrase::And(clauses) = body {
            return Text {
                head: lead,
                items: clauses.iter().map(|c| self.item(c)).collect(),
            };
        }
        let mut text = self.continuation(body, true);
        text.head = self.words.that(&lead, &text.head);
        text
    }

    /// The phrase on one line, without outer parentheses.
    fn inline(&self, phrase: &Phrase, dependent: bool) -> Inline {
        match phrase {
            Phrase::Atom(s) => Inline {
                text: fragment(s),
                parens: 0,
                crowded: false,
                closed: false,
            },
            Phrase::And(clauses) => {
                self.joined(clauses.iter().map(|c| self.labelled(c)), Junction::And)
            }
            Phrase::Or(phrases) => {
                self.joined(phrases.iter().map(|p| self.operand(p)), Junction::Or)
            }
            Phrase::Not(inner) => match **inner {
                Phrase::Atom(_) | Phrase::Quantified(..) => self.inline(inner, false),
                _ => self.inline(inner, false).wrapped(),
            }
            .map(|s| self.words.not(s, dependent)),
            Phrase::Iff(sides) => {
                let (left, right) = (self.operand(&sides[0]), self.operand(&sides[1]));
                Inline {
                    text: self.words.iff(&left.text, &right.text),
                    parens: left.parens.max(right.parens),
                    crowded: left.crowded || right.crowded,
                    closed: right.closed,
                }
            }
            Phrase::If(hypotheses, conclusion) => {
                let left = self.hypotheses(hypotheses);
                let right = self.scope(conclusion, false);
                Inline {
                    text: self.words.if_then(&left.text, &right.text),
                    parens: left.parens.max(right.parens),
                    crowded: left.crowded || right.crowded,
                    closed: right.closed,
                }
            }
            Phrase::Quantified(quantifier, groups, body) => {
                let lead = self.words.quantifier(*quantifier, groups);
                if quantifier.is_universal() {
                    self.scope(body, dependent).map(|s| format!("{lead}, {s}"))
                } else {
                    self.scope(body, true).map(|s| self.words.that(&lead, s))
                }
            }
            Phrase::Counted(finite, groups, body) => {
                let lead = self.words.amount(*finite, groups, dependent);
                self.scope(body, true).map(|s| self.words.that(&lead, s))
            }
        }
    }

    fn joined(&self, operands: impl Iterator<Item = Inline>, junction: Junction) -> Inline {
        let operands: Vec<Inline> = operands.collect();
        Inline {
            parens: operands.iter().map(|o| o.parens).max().unwrap_or(0),
            crowded: operands.len() > OPERANDS || operands.iter().any(|o| o.crowded),
            closed: operands.last().is_some_and(|o| o.closed),
            text: self.words.join(
                &operands.into_iter().map(|o| o.text).collect::<Vec<_>>(),
                junction,
            ),
        }
    }

    /// Side of a connective.
    fn operand(&self, phrase: &Phrase) -> Inline {
        let line = self.inline(phrase, false);
        if phrase.is_atom() {
            line
        } else {
            line.wrapped()
        }
    }

    fn labelled(&self, clause: &Clause) -> Inline {
        self.operand(&clause.phrase)
            .map(|s| with_label(s, clause.label))
    }

    /// What follows a quantifier or "then".
    fn scope(&self, phrase: &Phrase, dependent: bool) -> Inline {
        match phrase {
            Phrase::And(_) | Phrase::Or(_) | Phrase::Iff(_) => self.inline(phrase, false).wrapped(),
            _ => self.inline(phrase, dependent),
        }
    }

    /// Between "if" and "then".
    fn hypotheses(&self, clauses: &[Clause]) -> Inline {
        if let [Clause { label, phrase }] = clauses {
            // With a name after it, "not A (h)" could name A.
            let bare = match phrase {
                Phrase::Atom(_) => true,
                _ if label.is_some() => false,
                Phrase::Or(_) => true,
                Phrase::Not(inner) => inner.is_atom(),
                Phrase::Quantified(q, _, body) => !q.has_comma() && body.is_atom(),
                Phrase::Counted(_, _, body) => body.is_atom(),
                _ => false,
            };
            if bare {
                return self.inline(phrase, false).map(|s| with_label(s, *label));
            }
        }
        self.joined(clauses.iter().map(|c| self.labelled(c)), Junction::And)
    }
}

fn with_label(s: &str, label: Option<&str>) -> String {
    match label {
        Some(label) => format!("{s} ({})", fragment(label)),
        None => s.to_owned(),
    }
}
