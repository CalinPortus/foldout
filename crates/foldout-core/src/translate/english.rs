//! English words.

use super::words::{
    Group, Heading, Junction, Object, Owner, Quantifier, Sort, Words, enumerate, fragment,
};
use crate::tree::{Filter, Side};

pub struct English;

struct Noun {
    article: &'static str,
    one: &'static str,
    many: &'static str,
}

/// `None` for an object with no noun: "`x` of type `T`".
fn noun(sort: Sort) -> Option<Noun> {
    let (article, one, many) = match sort {
        Sort::Nat => ("a", "natural number", "natural numbers"),
        Sort::Int => ("an", "integer", "integers"),
        Sort::Rat => ("a", "rational number", "rational numbers"),
        Sort::Real => ("a", "real number", "real numbers"),
        Sort::Complex => ("a", "complex number", "complex numbers"),
        Sort::Prop => ("a", "proposition", "propositions"),
        Sort::Type => ("a", "type", "types"),
        Sort::Fn(_) => ("a", "function", "functions"),
        Sort::Inst(_) => ("a", "structure", "structures"),
        Sort::Obj(_) => return None,
    };
    Some(Noun { article, one, many })
}

fn number(n: usize) -> String {
    const WORDS: [&str; 9] = [
        "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    ];
    n.checked_sub(2)
        .and_then(|i| WORDS.get(i))
        .map_or_else(|| n.to_string(), |w| (*w).to_owned())
}

/// ` of type `T`` when the noun does not give the type.
fn of_type(sort: Sort) -> String {
    sort.printed()
        .map(|ty| format!(" of type {}", fragment(ty)))
        .unwrap_or_default()
}

/// "a real number", "of type `T`".
fn described(sort: Sort) -> String {
    match noun(sort) {
        Some(n) => format!("{} {}{}", n.article, n.one, of_type(sort)),
        None => of_type(sort).trim_start().to_owned(),
    }
}

/// The variables of a quantifier, noun included, without determiner: "real number `x`", "`x : T`".
fn variables(group: &Group) -> String {
    let noun = noun(group.sort);
    let word = noun.map(|n| if group.count() == 1 { n.one } else { n.many });
    named(group, word, "object")
}

/// `word`: noun of the variables. `object`: noun of an anonymous variable that has none.
fn named(group: &Group, word: Option<&str>, object: &str) -> String {
    let sort = group.sort;
    let count = group.count();
    let labels = group.labels();
    let lead = word.map(|w| format!("{w} ")).unwrap_or_default();
    if labels.is_empty() {
        return match sort {
            Sort::Inst(ty) => format!("{} {}", word.unwrap_or("structure"), fragment(ty)),
            _ => format!("{}{}", word.unwrap_or(object), of_type(sort)),
        };
    }
    if count > 1 {
        return format!("{lead}{}{}", enumerate(&labels, "and"), of_type(sort));
    }
    let name = group.names[0].unwrap_or_default();
    let typed = match sort.printed() {
        Some(ty) => fragment(&format!("{name} : {ty}")),
        None => labels[0].clone(),
    };
    match group.bound {
        None => format!("{lead}{typed}"),
        Some(b) if b.membership || sort.printed().is_none() => {
            format!("{lead}{}", fragment(b.atom))
        }
        Some(b) => format!("{lead}{typed} satisfying {}", fragment(b.atom)),
    }
}

/// "a natural number", "natural numbers". Empty for an object with no noun.
fn counted(group: &Group) -> String {
    match (noun(group.sort), group.count()) {
        (Some(n), 1) => format!(" {} {}", n.article, n.one),
        (Some(n), _) => format!(" {}", n.many),
        (None, _) => String::new(),
    }
}

/// "`x` and `y` real numbers", "`s` of type `T`".
fn presented(group: &Group) -> String {
    let labels: Vec<String> = group
        .names
        .iter()
        .map(|n| fragment(n.unwrap_or("_")))
        .collect();
    let what = counted(group);
    format!("{}{what}{}", enumerate(&labels, "and"), of_type(group.sort))
}

/// The elements of a set: "natural numbers `n`", "triples of real numbers `(x, y, z)`",
/// "values of `(n, x)`, with `n` a natural number and `x` a real number,".
fn elements(groups: &[Group]) -> String {
    if let [group] = groups
        && group.count() == 1
    {
        return named(group, noun(group.sort).map(|n| n.many), "objects");
    }
    let tuple = Group::tuple(groups);
    let parts: usize = groups.iter().map(Group::count).sum();
    let word = match parts {
        2 => Some("pairs"),
        3 => Some("triples"),
        _ => None,
    };
    let number = Group::same_number(groups).and_then(noun);
    if let (Some(word), Some(number)) = (word, number) {
        return format!("{word} of {} {tuple}", number.many);
    }
    let each: Vec<String> = groups.iter().map(presented).collect();
    let each = enumerate(&each, "and");
    format!("values of {tuple}, with {each},")
}

/// "every real number `x`", "all `x` and `y` of type `T` and every function `f : U`". `what`: said of
/// the variables, before their noun.
fn every(groups: &[Group], what: &str) -> String {
    let piece = |group: &Group| {
        let determiner = if group.count() == 1 { "every" } else { "all" };
        format!("{determiner} {what}{}", variables(group))
    };
    let pieces: Vec<String> = groups.iter().map(piece).collect();
    enumerate(&pieces, "and")
}

/// "for every large enough real number `x`", without the comma that follows.
fn almost(filter: &Filter, groups: &[Group]) -> String {
    let every = |what: &str| every(groups, what);
    match filter {
        Filter::Top => format!("for {}", every(&format!("{LARGE} "))),
        Filter::Cofinite => format!("for {} except possibly finitely many", every("")),
        Filter::Near(point, side) => {
            let point = fragment(point);
            let which = match side {
                Side::Around => String::new(),
                Side::Within(set) => format!("that is in {} and ", fragment(set)),
                Side::Above => format!("strictly greater than {point} and "),
                Side::Below => format!("strictly less than {point} and "),
                Side::Except => format!("different from {point} and "),
            };
            format!("for {} {which}{CLOSE} to {point}", every(""))
        }
        Filter::Measure(measure) => {
            let measure = fragment(measure);
            format!("for almost {}, {BY_MEASURE} {measure}", every(""))
        }
        Filter::Other(filter) => {
            format!("for almost {}, {BY_FILTER} {}", every(""), fragment(filter))
        }
    }
}

const LARGE: &str = "large enough";
const CLOSE: &str = "close enough";
const BY_MEASURE: &str = "in the sense of the measure";
const BY_FILTER: &str = "in the sense of the filter";

impl Words for English {
    fn colon(&self) -> &'static str {
        ":"
    }
    fn suppose(&self) -> &'static str {
        "Suppose"
    }
    fn then(&self) -> &'static str {
        "Then"
    }
    fn means(&self) -> &'static str {
        "means"
    }
    fn axiom(&self) -> &'static str {
        "Axiom: accepted without proof"
    }
    fn contradiction(&self) -> &'static str {
        "we reach a contradiction (`False`)"
    }
    fn hypothesis(&self) -> &'static str {
        "hypothesis"
    }
    fn conclusion(&self) -> &'static str {
        "conclusion"
    }

    fn heading(&self, heading: Heading, _dependent: bool) -> &'static str {
        match heading {
            Heading::AllTrue => "all of the following statements are true",
            Heading::OneTrue => "at least one of the following statements is true",
            Heading::Equivalent => "the following two statements are equivalent",
            Heading::False => "the following statement is false",
            Heading::Implication => "the following implication is true",
        }
    }

    fn declare(&self, group: &Group) -> String {
        let count = group.count();
        let ty = of_type(group.sort);
        let noun = noun(group.sort);
        let labels = group.labels();
        if labels.is_empty() {
            let what = match (noun, count) {
                (Some(n), 1) => format!("{} {}", n.article, n.one),
                (Some(n), _) => format!("{} {}", number(count), n.many),
                (None, 1) => "an object".to_owned(),
                (None, _) => format!("{} objects", number(count)),
            };
            return format!("Let {what}{ty} be given");
        }
        format!("Let {} be{}{ty}", enumerate(&labels, "and"), counted(group))
    }

    fn structures(&self, data: &[String], properties: &[String]) -> String {
        let part = |items: &[String], one: &str, many: &str| match items.len() {
            0 => None,
            1 => Some(format!("{one} {}", items[0])),
            _ => Some(format!("{many} {}", enumerate(items, "and"))),
        };
        let data = part(data, "the structure", "the structures");
        let properties = part(properties, "the property", "the properties");
        let parts: Vec<String> = data.into_iter().chain(properties).collect();
        format!("Assume {}", parts.join(", together with "))
    }

    fn quantifier(&self, quantifier: Quantifier, groups: &[Group]) -> String {
        let unique = match quantifier {
            Quantifier::All => return format!("for {}", every(groups, "")),
            Quantifier::Almost(filter) => return almost(filter, groups),
            Quantifier::ArbitrarilyLarge => {
                let one = self.quantifier(Quantifier::Exists, groups);
                return format!("beyond any given bound, {one}");
            }
            Quantifier::Exists => false,
            Quantifier::Unique => true,
        };
        let pieces: Vec<String> = groups
            .iter()
            .map(|group| {
                let article = match noun(group.sort) {
                    Some(n) => format!("{} ", n.article),
                    None if group.names[0].is_none() => "an ".to_owned(),
                    None => String::new(),
                };
                let determiner = match (unique, group.count()) {
                    (true, _) => "a unique ",
                    (false, 1) => &article,
                    (false, _) => "",
                };
                format!("{determiner}{}", variables(group))
            })
            .collect();
        let pieces = enumerate(&pieces, "and");
        let plural = groups.iter().map(Group::count).sum::<usize>() > 1;
        format!(
            "there {} {pieces} such that",
            if plural { "exist" } else { "exists" }
        )
    }

    fn amount(&self, finite: bool, groups: &[Group], _dependent: bool) -> String {
        let many = if finite {
            "only finitely"
        } else {
            "infinitely"
        };
        format!("there are {many} many {} such that", elements(groups))
    }

    fn that(&self, lead: &str, clause: &str) -> String {
        format!("{lead} {clause}")
    }

    fn not(&self, clause: &str, _dependent: bool) -> String {
        format!("it is not true that {clause}")
    }

    fn if_then(&self, hypotheses: &str, conclusion: &str) -> String {
        format!("if {hypotheses}, then {conclusion}")
    }

    fn iff(&self, left: &str, right: &str) -> String {
        format!("{left} if and only if {right}")
    }

    fn join(&self, items: &[String], junction: Junction) -> String {
        match junction {
            Junction::And => enumerate(items, "and"),
            // Before or, a comma sounds like "and".
            Junction::Or => items.join(" or "),
        }
    }

    fn object(&self, term: &str, object: &Object) -> String {
        match *object {
            Object::Inductive {
                fields,
                cases,
                proposition,
            } => {
                let what = match proposition {
                    Some(true) => "a proposition defined",
                    Some(false) => "a type defined",
                    None => "defined",
                };
                let names: Vec<String> = cases.iter().map(|c| fragment(c)).collect();
                let by = match names.as_slice() {
                    _ if fields => "its fields".to_owned(),
                    [] => "its constructors".to_owned(),
                    [one] => format!("its constructor {one}"),
                    _ => format!("its constructors {}", enumerate(&names, "and")),
                };
                format!("{term} is {what} by {by}")
            }
            Object::Instance(ty) => format!("{term} provides the structure {}", fragment(ty)),
            Object::Term(sort) => match noun(sort) {
                Some(n) => format!("{term} is {} {}", n.article, n.one),
                None => format!("{term} is{}", of_type(sort)),
            },
            Object::Field { name, of, sort } => {
                let of = match of {
                    Owner::Argument(x) => fragment(x),
                    Owner::Implied(ty) => format!("the structure {}", fragment(ty)),
                };
                let sort = sort
                    .map(|s| format!(", {}", described(s)))
                    .unwrap_or_default();
                format!("{term} is the field {} of {of}{sort}", fragment(name))
            }
            Object::Unknown => format!("{term} is defined by its Lean code"),
        }
    }

    fn value(&self, term: &str, object: &Object, value: &str) -> String {
        let value = fragment(value);
        match *object {
            Object::Instance(ty) => {
                format!(
                    "{term} provides the structure {}, defined by {value}",
                    fragment(ty)
                )
            }
            Object::Term(sort) => match noun(sort) {
                Some(n) if sort.printed().is_none() => {
                    format!("{term} is the {} {value}", n.one)
                }
                _ => format!("{term},{}, equals {value}", of_type(sort)),
            },
            _ => format!("{term} equals {value}"),
        }
    }

    fn set(&self, term: &str, member: &Group) -> String {
        let noun = noun(member.sort);
        format!(
            "{term} is the set of all {} such that",
            named(member, noun.map(|n| n.many), "objects")
        )
    }

    fn structure(&self, term: &str, class: bool) -> String {
        let one = if class {
            "A structure"
        } else if term[1..].starts_with(['A', 'E', 'I', 'O']) {
            "An"
        } else {
            "A"
        };
        format!("{one} {term} consists of")
    }

    fn unseen(&self, names: &[String]) -> String {
        let verb = if names.len() > 1 { "do" } else { "does" };
        format!(
            "{} {verb} not appear in this definition as Lean prints it",
            enumerate(names, "and")
        )
    }

    fn alike(&self, formulas: &[String]) -> String {
        let verb = if formulas.len() > 1 {
            "appear"
        } else {
            "appears"
        };
        format!(
            "{} {verb} more than once, but Lean hides a difference: the meaning is not necessarily \
             the same everywhere",
            enumerate(formulas, "and")
        )
    }

    fn hidden(
        &self,
        function: &str,
        argument: Option<&str>,
        values: &[String],
        once: bool,
    ) -> String {
        let value = match values {
            [one] if once => format!("is {one} here"),
            [one] => format!("is {one} in at least one place"),
            _ => format!("is {} in different places", enumerate(values, "and")),
        };
        match argument {
            Some(name) => {
                format!("In {function}, Lean does not show the argument {name}, which {value}")
            }
            None => format!("In {function}, an argument that Lean does not show {value}"),
        }
    }

    fn hidden_variable(&self, function: &str, variable: &str, once: bool) -> String {
        let place = if once { "" } else { ", in at least one place" };
        format!("{function} also depends on {variable}, which Lean does not show{place}")
    }

    fn more_hidden(&self, count: usize) -> String {
        let others = match count {
            1 => "one more argument".to_owned(),
            _ => format!("{} more arguments", number(count)),
        };
        format!("Lean does not show {others} of this kind either")
    }

    fn unshown(&self, name: &str) -> String {
        format!(
            "At least one of the statements written after {name} also depends on {name}, which Lean \
             does not show there"
        )
    }

    fn large_enough(&self) -> &'static str {
        LARGE
    }
    fn close_enough(&self) -> &'static str {
        CLOSE
    }
    fn by_measure(&self) -> &'static str {
        BY_MEASURE
    }
    fn by_filter(&self) -> &'static str {
        BY_FILTER
    }

    fn enough(&self, large: bool, close: bool) -> &'static str {
        match (large, close) {
            (true, true) => {
                "Large enough: from some bound on. Close enough: in some zone around the point. \
                 The bound may depend on what is introduced before the variable. So may the zone, \
                 and on the point too. Neither depends on the variable, nor on what is introduced \
                 after it"
            }
            (false, true) => {
                "Close enough: in some zone around the point. This zone may depend on the point \
                 and on what is introduced before the variable, never on the variable or on what \
                 is introduced after it"
            }
            _ => {
                "Large enough: from some bound on. This bound may depend on what is introduced \
                 before the variable, never on the variable or on what is introduced after it"
            }
        }
    }

    fn measure(&self) -> &'static str {
        "In the sense of a measure: the exceptions form a set of measure zero, which can be infinite"
    }

    fn filter(&self) -> &'static str {
        "Filter: in Lean, what sets the meaning of \"almost every\". This meaning can be far from the \
         usual one"
    }

    fn subtraction(&self) -> &'static str {
        "Between natural numbers, subtraction stops at 0: `2 - 3` is `0`"
    }

    fn division(&self) -> &'static str {
        "Between whole numbers, division gives the whole quotient: `7 / 2` is `3`"
    }

    fn in_lean_definition(&self, sentence: &str) -> String {
        format!("In the Lean definition, {}", super::uncapitalized(sentence))
    }

    fn holds(&self, name: &str) -> String {
        format!("The statement {name} holds")
    }

    fn condition(&self, field: &str, structure: &str) -> String {
        format!("This is the condition {field}, required by the definition of {structure}")
    }

    fn no_field(&self, term: &str, proposition: bool) -> String {
        let always = if proposition {
            ": this property always holds"
        } else {
            ""
        };
        format!("{term} has no field{always}")
    }

    fn satisfying(&self) -> &'static str {
        "satisfying"
    }

    fn data(&self, group: &Group) -> String {
        let name = enumerate(&group.labels(), "and");
        match group.sort {
            Sort::Inst(ty) => format!("a structure {} ({name})", fragment(ty)),
            sort => match noun(sort) {
                Some(n) => format!("{} {} {name}{}", n.article, n.one, of_type(sort)),
                None => format!("{name}{}", of_type(sort)),
            },
        }
    }
}
