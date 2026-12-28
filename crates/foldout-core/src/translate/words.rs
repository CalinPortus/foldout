//! Vocabulary shared by the two languages.

use crate::tree::{Binder, Class, Filter, Num};

/// What the reader is told about a type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort<'a> {
    Nat,
    Int,
    Rat,
    Real,
    Complex,
    Prop,
    /// The variable is itself a type. The universe is not shown.
    Type,
    Fn(&'a str),
    /// Structure provided by a type class.
    Inst(&'a str),
    Obj(&'a str),
}

impl<'a> Sort<'a> {
    /// The only origin of the nouns of numbers: `ℝ` or `Real` in a text can be a type of the proof.
    pub fn of_number(num: Num) -> Option<Sort<'a>> {
        Some(match num {
            Num::Nat => Sort::Nat,
            Num::Int => Sort::Int,
            Num::Rat => Sort::Rat,
            Num::Real => Sort::Real,
            Num::Complex => Sort::Complex,
            Num::Other => return None,
        })
    }

    pub fn of_type(ty: &'a str) -> Sort<'a> {
        match ty {
            "Prop" => Sort::Prop,
            _ if is_universe(ty) => Sort::Type,
            _ => Sort::Obj(ty),
        }
    }

    pub fn of_binder(binder: &'a Binder) -> Sort<'a> {
        let ty = binder.ty.as_str();
        match binder.class {
            Class::Inst => Sort::Inst(ty),
            Class::Fn => Sort::Fn(ty),
            // A hypothesis used as an object: `∃! h : p, q`.
            Class::Prop => Sort::Obj(ty),
            Class::Sort | Class::Obj => {
                let number = binder.num.and_then(Sort::of_number);
                number.unwrap_or_else(|| Sort::of_type(ty))
            }
        }
    }

    pub fn is_number(self) -> bool {
        matches!(
            self,
            Sort::Nat | Sort::Int | Sort::Rat | Sort::Real | Sort::Complex
        )
    }

    /// The type names no variable: the declaration can move above the lines before it.
    pub fn is_closed(self) -> bool {
        !matches!(self, Sort::Fn(_) | Sort::Inst(_) | Sort::Obj(_))
    }

    /// Printed type, when the reader sees it.
    pub fn printed(self) -> Option<&'a str> {
        match self {
            Sort::Fn(ty) | Sort::Inst(ty) | Sort::Obj(ty) => Some(ty),
            _ => None,
        }
    }
}

/// `Type`, `Type u`, `Type (max u v)`, `Type*`, `Sort u`.
fn is_universe(ty: &str) -> bool {
    let Some(rest) = ty.strip_prefix("Type").or_else(|| ty.strip_prefix("Sort")) else {
        return false;
    };
    let rest = rest.trim();
    let level = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '\'' | '.' | '✝' | '+' | ' '))
    };
    match rest.strip_prefix('(').and_then(|r| r.strip_suffix(')')) {
        Some(inner) => level(&inner.replace(['(', ')'], "")),
        None => {
            rest.is_empty()
                || rest == "*"
                || (ty.as_bytes()[4] == b' ' && !rest.contains(' ') && level(rest))
        }
    }
}

/// Consecutive variables declared together.
#[derive(Debug, Clone, PartialEq)]
pub struct Group<'a> {
    pub sort: Sort<'a>,
    /// All named, or all anonymous.
    pub names: Vec<Option<&'a str>>,
    /// Condition that replaces the bare name: `x ∈ S`, `x > 0`. One name only.
    pub bound: Option<Bound<'a>>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bound<'a> {
    pub atom: &'a str,
    /// `x ∈ S`, with a set known by its name: the reader can find the type of `x` there.
    pub membership: bool,
}

impl<'a> Group<'a> {
    /// Groups neighbours of the same type. The universe of a `Type` is not shown: it does not
    /// separate them.
    pub fn collect(binders: impl IntoIterator<Item = &'a Binder>) -> Vec<Group<'a>> {
        let mut groups: Vec<Group<'a>> = Vec::new();
        let mut last = "";
        for binder in binders {
            let sort = Sort::of_binder(binder);
            let name = binder.name.as_deref();
            let same_type = std::mem::replace(&mut last, &binder.ty) == binder.ty;
            match groups.last_mut() {
                Some(g)
                    if g.sort == sort
                        && (same_type || sort == Sort::Type)
                        && g.names[0].is_some() == name.is_some()
                        && !matches!(sort, Sort::Inst(_)) =>
                {
                    g.names.push(name);
                }
                _ => groups.push(Group {
                    sort,
                    names: vec![name],
                    bound: None,
                }),
            }
        }
        groups
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    /// `(a, b, c)`, one part per variable of the groups.
    pub fn tuple(groups: &[Group]) -> String {
        let names = groups.iter().flat_map(|g| &g.names);
        let names: Vec<&str> = names.map(|n| n.unwrap_or("_")).collect();
        fragment(&format!("({})", names.join(", ")))
    }

    /// The groups hold numbers of one kind.
    pub fn same_number(groups: &[Group<'a>]) -> Option<Sort<'a>> {
        let sort = groups.first()?.sort;
        (sort.is_number() && groups.iter().all(|g| g.sort == sort)).then_some(sort)
    }

    /// Fragments of the names, empty for anonymous variables.
    pub fn labels(&self) -> Vec<String> {
        self.names.iter().flatten().map(|n| fragment(n)).collect()
    }
}

/// The last two have one variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quantifier<'a> {
    All,
    Exists,
    Unique,
    /// Every one that is large enough, all but finitely many, and so on.
    Almost(&'a Filter),
    /// One beyond every bound: arbitrarily large numbers.
    ArbitrarilyLarge,
}

impl Quantifier<'_> {
    /// "for every", with a comma after it. The others say that something exists, "such that".
    pub fn is_universal(self) -> bool {
        match self {
            Quantifier::All | Quantifier::Almost(_) => true,
            Quantifier::Exists | Quantifier::Unique | Quantifier::ArbitrarilyLarge => false,
        }
    }

    /// The words have a comma inside: "beyond any given bound, there exists `x` such that".
    pub fn has_comma(self) -> bool {
        self.is_universal() || self == Quantifier::ArbitrarilyLarge
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Junction {
    And,
    Or,
}

/// First line of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heading {
    AllTrue,
    OneTrue,
    Equivalent,
    False,
    Implication,
}

/// A declaration that is not a statement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Object<'a> {
    Inductive {
        /// Structure or class: described by its fields. Otherwise by its constructors.
        fields: bool,
        /// All the constructors. Empty when they are not known.
        cases: &'a [&'a str],
        proposition: Option<bool>,
    },
    Instance(&'a str),
    /// Type of the value.
    Term(Sort<'a>),
    /// Projection of a structure: field, structure, type of the field.
    Field {
        name: &'a str,
        of: Owner<'a>,
        sort: Option<Sort<'a>>,
    },
    Unknown,
}

/// Structure that a projection reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Owner<'a> {
    /// Name of the argument.
    Argument(&'a str),
    /// Type of the argument, when Lean finds it alone.
    Implied(&'a str),
}

/// Words of one language. `dependent`: the clause follows "tel que", French changes the mood.
pub trait Words {
    fn colon(&self) -> &'static str;
    fn suppose(&self) -> &'static str;
    fn then(&self) -> &'static str;
    fn means(&self) -> &'static str;
    fn axiom(&self) -> &'static str;
    fn contradiction(&self) -> &'static str;
    fn hypothesis(&self) -> &'static str;
    fn conclusion(&self) -> &'static str;
    fn heading(&self, heading: Heading, dependent: bool) -> &'static str;

    /// Without the final full stop, like every other method.
    fn declare(&self, group: &Group) -> String;
    fn structures(&self, data: &[String], properties: &[String]) -> String;
    /// "pour tout …", "il existe … tel que".
    fn quantifier(&self, quantifier: Quantifier, groups: &[Group]) -> String;
    /// "il n'y a qu'un nombre fini de … tels que", or "il y a une infinité de …". `groups`: the
    /// variable, or the parts of a tuple.
    fn amount(&self, finite: bool, groups: &[Group], dependent: bool) -> String;
    /// Joins `lead`, which ends with "that", to a clause.
    fn that(&self, lead: &str, clause: &str) -> String;
    fn not(&self, clause: &str, dependent: bool) -> String;
    fn if_then(&self, hypotheses: &str, conclusion: &str) -> String;
    fn iff(&self, left: &str, right: &str) -> String;
    fn join(&self, items: &[String], junction: Junction) -> String;
    /// `term` is already a fragment, here and below.
    fn object(&self, term: &str, object: &Object) -> String;
    /// A definition by a formula. `object`: what the type says.
    fn value(&self, term: &str, object: &Object, value: &str) -> String;
    /// "T est l'ensemble des … tels que".
    fn set(&self, term: &str, member: &Group) -> String;
    /// Lean prints neither implicit arguments nor instances: the formula can depend on `names`
    /// without showing it. True in every case, says nothing of the reason.
    fn unseen(&self, names: &[String]) -> String;
    /// Each of `formulas` is in the reading several times, for terms that differ. The terms can still
    /// be equal, as in `↑↑x = ↑↑x`: the sentence says that the meaning may change, not that it does.
    fn alike(&self, formulas: &[String]) -> String;
    /// - `argument`: `None` when its name would be taken for a variable of the reading.
    /// - `values`: at least one.
    /// - `once`: the function is written in one place only. Otherwise other places can have a value
    ///   that is not known here.
    fn hidden(
        &self,
        function: &str,
        argument: Option<&str>,
        values: &[String],
        once: bool,
    ) -> String;
    /// The hidden argument is `variable`, a variable of the reading. `once`: as above.
    fn hidden_variable(&self, function: &str, variable: &str, once: bool) -> String;
    /// `count` arguments that [`Words::hidden`] does not name.
    fn more_hidden(&self, count: usize) -> String;
    /// A formula written after the variable `name` depends on it. True wherever it stands: other
    /// statements can be written after the variable too, and some can show it.
    fn unshown(&self, name: &str) -> String;
    /// Words of the readings that the next three explain.
    fn large_enough(&self) -> &'static str;
    fn close_enough(&self) -> &'static str;
    fn by_measure(&self) -> &'static str;
    fn by_filter(&self) -> &'static str;
    /// Explains "large enough", "close enough", or both. "Before" and "after" are said of the variable:
    /// the note is the last line of the reading, and `n` comes before "assez grand".
    fn enough(&self, large: bool, close: bool) -> &'static str;
    fn measure(&self) -> &'static str;
    fn filter(&self) -> &'static str;
    /// Subtraction of natural numbers, on an example.
    fn subtraction(&self) -> &'static str;
    /// Division of whole numbers, on an example.
    fn division(&self) -> &'static str;
    /// One of these two sentences, about a formula that the reading does not hold.
    fn in_lean_definition(&self, sentence: &str) -> String;
    /// A statement known by its name, without any variable.
    fn holds(&self, name: &str) -> String;
    /// A theorem that the definition of a structure requires.
    fn condition(&self, field: &str, structure: &str) -> String;
    /// `proposition`: true for every value of its arguments.
    fn no_field(&self, term: &str, proposition: bool) -> String;
    /// "Un T est la donnée de", before the list of the data. `class`: carried by its parameters.
    fn structure(&self, term: &str, class: bool) -> String;
    /// Before the list of the properties of these data.
    fn satisfying(&self) -> &'static str;
    /// One variable in that list: "un réel `x`".
    fn data(&self, group: &Group) -> String;
}

/// Lean text between backticks, on one line.
/// The markup has no escape: a backtick in the text becomes `‘`.
pub fn fragment(lean: &str) -> String {
    format!("`{}`", one_line(lean).replace('`', "‘"))
}

/// Joins the lines. The spaces inside a line stay: `"a  b"` is not `"a b"`.
pub fn one_line(lean: &str) -> String {
    let lines = lean.lines().map(str::trim).filter(|l| !l.is_empty());
    lines.collect::<Vec<_>>().join(" ")
}

/// `a, b and c`.
pub fn enumerate(items: &[String], last: &str) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., end] => format!("{} {last} {end}", init.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn universes() {
        for ty in [
            "Type",
            "Type u",
            "Type u_1",
            "Type*",
            "Type (max u v)",
            "Type (u + 1)",
            "Sort u",
            "Sort (max 1 u)",
            "Type 1",
        ] {
            assert_eq!(Sort::of_type(ty), Sort::Type, "{ty}");
        }
        for ty in [
            "TypeVec 3",
            "Type → Type",
            "Sorted",
            "Type u → Prop",
            "Type u × Type v",
            "Type u v",
        ] {
            assert_eq!(Sort::of_type(ty), Sort::Obj(ty), "{ty}");
        }
    }

    #[test]
    fn fragments() {
        assert_eq!(fragment("a\n    b"), "`a b`");
        assert_eq!(fragment("name `x`"), "`name ‘x‘`");
        assert_eq!(fragment(r#""a  b".length = 4"#), r#"`"a  b".length = 4`"#);
    }
}
