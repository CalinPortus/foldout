//! Rule-based reading of a statement, in French and in English.
//!
//! - Input: the statement tree. No network, no language model.
//! - Lean formulas are copied between backticks. Only the logical structure and the declarations
//!   of variables are put in words.
//! - Order, grouping and precedence are decided once for both languages, in [`telescope`] and
//!   [`phrase`]. [`french`] and [`english`] only choose the words.
//! - Output markup: `docs/format.md`, "summary.text markup".

mod english;
mod french;
mod mention;
mod phrase;
mod signature;
mod structure;
mod telescope;
mod words;

use crate::jsonl::Kind;
use crate::names::last_component;
use crate::tree::{Binder, Class, Info, Node, Op, Set, Tree};
use mention::{Names, hide_proofs, identifiers, is_name};
use phrase::{Clause, Phrase};
use std::collections::HashSet;
use structure::Projection;
use telescope::Paragraph;
use words::{Group, Object, Owner, Sort, Words, fragment};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lang {
    Fr,
    En,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::Fr, Lang::En];

    pub fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
        }
    }
}

/// What the tree does not say about the declaration.
#[derive(Debug, Clone, Copy)]
pub struct Subject<'a> {
    /// Name shown to the reader.
    pub name: &'a str,
    pub kind: Kind,
    pub tag: Option<&'a str>,
    /// Printed signature. Gives the type of the result of a definition, absent from the tree.
    pub stmt: Option<&'a str>,
    /// Tree of the constructor of a structure or a class. Set on the structure and on the
    /// definitions of its namespace: its projections are among them.
    pub constructor: Option<&'a Tree>,
    /// Name shown for the constant of [`lone_name`], when it is longer than the printed one.
    pub proves: Option<&'a str>,
    /// Structure that has this theorem among its fields: name shown to the reader.
    pub condition_of: Option<&'a str>,
    /// All the constructors of an inductive type, without its name. Empty when they are not known.
    pub cases: &'a [&'a str],
}

/// The whole statement, when it is one constant and no variable: `finite_obstruction :
/// FiniteObstruction`.
pub fn lone_name(tree: &Tree) -> Option<&str> {
    match &tree.concl {
        // "The statement `False` holds" would be read as a mistake.
        Some(Node::Atom(s)) if tree.binders.is_empty() && is_name(s) && s != "False" => Some(s),
        _ => None,
    }
}

/// A line and the list under it.
#[derive(Debug, Clone, PartialEq)]
struct Text {
    head: String,
    items: Vec<Text>,
}

impl Text {
    fn line(head: String) -> Text {
        Text {
            head,
            items: Vec::new(),
        }
    }

    fn prefixed(mut self, prefix: &str) -> Text {
        self.head.insert_str(0, prefix);
        self
    }
}

pub fn translate(subject: &Subject, tree: &Tree, lang: Lang) -> String {
    match lang {
        Lang::Fr => Reading {
            words: &french::French,
        }
        .of(subject, tree),
        Lang::En => Reading {
            words: &english::English,
        }
        .of(subject, tree),
    }
}

struct Reading<'w, W: Words> {
    words: &'w W,
}

impl<W: Words> Reading<'_, W> {
    fn of(&self, subject: &Subject, tree: &Tree) -> String {
        let mut out = String::new();
        if subject.kind == Kind::Axiom && tree.body.is_none() {
            self.sentence(&mut out, Text::line(self.words.axiom().to_owned()));
        }
        let names = Names::of_tree(tree);
        // Tree of the formulas, and whether the reading holds them all.
        let (mut source, mut whole) = (tree, true);
        if let Some(concl) = &tree.concl {
            self.telescope(&mut out, &tree.binders, &names);
            self.sentence(&mut out, self.proved(subject, tree, concl));
            if let Some(structure) = subject.condition_of {
                let field = fragment(last_component(subject.name));
                let condition = self.words.condition(&field, &fragment(structure));
                self.sentence(&mut out, Text::line(condition));
            }
        } else if self.field(&mut out, subject, tree, &names) {
            whole = false;
        } else if let Some(body) = &tree.body {
            self.telescope(&mut out, &tree.binders, &names);
            let term = application(subject.name, &tree.binders, None);
            self.sentence(&mut out, self.meaning(&term, body));
            self.unseen(&mut out, unseen(&tree.binders, &Names::of_content(tree)));
        } else if let Some(set) = &tree.set {
            self.telescope(&mut out, &tree.binders, &names);
            let members = Some(set.binder.ty.as_str());
            let term = application(subject.name, &tree.binders, members);
            self.sentence(&mut out, self.set(&term, set));
            self.unseen(&mut out, unseen(&tree.binders, &Names::of_content(tree)));
        } else if let Some(fields) = self.structure(&mut out, subject, tree) {
            source = fields;
        } else {
            whole = self.object(&mut out, subject, tree, &names);
        }
        self.alike(&mut out, &source.alike);
        self.hidden(&mut out, subject, tree, source, whole);
        self.unshown(&mut out, source);
        self.operations(&mut out, &source.ops, whole);
        self.vocabulary(&mut out);
        out.truncate(out.trim_end().len());
        out
    }

    fn set(&self, term: &str, set: &Set) -> Text {
        let (member, condition) = phrase::members(set);
        self.such_that(self.words.set(term, &member), &condition)
    }

    /// `NullMeasurableSet s μ` is printed `MeasurableSet s`: without a warning, the reader takes one
    /// notion for another.
    fn unseen<'b>(&self, out: &mut String, binders: impl Iterator<Item = &'b Binder>) {
        let names = binders.filter_map(|b| b.name.as_deref());
        let names: Vec<String> = names.map(fragment).collect();
        if !names.is_empty() {
            self.sentence(out, Text::line(self.words.unseen(&names)));
        }
    }

    /// Two orders on one type: `a ≤ b` is written the same way for both. Without a warning, the
    /// reader takes one for the other. Said only of formulas that this reading repeats.
    fn alike(&self, out: &mut String, formulas: &[String]) {
        let mut formulas: Vec<String> = formulas.iter().map(|f| fragment(f)).collect();
        formulas.retain(|f| out.matches(f.trim_matches('`')).count() > 1);
        if !formulas.is_empty() {
            self.sentence(out, Text::line(self.words.alike(&formulas)));
        }
    }

    /// `HostDiagonal` proved for one value of a hidden argument is written like `HostDiagonal` proved
    /// for all.
    ///
    /// - A constant that the reading does not show is left out: `⟨0, ⋯⟩` is a `Fin.mk` in Lean.
    /// - The tree does not tell to which place an entry belongs, nor whether another place has a
    ///   value that it leaves out. `Fin.cast h` and `Fin.cast ⋯` can differ.
    /// - `whole`: the reading holds the value of the definition.
    /// - The argument has a name of its own. When the reading has a variable of that name, the two
    ///   would be taken for one: "`b`, which is `b + 1`".
    fn hidden(&self, out: &mut String, subject: &Subject, tree: &Tree, source: &Tree, whole: bool) {
        const SHOWN: usize = 4;
        let mut arguments: Vec<(&str, &str, Vec<String>)> = Vec::new();
        let mut texts: Vec<&str> = Vec::new();
        for entry in &source.hidden {
            texts.push(&entry.value);
            let (function, argument) = (entry.function.as_str(), entry.argument.as_str());
            let value = fragment(&hide_proofs(&entry.value));
            let known = arguments
                .iter_mut()
                .find(|(f, n, _)| (*f, *n) == (function, argument));
            match known {
                Some((_, _, values)) if values.contains(&value) => {}
                Some((_, _, values)) => values.push(value),
                None => arguments.push((function, argument, vec![value])),
            }
        }
        if arguments.is_empty() {
            return;
        }
        mention::for_each_text(source, &mut |text| texts.push(text));
        // The type of a definition is in its signature only.
        let stmt = subject.stmt.filter(|_| tree.concl.is_none());
        let header = stmt.and_then(|s| signature::parse(s, tree));
        texts.extend(header.as_ref().map(|h| h.result.as_str()).or(stmt));
        let unread = tree.value.as_deref().filter(|_| !whole);
        let proved = lone_name(source);
        let mut variables = HashSet::new();
        for tree in [tree, source] {
            mention::for_each_binder(tree, &mut |b| variables.extend(b.name.as_deref()));
        }
        let (mut shown, mut more) = (0, 0);
        for (function, argument, values) in arguments {
            let count = |text: &str| mention::occurrences(text, function);
            let places: usize = texts.iter().map(|t| count(t)).sum();
            // The sentences above are part of the text: a value can hold another constant.
            let shows = places > 0 && count(out) > 0;
            if !shows || unread.is_some_and(|value| count(value) > 0) {
                continue;
            }
            if shown == SHOWN {
                more += 1;
                continue;
            }
            // The first sentence can hold a longer name of the same constant.
            let longer = subject.proves.filter(|_| proved == Some(function));
            let function = fragment(longer.unwrap_or(function));
            let name = fragment(argument);
            let once = places == 1;
            let sentence = if values == [name.as_str()] {
                self.words.hidden_variable(&function, &name, once)
            } else {
                let name = (!variables.contains(argument)).then_some(name.as_str());
                self.words.hidden(&function, name, &values, once)
            };
            self.sentence(out, Text::line(sentence));
            shown += 1;
        }
        if more > 0 {
            self.sentence(out, Text::line(self.words.more_hidden(more)));
        }
    }

    /// `∀ᶠ p in atTop, ↑a ≠ ↑b`, where the conversion depends on `p`: the reader would take `p` for a
    /// variable that nothing uses.
    fn unshown(&self, out: &mut String, source: &Tree) {
        let mut names: Vec<&str> = Vec::new();
        mention::for_each_binder(source, &mut |b| {
            let name = b.name.as_deref().filter(|_| b.unshown);
            names.extend(name.filter(|n| !names.contains(n)));
        });
        names.retain(|name| {
            let declares = |f: &str| {
                f.strip_prefix(*name)
                    .is_some_and(|f| f.is_empty() || f.starts_with(" : "))
            };
            mention::fragments(out).any(declares)
        });
        for name in names {
            self.sentence(out, Text::line(self.words.unshown(&fragment(name))));
        }
    }

    /// Explains the words that this reading uses, each once.
    fn vocabulary(&self, out: &mut String) {
        let said = |words: &str| mention::prose(out).any(|p| p.contains(words));
        let large = said(self.words.large_enough());
        let close = said(self.words.close_enough());
        let measure = said(self.words.by_measure());
        let filter = said(self.words.by_filter());
        for (used, sentence) in [
            (large || close, self.words.enough(large, close)),
            (measure, self.words.measure()),
            (filter, self.words.filter()),
        ] {
            if used {
                self.sentence(out, Text::line(sentence.to_owned()));
            }
        }
    }

    /// `2 - 3 = 0` and `7 / 2 = 3` are true in Lean, and false at school. `whole`: the reading holds
    /// all the formulas. Otherwise the sign can be in the Lean definition only, shown further down.
    fn operations(&self, out: &mut String, ops: &[Op], whole: bool) {
        let shown = |sign: &str| whole || out.contains(sign);
        let subtraction = ops.contains(&Op::NatSub);
        let division = ops.iter().any(|op| matches!(op, Op::NatDiv | Op::IntDiv));
        for (present, sentence, shown) in [
            (subtraction, self.words.subtraction(), shown(" - ")),
            (division, self.words.division(), shown(" / ")),
        ] {
            if present {
                let line = match shown {
                    true => sentence.to_owned(),
                    false => self.words.in_lean_definition(sentence),
                };
                self.sentence(out, Text::line(line));
            }
        }
    }

    /// The fields of a structure, and the tree that holds them. `None`, and nothing written, when
    /// they are not known.
    fn structure<'t>(
        &self,
        out: &mut String,
        subject: &Subject<'t>,
        tree: &Tree,
    ) -> Option<&'t Tree> {
        let constructor = subject.constructor?;
        let header = subject.stmt.and_then(|s| signature::parse(s, tree))?;
        if subject.kind != Kind::Inductive || header.arguments != tree.binders.len() {
            return None;
        }
        let parts = structure::parts(tree, constructor)?;
        let proposition = Sort::of_type(&header.result) == Sort::Prop;
        if constructor.binders.len() == tree.binders.len() {
            self.telescope(out, parts.parameters, &Names::of_tree(constructor));
            let term = application(subject.name, &tree.binders, None);
            self.sentence(out, Text::line(self.words.no_field(&term, proposition)));
            return Some(constructor);
        }
        // - A proposition with an object inside says that this object exists, without giving it.
        // - A type without data has at most one element: "made of" would mislead.
        if parts.data.is_empty() != proposition {
            return None;
        }
        self.telescope(out, parts.parameters, &Names::of_tree(constructor));
        let content = Names::of_binders(&constructor.binders[tree.binders.len()..]);
        // A structure can have a parameter that no field needs. An order is different: the fields
        // use its `≤` without naming it.
        let hidden = unseen(&tree.binders, &content).filter(|b| b.class == Class::Inst);
        let term = application(subject.name, &tree.binders, None);
        let properties: Vec<Text> = parts
            .properties
            .iter()
            .map(|p| self.item(&Clause::of_hypothesis(p)))
            .collect();
        if proposition {
            let head = format!("{term} {}", self.words.means());
            let items = properties;
            self.sentence(out, Text { head, items });
            self.unseen(out, hidden);
            return Some(constructor);
        }
        let one = |b: &Binder| Text::line(self.words.data(&Group::collect([b])[0]));
        let head = self.words.structure(&term, subject.tag == Some("class"));
        let items = parts.data.into_iter().map(one).collect();
        self.sentence(out, Text { head, items });
        if !properties.is_empty() {
            let head = self.words.satisfying().to_owned();
            let items = properties;
            self.sentence(out, Text { head, items });
        }
        self.unseen(out, hidden);
        Some(constructor)
    }

    /// Projection of a structure to one of its fields. `false`, and nothing written, for any other
    /// declaration.
    fn field(&self, out: &mut String, subject: &Subject, tree: &Tree, names: &Names) -> bool {
        let field = subject
            .constructor
            .filter(|_| subject.kind == Kind::Def && subject.tag != Some("instance"))
            .and_then(|c| structure::projection(subject.name, tree, c));
        let Some(Projection { field, at, ty }) = field else {
            return false;
        };
        let owner = &tree.binders[at];
        let of = match (&owner.name, owner.info) {
            (Some(x), Info::Explicit) => Owner::Argument(x),
            _ => Owner::Implied(&owner.ty),
        };
        let result = subject
            .stmt
            .and_then(|s| signature::parse(s, tree)?.applied(tree, at + 1));
        // A signature can name the arguments of the field: `Box.color (self : Box) (x : α) : ℕ`.
        let sort = result_sort(tree, at + 1, result.as_deref().or(ty));
        let binders = &tree.binders[..=at];
        let term = explicit_application(subject.name, binders);
        let object = Object::Field {
            name: field,
            of,
            sort,
        };
        self.telescope(out, binders, names);
        self.sentence(out, Text::line(self.words.object(&term, &object)));
        true
    }

    /// A declaration known by its type, and by its value when the tree has one. `true` when the
    /// value is written.
    fn object(&self, out: &mut String, subject: &Subject, tree: &Tree, names: &Names) -> bool {
        let header = subject.stmt.and_then(|s| signature::parse(s, tree));
        let content = Names::of_content(tree);
        if let Some(value) = value(tree, &content) {
            let count = tree.binders.len();
            let result = header.and_then(|h| h.applied(tree, count));
            let object = object(subject, tree, count, result.as_deref());
            let term = application(subject.name, &tree.binders, result.as_deref());
            self.telescope(out, &tree.binders, names);
            let sentence = self.words.value(&term, &object, &hide_proofs(value));
            self.sentence(out, Text::line(sentence));
            self.unseen(out, unseen(&tree.binders, &content));
            return true;
        }
        // The type of the result is stated for the arguments of the signature only:
        // `def f : ℕ → ℕ` is a function, although its tree has one argument.
        let arguments = header.as_ref().map_or(tree.binders.len(), |h| h.arguments);
        let result = header.map(|h| h.result);
        let object = object(subject, tree, arguments, result.as_deref());
        let binders = &tree.binders[..arguments];
        let term = explicit_application(subject.name, binders);
        self.telescope(out, binders, names);
        self.sentence(out, Text::line(self.words.object(&term, &object)));
        false
    }

    fn telescope(&self, out: &mut String, binders: &[Binder], names: &Names) {
        for paragraph in telescope::plan(binders, names) {
            match paragraph {
                Paragraph::Variables(groups) => {
                    for group in &groups {
                        self.sentence(out, Text::line(self.words.declare(group)));
                    }
                }
                Paragraph::Structures { data, properties } => {
                    self.sentence(out, Text::line(self.words.structures(&data, &properties)));
                }
                Paragraph::Hypotheses(clauses) => {
                    let items = clauses.iter().map(|c| self.item(c)).collect();
                    let head = self.words.suppose().to_owned();
                    self.sentence(out, Text { head, items });
                }
            }
        }
    }

    fn proved(&self, subject: &Subject, tree: &Tree, concl: &Node) -> Text {
        if let Some(printed) = lone_name(tree) {
            let name = fragment(subject.proves.unwrap_or(printed));
            // An axiom is accepted, nothing shows that it holds.
            return Text::line(match subject.kind {
                Kind::Axiom => name,
                _ => self.words.holds(&name),
            });
        }
        let formula = subject
            .stmt
            .filter(|_| phrase::loses_an_equivalence(concl))
            .and_then(|s| signature::parse(s, tree)?.applied(tree, tree.binders.len()));
        let formula = formula.map(Node::Atom);
        self.conclusion(formula.as_ref().unwrap_or(concl), tree.binders.is_empty())
    }

    fn conclusion(&self, concl: &Node, alone: bool) -> Text {
        let phrase = Phrase::new(concl);
        let then = self.words.then();
        if alone {
            let mut text = self.statement(&phrase);
            text.head = capitalized(&text.head);
            return text;
        }
        if matches!(phrase, Phrase::Atom("False")) {
            return Text::line(format!("{then} {}", self.words.contradiction()));
        }
        if let Some(items) = self.long_conjunction(&phrase) {
            return Text {
                head: then.to_owned(),
                items,
            };
        }
        self.statement(&phrase).prefixed(&format!("{then} "))
    }

    fn meaning(&self, term: &str, body: &Node) -> Text {
        let phrase = Phrase::new(body);
        let means = format!("{term} {}", self.words.means());
        if let Some(items) = self.long_conjunction(&phrase) {
            return Text { head: means, items };
        }
        self.statement(&phrase)
            .prefixed(&format!("{means}{} ", self.words.colon()))
    }

    /// Writes the lines of a top-level sentence, final punctuation included.
    fn sentence(&self, out: &mut String, text: Text) {
        let end = if text.items.is_empty() { "." } else { "" };
        self.lines(out, &text, 0, "", end);
    }

    fn lines(&self, out: &mut String, text: &Text, depth: usize, bullet: &str, end: &str) {
        out.push_str(&"  ".repeat(depth.saturating_sub(1)));
        out.push_str(bullet);
        out.push_str(&text.head);
        out.push_str(if text.items.is_empty() {
            end
        } else {
            self.words.colon()
        });
        out.push('\n');
        for item in &text.items {
            self.lines(out, item, depth + 1, "- ", "");
        }
    }
}

fn capitalized(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn uncapitalized(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// `name x y`: the declaration applied to its explicit arguments, as a fragment.
fn explicit_application(name: &str, binders: &[Binder]) -> String {
    let explicit = binders.iter().filter(|b| b.info == Info::Explicit);
    let arguments = explicit.map(|b| b.name.as_deref().unwrap_or("_"));
    let words: Vec<&str> = std::iter::once(name).chain(arguments).collect();
    fragment(&words.join(" "))
}

/// `name (n := n) x`: same, for a sentence that explains the declaration. An implicit argument is
/// written when nothing else in the sentence settles it, neither another argument nor `result`, the
/// type of the term. Otherwise two propositions would have one text. The body does not always show
/// that it depends on the argument: Lean can hide it there too. A type stays out: the formulas tell
/// it.
fn application(name: &str, binders: &[Binder], result: Option<&str>) -> String {
    // Names in `result` and in the types of the arguments that are written or settled. A type
    // mentions earlier arguments only: one pass from the last to the first is enough.
    let mut settled: HashSet<&str> = result.into_iter().flat_map(identifiers).collect();
    let mut arguments = Vec::new();
    for binder in binders.iter().rev() {
        let name = binder.name.as_deref();
        match (binder.info, name) {
            (Info::Explicit, _) => arguments.push(name.unwrap_or("_").to_owned()),
            (Info::Implicit | Info::Strict, Some(n)) if settled.contains(n) => {}
            (Info::Implicit | Info::Strict, Some(n))
                if matches!(binder.class, Class::Obj | Class::Fn) =>
            {
                arguments.push(format!("({n} := {n})"));
            }
            _ => continue,
        }
        settled.extend(identifiers(&binder.ty));
    }
    arguments.push(name.to_owned());
    arguments.reverse();
    fragment(&arguments.join(" "))
}

/// Value of the declaration applied to all the arguments of its tree. `None` when the tree does not
/// settle it:
/// - an argument does not appear, or has no name: see [`unseen`]. A structure is no obstacle: Lean
///   prints the operations without it, and a sentence says so;
/// - `self.2`, body of a projection: a number is not an explanation;
/// - `inferInstance`: Lean found the value, the text does not tell which;
/// - `x✝`, `__src`, `f._aux_1`: names that the author did not write. The reader cannot open them.
fn value<'a>(tree: &'a Tree, content: &Names) -> Option<&'a str> {
    let value = tree.value.as_deref()?;
    let projection = structure::numbered_field(tree)
        .is_some_and(|(at, _)| tree.binders[at].name.as_deref() == Some("self"));
    let explained = !value.starts_with("inferInstance")
        && !value.contains('✝')
        && !identifiers(value).any(|w| w.starts_with("__") || w.starts_with("_aux_"));
    let whole = unseen(&tree.binders, content).all(|b| b.class == Class::Inst);
    (!projection && explained && whole).then_some(value)
}

/// Explicit arguments that the printed definition does not mention: not used, or used only inside
/// a part that Lean does not print. A proof is not counted, no formula shows it.
fn unseen<'a>(binders: &'a [Binder], content: &Names) -> impl Iterator<Item = &'a Binder> {
    binders.iter().filter(move |b| {
        b.info == Info::Explicit
            && b.class != Class::Prop
            && b.name.as_deref().is_none_or(|n| !content.shows(n))
    })
}

/// Type of the declaration applied to `count` arguments, `printed` in the signature. `num` of the
/// tree is about all the arguments: `f : ℕ → ℕ` alone is not a number.
fn result_sort<'a>(tree: &Tree, count: usize, printed: Option<&'a str>) -> Option<Sort<'a>> {
    let num = tree.num.filter(|_| count == tree.binders.len());
    num.and_then(Sort::of_number)
        .or_else(|| printed.map(Sort::of_type))
}

fn object<'a>(
    subject: &Subject<'a>,
    tree: &Tree,
    count: usize,
    result: Option<&'a str>,
) -> Object<'a> {
    let sort = result_sort(tree, count, result);
    match subject.kind {
        Kind::Inductive => Object::Inductive {
            fields: matches!(subject.tag, Some("structure" | "class")),
            cases: subject.cases,
            // `Eq : α → α → Prop` is a relation, neither a type nor a proposition.
            proposition: sort.and_then(|s| match s {
                Sort::Prop => Some(true),
                Sort::Type => Some(false),
                _ => None,
            }),
        },
        Kind::Def if subject.tag == Some("instance") && result.is_some() => {
            Object::Instance(result.unwrap_or_default())
        }
        _ => sort.map_or(Object::Unknown, Object::Term),
    }
}
