//! The reading says the same thing as the tree, and can be understood in one way only.
//!
//! 1. The output is parsed back with a grammar that has no precedence rule: every way to
//!    group the words is tried. All of them must give the meaning of the tree.
//! 2. Every formula, name and hypothesis appears exactly once, and no line uses a variable
//!    declared below it.
//! 3. Names are used twice, as the extractor does. At each mention, the reader sees one
//!    declaration with that name, the right one.

mod common;
use common::*;
use foldout_core::jsonl::Kind;
use foldout_core::translate::{Lang, Subject};
use foldout_core::tree::{Binder, Class, Filter, Info, Node, Set, Side, Tree};
use std::collections::{BTreeMap, BTreeSet};

// ---------------------------------------------------------------- meaning

/// Meaning up to: associativity of "and" and "or"; `A → B → C` = `A ∧ B → C`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Meaning {
    Atom(String),
    Named(String, Box<Meaning>),
    And(Vec<Meaning>),
    Or(Vec<Meaning>),
    Not(Box<Meaning>),
    Iff(Box<[Meaning; 2]>),
    If(Vec<Meaning>, Box<Meaning>),
    Quantified(Quantifier, String, Box<Meaning>),
    /// Formulas next to the variable, then the statement about it: [`Quantifier::Almost`].
    Along(Vec<String>, Box<Meaning>),
    /// Parentheses, or an item of a list. Limits the names introduced inside.
    /// Read in a text only, removed by [`plain`].
    Group(Box<Meaning>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Quantifier {
    All,
    Exists,
    Unique,
    /// "l'ensemble des"
    Set,
    Finite,
    Infinite,
    LargeEnough,
    /// "sauf peut-être un nombre fini"
    Cofinite,
    /// Always inside [`Meaning::Along`].
    Almost(FilterKind),
    /// "au-delà de n'importe quel seuil, il existe"
    ArbitrarilyLarge,
}

/// What the formulas of [`Meaning::Along`] are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum FilterKind {
    /// "assez proche de": the point.
    Near,
    /// "appartenant à … et assez proche de": the set, the point.
    Within,
    /// "strictement supérieur à … et assez proche de": the point, twice. Same for the next two.
    Above,
    Below,
    Except,
    /// "au sens de la mesure"
    Measure,
    /// "au sens du filtre"
    Filter,
}

impl Quantifier {
    fn is_universal(self) -> bool {
        use Quantifier::*;
        matches!(self, All | LargeEnough | Cofinite | Almost(_))
    }
}

/// The same meaning, without the grouping of the text.
fn plain(meaning: Meaning) -> Meaning {
    let list = |items: Vec<Meaning>| items.into_iter().map(plain);
    match meaning {
        Meaning::Atom(s) => Meaning::Atom(s),
        Meaning::Group(inner) => plain(*inner),
        Meaning::Named(n, inner) => Meaning::Named(n, Box::new(plain(*inner))),
        Meaning::And(items) => both(list(items)),
        Meaning::Or(items) => either(list(items)),
        Meaning::Not(inner) => Meaning::Not(Box::new(plain(*inner))),
        Meaning::Iff(sides) => Meaning::Iff(Box::new((*sides).map(plain))),
        Meaning::If(hypotheses, conclusion) => implies(both(list(hypotheses)), plain(*conclusion)),
        Meaning::Quantified(q, n, body) => Meaning::Quantified(q, n, Box::new(plain(*body))),
        Meaning::Along(filter, inner) => Meaning::Along(filter, Box::new(plain(*inner))),
    }
}

fn both(items: impl IntoIterator<Item = Meaning>) -> Meaning {
    let mut out = Vec::new();
    for item in items {
        match item {
            Meaning::And(inner) => out.extend(inner),
            other => out.push(other),
        }
    }
    if out.len() == 1 {
        out.remove(0)
    } else {
        Meaning::And(out)
    }
}

fn either(items: impl IntoIterator<Item = Meaning>) -> Meaning {
    let mut out = Vec::new();
    for item in items {
        match item {
            Meaning::Or(inner) => out.extend(inner),
            other => out.push(other),
        }
    }
    Meaning::Or(out)
}

fn implies(hypotheses: Meaning, conclusion: Meaning) -> Meaning {
    let mut all = match hypotheses {
        Meaning::And(items) => items,
        other => vec![other],
    };
    match conclusion {
        Meaning::If(more, conclusion) => {
            all.extend(more);
            Meaning::If(all, conclusion)
        }
        conclusion => Meaning::If(all, Box::new(conclusion)),
    }
}

fn named(name: Option<&str>, meaning: Meaning) -> Meaning {
    match name {
        Some(n) => Meaning::Named(n.to_owned(), Box::new(meaning)),
        None => meaning,
    }
}

fn negation(meaning: Meaning) -> Meaning {
    match meaning {
        // Definition of `Set.Infinite`.
        Meaning::Quantified(Quantifier::Finite, x, body) => {
            Meaning::Quantified(Quantifier::Infinite, x, body)
        }
        Meaning::Quantified(Quantifier::Infinite, x, body) => {
            Meaning::Quantified(Quantifier::Finite, x, body)
        }
        other => Meaning::Not(Box::new(other)),
    }
}

/// Kind of a filter that has formulas, and these formulas as the reader sees them.
fn formulas_of(filter: &Filter) -> Option<(FilterKind, Vec<String>)> {
    let kind = match filter {
        Filter::Top | Filter::Cofinite => return None,
        Filter::Near(_, Side::Around) => FilterKind::Near,
        Filter::Near(_, Side::Within(_)) => FilterKind::Within,
        Filter::Near(_, Side::Above) => FilterKind::Above,
        Filter::Near(_, Side::Below) => FilterKind::Below,
        Filter::Near(_, Side::Except) => FilterKind::Except,
        Filter::Measure(_) => FilterKind::Measure,
        Filter::Other(_) => FilterKind::Filter,
    };
    let times = match kind {
        FilterKind::Above | FilterKind::Below | FilterKind::Except => 2,
        _ => 1,
    };
    let texts = filter.texts().collect::<Vec<_>>().repeat(times);
    Some((kind, texts.into_iter().map(str::to_owned).collect()))
}

fn meaning(node: &Node) -> Meaning {
    let quantified = |q, binders: &[Binder], body: &Node| {
        binders
            .iter()
            .rev()
            .fold(meaning(body), |body, b| match (&b.p, q) {
                (Some(p), Quantifier::All) => implies(named(b.name.as_deref(), meaning(p)), body),
                (Some(p), _) => both([named(b.name.as_deref(), meaning(p)), body]),
                (None, _) => Meaning::Quantified(q, b.name.clone().unwrap(), Box::new(body)),
            })
    };
    match node {
        Node::Atom(s) => Meaning::Atom(s.clone()),
        Node::And(nodes) => both(nodes.iter().map(meaning)),
        Node::Or(nodes) => either(nodes.iter().map(meaning)),
        Node::Not(inner) => negation(meaning(inner)),
        Node::Iff(sides) => Meaning::Iff(Box::new([meaning(&sides[0]), meaning(&sides[1])])),
        Node::Imp(sides) => implies(meaning(&sides[0]), meaning(&sides[1])),
        Node::All(binders, body) => quantified(Quantifier::All, binders, body),
        Node::Ex(binders, body) => quantified(Quantifier::Exists, binders, body),
        Node::ExUnique(binders, body) => quantified(Quantifier::Unique, binders, body),
        Node::Finite(binders, body) => quantified(Quantifier::Finite, binders, body),
        Node::Infinite(binders, body) => quantified(Quantifier::Infinite, binders, body),
        Node::Eventually(filter, b, body) => {
            let one = |q| Meaning::Quantified(q, b.name.clone().unwrap(), Box::new(meaning(body)));
            match formulas_of(filter) {
                Some((kind, s)) => Meaning::Along(s, Box::new(one(Quantifier::Almost(kind)))),
                None if *filter == Filter::Top => one(Quantifier::LargeEnough),
                None => one(Quantifier::Cofinite),
            }
        }
        Node::Frequently(filter, b, body) => {
            let one = |q, body| Meaning::Quantified(q, b.name.clone().unwrap(), Box::new(body));
            match formulas_of(filter) {
                Some((kind, s)) => {
                    let never = one(Quantifier::Almost(kind), negation(meaning(body)));
                    negation(Meaning::Along(s, Box::new(never)))
                }
                None if *filter == Filter::Top => one(Quantifier::ArbitrarilyLarge, meaning(body)),
                None => one(Quantifier::Infinite, meaning(body)),
            }
        }
    }
}

// ---------------------------------------------------------------- reader

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Lean(String),
    Open,
    Close,
    Comma,
    And,
    Or,
    Iff,
    If,
    Then,
    Not,
    Quantifier(Quantifier),
    /// Words after the variable that change its quantifier.
    Tail(Tail),
    /// "au-delà de n'importe quel seuil"
    Beyond,
    That,
    Satisfying,
    /// Nouns and articles.
    Noise,
    /// First line of a list.
    Heading(Heading),
    /// A list, already understood.
    List(Meaning),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tail {
    /// Complete.
    Whole(Quantifier),
    /// "assez proche de"
    Close,
    /// "strictement supérieur à". "et" and [`Tail::Close`] come after the formula.
    Side(FilterKind),
    /// "au sens de", after a comma.
    Sense(FilterKind),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Heading {
    All,
    One,
    Equivalent,
    False,
    Implication,
}

/// Longer entries first when one is the start of another.
fn vocabulary(lang: Lang) -> Vec<(&'static str, Token)> {
    use self::Tail::{Close, Sense, Side, Whole};
    use Token::*;
    // The words after the variable tell the kind.
    let almost = self::Quantifier::Almost(FilterKind::Filter);
    match lang {
        Lang::Fr => vec![
            (
                "tous les énoncés suivants sont vrais",
                Heading(self::Heading::All),
            ),
            (
                "tous les énoncés suivants soient vrais",
                Heading(self::Heading::All),
            ),
            (
                "au moins un des énoncés suivants est vrai",
                Heading(self::Heading::One),
            ),
            (
                "au moins un des énoncés suivants soit vrai",
                Heading(self::Heading::One),
            ),
            (
                "les deux énoncés suivants sont équivalents",
                Heading(self::Heading::Equivalent),
            ),
            (
                "les deux énoncés suivants soient équivalents",
                Heading(self::Heading::Equivalent),
            ),
            ("l'énoncé suivant est faux", Heading(self::Heading::False)),
            ("l'énoncé suivant soit faux", Heading(self::Heading::False)),
            (
                "l'implication suivante est vraie",
                Heading(self::Heading::Implication),
            ),
            (
                "l'implication suivante soit vraie",
                Heading(self::Heading::Implication),
            ),
            ("si et seulement si", Iff),
            ("si", If),
            ("s'", If),
            ("alors", Then),
            ("il n'est pas vrai que", Not),
            ("il n'est pas vrai qu'", Not),
            ("il ne soit pas vrai que", Not),
            ("il ne soit pas vrai qu'", Not),
            ("il existe un unique", Quantifier(self::Quantifier::Unique)),
            ("il existe une unique", Quantifier(self::Quantifier::Unique)),
            ("il existe", Quantifier(self::Quantifier::Exists)),
            (
                "il n'y a qu'un nombre fini de",
                Quantifier(self::Quantifier::Finite),
            ),
            (
                "il n'y ait qu'un nombre fini de",
                Quantifier(self::Quantifier::Finite),
            ),
            (
                "il y a une infinité de",
                Quantifier(self::Quantifier::Infinite),
            ),
            (
                "il y ait une infinité de",
                Quantifier(self::Quantifier::Infinite),
            ),
            ("au-delà de n'importe quel seuil", Beyond),
            ("assez grande", Tail(Whole(self::Quantifier::LargeEnough))),
            ("assez grand", Tail(Whole(self::Quantifier::LargeEnough))),
            (
                "sauf peut-être un nombre fini",
                Tail(Whole(self::Quantifier::Cofinite)),
            ),
            ("assez proche de", Tail(Close)),
            ("appartenant à", Tail(Side(FilterKind::Within))),
            ("strictement supérieure à", Tail(Side(FilterKind::Above))),
            ("strictement supérieur à", Tail(Side(FilterKind::Above))),
            ("strictement inférieure à", Tail(Side(FilterKind::Below))),
            ("strictement inférieur à", Tail(Side(FilterKind::Below))),
            ("différente de", Tail(Side(FilterKind::Except))),
            ("différent de", Tail(Side(FilterKind::Except))),
            ("pour presque toute", Quantifier(almost)),
            ("pour presque tout", Quantifier(almost)),
            ("au sens de la mesure", Tail(Sense(FilterKind::Measure))),
            ("au sens du filtre", Tail(Sense(FilterKind::Filter))),
            ("pour toute", Quantifier(self::Quantifier::All)),
            ("pour tout", Quantifier(self::Quantifier::All)),
            ("est l'ensemble des", Quantifier(self::Quantifier::Set)),
            ("telle que", That),
            ("tel que", That),
            ("telle qu'", That),
            ("tel qu'", That),
            ("telles que", That),
            ("tels que", That),
            ("telles qu'", That),
            ("tels qu'", That),
            ("l'énoncé", Noise),
            ("est vrai", Noise),
            ("fonctions", Noise),
            ("réels", Noise),
            ("types", Noise),
            ("vérifiant", Satisfying),
            ("fonction", Noise),
            ("réel", Noise),
            ("type", Noise),
            ("une", Noise),
            ("un", Noise),
            ("et", And),
            ("ou", Or),
        ],
        Lang::En => vec![
            (
                "all of the following statements are true",
                Heading(self::Heading::All),
            ),
            (
                "at least one of the following statements is true",
                Heading(self::Heading::One),
            ),
            (
                "the following two statements are equivalent",
                Heading(self::Heading::Equivalent),
            ),
            (
                "the following statement is false",
                Heading(self::Heading::False),
            ),
            (
                "the following implication is true",
                Heading(self::Heading::Implication),
            ),
            ("if and only if", Iff),
            ("if", If),
            ("then", Then),
            ("it is not true that", Not),
            (
                "there exists a unique",
                Quantifier(self::Quantifier::Unique),
            ),
            ("there exists", Quantifier(self::Quantifier::Exists)),
            (
                "there are only finitely many",
                Quantifier(self::Quantifier::Finite),
            ),
            (
                "there are infinitely many",
                Quantifier(self::Quantifier::Infinite),
            ),
            ("for every", Quantifier(self::Quantifier::All)),
            (
                "for every large enough",
                Quantifier(self::Quantifier::LargeEnough),
            ),
            (
                "except possibly finitely many",
                Tail(Whole(self::Quantifier::Cofinite)),
            ),
            ("beyond any given bound", Beyond),
            ("close enough to", Tail(Close)),
            ("that is in", Tail(Side(FilterKind::Within))),
            ("strictly greater than", Tail(Side(FilterKind::Above))),
            ("strictly less than", Tail(Side(FilterKind::Below))),
            ("different from", Tail(Side(FilterKind::Except))),
            ("for almost every", Quantifier(almost)),
            (
                "in the sense of the measure",
                Tail(Sense(FilterKind::Measure)),
            ),
            (
                "in the sense of the filter",
                Tail(Sense(FilterKind::Filter)),
            ),
            ("is the set of all", Quantifier(self::Quantifier::Set)),
            ("such that", That),
            ("the statement", Noise),
            ("holds", Noise),
            ("functions", Noise),
            ("real numbers", Noise),
            ("types", Noise),
            ("satisfying", Satisfying),
            ("function", Noise),
            ("real number", Noise),
            ("type", Noise),
            ("a", Noise),
            ("and", And),
            ("or", Or),
        ],
    }
}

fn tokens(text: &str, lang: Lang) -> Vec<Token> {
    let vocabulary = vocabulary(lang);
    let mut rest = text;
    let mut out = Vec::new();
    while let Some(first) = rest.chars().next() {
        if let Some(lean) = rest.strip_prefix('`') {
            let end = lean.find('`').expect("unclosed fragment");
            out.push(Token::Lean(lean[..end].to_owned()));
            rest = &lean[end + 1..];
            continue;
        }
        let single = match first {
            ' ' => None,
            '(' => Some(Token::Open),
            ')' => Some(Token::Close),
            ',' => Some(Token::Comma),
            _ => {
                let (word, token) = vocabulary
                    .iter()
                    .filter(|(w, _)| rest.starts_with(w))
                    .max_by_key(|(w, _)| w.len())
                    .unwrap_or_else(|| panic!("unknown words: {rest}"));
                out.push(token.clone());
                rest = &rest[word.len()..];
                continue;
            }
        };
        out.extend(single);
        rest = &rest[first.len_utf8()..];
    }
    out.retain(|t| *t != Token::Noise);
    out
}

struct Reader {
    tokens: Vec<Token>,
    known: BTreeMap<(usize, usize), BTreeSet<Meaning>>,
}

impl Reader {
    /// Every meaning of the words `i..j`.
    fn all(&mut self, i: usize, j: usize) -> BTreeSet<Meaning> {
        if let Some(found) = self.known.get(&(i, j)) {
            return found.clone();
        }
        let mut out = BTreeSet::new();
        if i < j {
            self.collect(i, j, &mut out);
        }
        self.known.insert((i, j), out.clone());
        out
    }

    fn collect(&mut self, i: usize, j: usize, out: &mut BTreeSet<Meaning>) {
        let token = |s: &Self, k: usize| s.tokens[k].clone();
        if j - i == 1 {
            match token(self, i) {
                Token::Lean(s) => drop(out.insert(Meaning::Atom(s))),
                Token::List(m) => drop(out.insert(m)),
                _ => {}
            }
            return;
        }
        if self.closing(i) == Some(j - 1) {
            let inner = self.all(i + 1, j - 1).into_iter();
            out.extend(inner.map(|m| Meaning::Group(Box::new(m))));
        }
        // A name is about the formula, or the parentheses, just before it.
        if j - i > 3
            && (j - i == 4 || self.closing(i) == Some(j - 4))
            && let (Token::Open, Token::Lean(name), Token::Close) =
                (token(self, j - 3), token(self, j - 2), token(self, j - 1))
        {
            out.extend(
                self.all(i, j - 3)
                    .into_iter()
                    .map(|m| named(Some(&name), m)),
            );
        }
        for p in i + 1..j - 1 {
            match token(self, p) {
                word @ (Token::And | Token::Or) => {
                    let right = self.all(p + 1, j);
                    for left in self.enumeration(i, p) {
                        for last in &right {
                            let items = left.iter().chain([last]).cloned().collect();
                            out.insert(if word == Token::And {
                                Meaning::And(items)
                            } else {
                                Meaning::Or(items)
                            });
                        }
                    }
                }
                Token::Iff => {
                    for left in self.all(i, p) {
                        for right in self.all(p + 1, j) {
                            out.insert(Meaning::Iff(Box::new([left.clone(), right])));
                        }
                    }
                }
                Token::Comma
                    if token(self, i) == Token::If && token(self, p + 1) == Token::Then =>
                {
                    for left in self.all(i + 1, p) {
                        let left = match left {
                            Meaning::And(items) => items,
                            other => vec![other],
                        };
                        for right in self.all(p + 2, j) {
                            out.insert(Meaning::If(left.clone(), Box::new(right)));
                        }
                    }
                }
                _ => {}
            }
        }
        match token(self, i) {
            Token::Not => out.extend(
                self.all(i + 1, j)
                    .into_iter()
                    .map(|m| Meaning::Not(Box::new(m))),
            ),
            Token::Quantifier(q) => {
                let Token::Lean(variable) = token(self, i + 1) else {
                    panic!("no variable")
                };
                let (name, relation) = variable.split_once(' ').unwrap_or((&variable, ""));
                let mut bound = (!relation.is_empty() && !relation.starts_with(':'))
                    .then(|| Meaning::Atom(variable.clone()));
                let mut next = i + 2;
                if next + 1 < j && token(self, next) == Token::Satisfying {
                    let Token::Lean(atom) = token(self, next + 1) else {
                        panic!("no condition")
                    };
                    bound = Some(Meaning::Atom(atom));
                    next += 2;
                }
                let Some((q, formulas, next)) = self.tail(q, next, j) else {
                    return;
                };
                let link = if q.is_universal() {
                    Token::Comma
                } else {
                    Token::That
                };
                if next < j && token(self, next) == link {
                    for body in self.all(next + 1, j) {
                        let body = match bound.clone() {
                            None => body,
                            Some(bound) if q.is_universal() => {
                                Meaning::If(vec![bound], Box::new(body))
                            }
                            Some(bound) => Meaning::And(vec![bound, body]),
                        };
                        let one = Meaning::Quantified(q, name.to_owned(), Box::new(body));
                        out.insert(if formulas.is_empty() {
                            one
                        } else {
                            Meaning::Along(formulas.clone(), Box::new(one))
                        });
                    }
                }
            }
            // About the next quantifier alone. With more after it, the sentence has other readings
            // already.
            Token::Beyond => {
                let exists = Token::Quantifier(Quantifier::Exists);
                assert!(
                    token(self, i + 1) == Token::Comma && self.tokens.get(i + 2) == Some(&exists),
                    "nothing beyond the bound"
                );
                out.extend(self.all(i + 2, j).into_iter().filter_map(|m| match m {
                    Meaning::Quantified(Quantifier::Exists, name, body) => Some(
                        Meaning::Quantified(Quantifier::ArbitrarilyLarge, name, body),
                    ),
                    _ => None,
                }));
            }
            _ => {}
        }
    }

    /// What the words from `next` on say of the variable: its quantifier, the formulas, and where
    /// they end. `None` when the sentence is not finished.
    fn tail(
        &self,
        q: Quantifier,
        next: usize,
        j: usize,
    ) -> Option<(Quantifier, Vec<String>, usize)> {
        let at = |k: usize| self.tokens[..j].get(next + k);
        let lean = |k: usize| match at(k) {
            Some(Token::Lean(s)) => Some(s.clone()),
            _ => None,
        };
        let close = |k: usize| at(k) == Some(&Token::Tail(Tail::Close));
        let near = |kind| Quantifier::Almost(kind);
        let (q, formulas, length) = match (q, at(0)) {
            (Quantifier::All, Some(Token::Tail(tail))) => match *tail {
                Tail::Whole(q) => (q, vec![], 1),
                Tail::Close => (near(FilterKind::Near), vec![lean(1)?], 2),
                Tail::Side(kind) if at(2) == Some(&Token::And) && close(3) => {
                    (near(kind), vec![lean(1)?, lean(4)?], 5)
                }
                _ => return None,
            },
            (Quantifier::Almost(_), Some(Token::Comma)) => match at(1) {
                Some(Token::Tail(Tail::Sense(kind))) => (near(*kind), vec![lean(2)?], 3),
                _ => return None,
            },
            (Quantifier::Almost(_), _) | (_, Some(Token::Tail(_))) => return None,
            _ => (q, vec![], 0),
        };
        Some((q, formulas, next + length))
    }

    /// Position of the parenthesis that closes the one at `i`.
    fn closing(&self, i: usize) -> Option<usize> {
        let mut depth = 0;
        for (k, token) in self.tokens.iter().enumerate().skip(i) {
            match token {
                Token::Open => depth += 1,
                Token::Close => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return (k > i).then_some(k);
            }
        }
        None
    }

    /// `a, b, c` in every way.
    fn enumeration(&mut self, i: usize, j: usize) -> Vec<Vec<Meaning>> {
        let mut out: Vec<Vec<Meaning>> = self.all(i, j).into_iter().map(|m| vec![m]).collect();
        for p in i + 1..j {
            if self.tokens[p] == Token::Comma {
                let right = self.all(p + 1, j);
                for left in self.enumeration(i, p) {
                    out.extend(
                        right
                            .iter()
                            .map(|m| [left.clone(), vec![m.clone()]].concat()),
                    );
                }
            }
        }
        out
    }
}

struct Line<'a> {
    head: &'a str,
    items: Vec<Line<'a>>,
}

fn lines<'a>(rows: &mut std::iter::Peekable<std::str::Lines<'a>>, depth: usize) -> Vec<Line<'a>> {
    let mut out = Vec::new();
    while let Some(row) = rows.peek() {
        let indent = (row.len() - row.trim_start().len()) / 2;
        let level = if row.trim_start().starts_with("- ") {
            indent + 1
        } else {
            0
        };
        if level < depth {
            break;
        }
        assert_eq!(level, depth, "wrong indentation: {row}");
        let head = rows.next().unwrap().trim_start().trim_start_matches("- ");
        out.push(Line {
            head,
            items: lines(rows, depth + 1),
        });
    }
    out
}

/// Every meaning of a line and its list.
fn understand(line: &Line, lang: Lang) -> BTreeSet<Meaning> {
    let head = if line.items.is_empty() {
        line.head.trim_end_matches('.')
    } else {
        line.head
            .strip_suffix(':')
            .expect("no colon before a list")
            .trim_end()
    };
    let mut head = head.to_owned();
    if let Some(first) = head.get(..1) {
        head = first.to_lowercase() + &head[1..];
    }
    // `(h) statement`: name of a hypothesis inside a list.
    if let Some((label, rest)) = head
        .strip_prefix("(`")
        .and_then(|r| r.split_once("`) "))
        .filter(|(l, _)| !l.contains('`'))
    {
        let (label, rest) = (label.to_owned(), rest.to_owned());
        let rest = if line.items.is_empty() {
            rest
        } else {
            format!("{rest} :")
        };
        let inner = Line {
            head: &rest,
            items: line.items.iter().map(copy).collect(),
        };
        return understand(&inner, lang)
            .into_iter()
            .map(|m| named(Some(&label), Meaning::Group(Box::new(m))))
            .collect();
    }
    let mut tokens = tokens(&head, lang);
    if !line.items.is_empty() {
        let heading = match tokens.last() {
            Some(Token::Heading(h)) => {
                let h = *h;
                tokens.pop();
                h
            }
            // "Il n'est pas vrai que :" and a list would say "none of them".
            Some(Token::That) | None => Heading::All,
            _ => panic!("a list without an introduction: {}", line.head),
        };
        let one = |line: &Line| {
            let found = understand(line, lang);
            // "`A` ou `B` ou `C`" is read in two ways that mean the same.
            let meanings: BTreeSet<Meaning> = found.iter().cloned().map(plain).collect();
            assert_eq!(
                meanings.len(),
                1,
                "ambiguous item: {}\n{found:#?}",
                line.head
            );
            match found.into_iter().next().unwrap() {
                named @ Meaning::Named(..) => named,
                other => Meaning::Group(Box::new(other)),
            }
        };
        let list = if heading == Heading::Implication {
            let (hypothesis, conclusion) = match lang {
                Lang::Fr => ("hypothèse", "conclusion : "),
                Lang::En => ("hypothesis", "conclusion: "),
            };
            let mut hypotheses = Vec::new();
            let mut result = None;
            for item in &line.items {
                assert!(result.is_none(), "conclusion before a hypothesis");
                if let Some(rest) = item.head.strip_prefix(conclusion) {
                    result = Some(one(&Line {
                        head: rest,
                        items: item.items.iter().map(copy).collect(),
                    }));
                    continue;
                }
                let rest = item
                    .head
                    .strip_prefix(hypothesis)
                    .expect("neither hypothesis nor conclusion");
                let (label, rest) = rest.split_once(": ").unwrap();
                let label = label
                    .trim()
                    .strip_prefix("(`")
                    .and_then(|l| l.strip_suffix("`)"));
                let inner = one(&Line {
                    head: rest,
                    items: item.items.iter().map(copy).collect(),
                });
                hypotheses.push(named(label, inner));
            }
            Meaning::If(hypotheses, Box::new(result.expect("no conclusion")))
        } else {
            let mut items: Vec<Meaning> = line.items.iter().map(one).collect();
            match heading {
                Heading::All => Meaning::And(items),
                Heading::One => Meaning::Or(items),
                Heading::Equivalent => Meaning::Iff(Box::new(items.try_into().unwrap())),
                Heading::False => {
                    assert_eq!(items.len(), 1);
                    Meaning::Not(Box::new(items.remove(0)))
                }
                Heading::Implication => unreachable!(),
            }
        };
        tokens.push(Token::List(list));
    }
    let count = tokens.len();
    Reader {
        tokens,
        known: BTreeMap::new(),
    }
    .all(0, count)
}

fn copy<'a>(line: &Line<'a>) -> Line<'a> {
    Line {
        head: line.head,
        items: line.items.iter().map(copy).collect(),
    }
}

/// `line` has one meaning, `want`.
#[track_caller]
fn check_line(line: &Line, lang: Lang, want: &Meaning, text: &str) {
    let found: BTreeSet<Meaning> = understand(line, lang).into_iter().map(plain).collect();
    assert!(
        found.len() == 1 && found.contains(want),
        "{text}\n\n{} readings: {found:#?}\nexpected: {want:#?}",
        found.len()
    );
}

/// The line without its first words, which are not part of the statement.
#[track_caller]
fn after<'a>(line: &Line<'a>, start: &str) -> Line<'a> {
    let head = line.head.strip_prefix(start);
    Line {
        head: head
            .unwrap_or_else(|| panic!("`{start}` expected: {}", line.head))
            .trim_start(),
        ..copy(line)
    }
}

/// The statement alone, after "Alors", after "signifie" and in a set.
fn check_meaning(node: &Node) {
    let want = meaning(node);
    let definition = |body, set| Tree {
        body,
        set,
        ..Tree::default()
    };
    let binder = obj("member", "T");
    let condition = node.clone();
    let of_set = Meaning::Quantified(Quantifier::Set, "member".into(), Box::new(want.clone()));
    let cases = [
        (theorem([], node.clone()), ["", ""], &want),
        (
            theorem([obj("free", "ℝ")], node.clone()),
            ["Alors", "Then"],
            &want,
        ),
        (
            definition(Some(node.clone()), None),
            ["`t` signifie", "`t` means"],
            &want,
        ),
        (
            definition(None, Some(Set { binder, condition })),
            ["`t`", "`t`"],
            &of_set,
        ),
    ];
    for (tree, start, want) in &cases {
        for (lang, start) in Lang::ALL.into_iter().zip(start) {
            let text = read(common::named("t", Kind::Def), tree, lang);
            let text = without_notes(text, lang, &words_to_explain([node]));
            let mut parsed = lines(&mut text.lines().peekable(), 0);
            if !tree.binders.is_empty() {
                parsed.remove(0);
            }
            assert_eq!(parsed.len(), 1, "{text}");
            let mut line = after(&parsed[0], start);
            // "signifie : `A`", but "signifie :" before a list.
            let rest = line.head.trim_start_matches([':', ' ']);
            if !rest.is_empty() {
                line.head = rest;
            }
            check_line(&line, lang, want, &text);
        }
    }
}

/// The sentences that a reading of these nodes needs.
fn words_to_explain<'a>(nodes: impl IntoIterator<Item = &'a Node>) -> Vec<Note> {
    #[derive(Default)]
    struct Used {
        large: bool,
        close: bool,
        measure: bool,
        other: bool,
    }
    fn walk(node: &Node, used: &mut Used) {
        match node {
            Node::Atom(_) => {}
            Node::And(nodes) | Node::Or(nodes) => nodes.iter().for_each(|n| walk(n, used)),
            Node::Not(inner) => walk(inner, used),
            Node::Iff(s) | Node::Imp(s) => s.iter().for_each(|n| walk(n, used)),
            Node::All(b, body)
            | Node::Ex(b, body)
            | Node::ExUnique(b, body)
            | Node::Finite(b, body)
            | Node::Infinite(b, body) => {
                let inside = b.iter().filter_map(|b| b.p.as_ref()).chain([&**body]);
                inside.for_each(|n| walk(n, used));
            }
            Node::Eventually(filter, _, body) | Node::Frequently(filter, _, body) => {
                match filter {
                    Filter::Top => used.large |= matches!(node, Node::Eventually(..)),
                    Filter::Near(..) => used.close = true,
                    Filter::Measure(_) => used.measure = true,
                    Filter::Other(_) => used.other = true,
                    Filter::Cofinite => {}
                }
                walk(body, used);
            }
        }
    }
    let mut used = Used::default();
    for node in nodes {
        walk(node, &mut used);
    }
    let bounds = match (used.large, used.close) {
        (true, true) => Some(LARGE_AND_CLOSE),
        (true, false) => Some(LARGE),
        (false, true) => Some(CLOSE),
        (false, false) => None,
    };
    [
        bounds,
        used.measure.then_some(MEASURE),
        used.other.then_some(FILTER),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Same, for the hypotheses and the conclusion.
fn notes_of(tree: &Tree) -> Vec<Note> {
    let hypotheses = tree.binders.iter().filter_map(|b| b.p.as_ref());
    words_to_explain(hypotheses.chain(&tree.concl))
}

/// The reading without its last lines, which must be `notes`.
#[track_caller]
fn without_notes(text: String, lang: Lang, notes: &[Note]) -> String {
    let index = usize::from(lang == Lang::En);
    let end: String = notes.iter().map(|n| format!("\n{}", n[index])).collect();
    let rest = text
        .strip_suffix(&end)
        .unwrap_or_else(|| panic!("{end}\nexpected\n{text}"));
    for note in [LARGE, CLOSE, LARGE_AND_CLOSE, MEASURE, FILTER] {
        assert!(!rest.contains(note[index]), "{text}");
    }
    rest.to_owned()
}

// ---------------------------------------------------------------- trees

struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 8) as usize % n
    }
}

/// Gives a different name to every formula, variable and hypothesis.
#[derive(Default)]
struct Names(usize);

impl Names {
    fn next(&mut self, prefix: &str) -> String {
        self.0 += 1;
        format!("{prefix}{}", self.0)
    }
}

/// One filter of each kind that holds formulas.
fn filters_with_formulas() -> [Filter; 7] {
    [
        near("L", Side::Around),
        near("L", within("L")),
        near("L", Side::Above),
        near("L", Side::Below),
        near("L", Side::Except),
        measure("L"),
        along("L"),
    ]
}

/// Every tree of the given depth, one shape of each kind.
fn every_shape(depth: usize) -> Vec<Node> {
    let mut out = vec![a("A")];
    if depth == 0 {
        return out;
    }
    let inner = every_shape(depth - 1);
    let x = || obj("x", "T");
    for left in &inner {
        out.push(not(left.clone()));
        out.push(all([x()], left.clone()));
        out.push(ex([x()], left.clone()));
        out.push(exu([x()], left.clone()));
        out.push(fin([x()], left.clone()));
        out.push(inf([x()], and([a("x < y"), left.clone()])));
        out.push(evt(Filter::Top, x(), imp(a("x ∈ S"), left.clone())));
        out.push(evt(Filter::Cofinite, x(), left.clone()));
        for filter in filters_with_formulas() {
            out.push(evt(filter, x(), left.clone()));
        }
        out.push(frq(Filter::Top, x(), and([a("x < y"), left.clone()])));
        out.push(frq(Filter::Cofinite, x(), left.clone()));
        out.push(frq(along("L"), x(), left.clone()));
        out.push(all([x()], imp(a("x ∈ S"), left.clone())));
        out.push(ex([x()], and([a("x < y"), left.clone()])));
        out.push(all([x(), hyp("h", left.clone())], a("B")));
        out.push(ex([x(), hyp("h", left.clone())], a("B")));
        for right in &inner {
            out.push(and([left.clone(), right.clone()]));
            out.push(or([left.clone(), right.clone()]));
            out.push(iff(left.clone(), right.clone()));
            out.push(imp(left.clone(), right.clone()));
        }
    }
    out
}

/// The quantifier of `node`, over other contents.
fn same_quantifier(node: &Node, binders: Vec<Binder>, body: Node) -> Node {
    let build = match node {
        Node::All(..) => Node::All,
        Node::Ex(..) => Node::Ex,
        Node::ExUnique(..) => Node::ExUnique,
        Node::Finite(..) => Node::Finite,
        Node::Infinite(..) => Node::Infinite,
        _ => unreachable!("no variable"),
    };
    build(binders, Box::new(body))
}

/// Same for `∀ᶠ` and `∃ᶠ`. `next`: the formulas of the filter, in the order of [`Filter::texts`].
fn same_filter(node: &Node, mut next: impl FnMut() -> String, binder: Binder, body: Node) -> Node {
    let (filter, build): (_, fn(_, _, _) -> _) = match node {
        Node::Eventually(filter, ..) => (filter, evt),
        Node::Frequently(filter, ..) => (filter, frq),
        _ => unreachable!("no filter"),
    };
    let filter = match filter {
        Filter::Top => Filter::Top,
        Filter::Cofinite => Filter::Cofinite,
        Filter::Near(_, side) => {
            let side = match side {
                Side::Within(_) => Side::Within(next()),
                other => other.clone(),
            };
            Filter::Near(next(), side)
        }
        Filter::Measure(_) => Filter::Measure(next()),
        Filter::Other(_) => Filter::Other(next()),
    };
    build(filter, binder, body)
}

/// Renames formulas and variables so that each one is unique.
fn unique(node: &Node, names: &mut Names) -> Node {
    fn rename(binders: &[Binder], names: &mut Names) -> (Vec<Binder>, String) {
        let mut last = String::new();
        let binders = binders
            .iter()
            .map(|b| {
                let p = b.p.as_ref().map(|p| unique(p, names));
                let name = names.next(if p.is_some() { "h" } else { "x" });
                last.clone_from(&name);
                Binder {
                    name: Some(name),
                    p,
                    ..b.clone()
                }
            })
            .collect();
        (binders, last)
    }
    /// Keeps `x ∈ S` and `x < y` about the variable just introduced.
    fn rebind(node: &Node, variable: &str, names: &mut Names) -> Node {
        let bound = |n: &Node, names: &mut Names| match n {
            Node::Atom(s) if s.starts_with("x ") => a(&format!(
                "{variable} {} {}",
                s.split(' ').nth(1).unwrap(),
                names.next("S")
            )),
            other => unique(other, names),
        };
        match node {
            Node::Imp(sides) => imp(bound(&sides[0], names), unique(&sides[1], names)),
            Node::And(nodes) => {
                let mut nodes = nodes.iter();
                let first = bound(nodes.next().unwrap(), names);
                Node::And(
                    [first]
                        .into_iter()
                        .chain(nodes.map(|n| unique(n, names)))
                        .collect(),
                )
            }
            other => unique(other, names),
        }
    }
    match node {
        Node::Atom(_) => a(&names.next("A")),
        Node::And(nodes) => Node::And(nodes.iter().map(|n| unique(n, names)).collect()),
        Node::Or(nodes) => Node::Or(nodes.iter().map(|n| unique(n, names)).collect()),
        Node::Not(inner) => not(unique(inner, names)),
        Node::Iff(s) => iff(unique(&s[0], names), unique(&s[1], names)),
        Node::Imp(s) => imp(unique(&s[0], names), unique(&s[1], names)),
        Node::All(b, body)
        | Node::Ex(b, body)
        | Node::ExUnique(b, body)
        | Node::Finite(b, body)
        | Node::Infinite(b, body) => {
            let (binders, last) = rename(b, names);
            same_quantifier(node, binders, rebind(body, &last, names))
        }
        Node::Eventually(_, b, body) | Node::Frequently(_, b, body) => {
            let (mut binders, last) = rename(std::slice::from_ref(b), names);
            let body = rebind(body, &last, names);
            same_filter(node, || names.next("L"), binders.remove(0), body)
        }
    }
}

/// `most`: variables of a quantifier. The reader of this file understands one at a time.
fn random_node(random: &mut Random, depth: usize, most: usize) -> Node {
    if depth == 0 || random.below(5) == 0 {
        return a("A");
    }
    let mut inner = |random: &mut Random| random_node(random, depth - 1, most);
    let several = |random: &mut Random, inner: &mut dyn FnMut(&mut Random) -> Node| {
        (0..2 + random.below(3)).map(|_| inner(random)).collect()
    };
    let variable = match random.below(3) {
        0 => obj("x", "T"),
        1 => obj("x", "ℝ"),
        _ => fun("x", "T → T"),
    };
    // Neighbours of the same type are declared together.
    let several_variables = |random: &mut Random| -> Vec<Binder> {
        (0..1 + random.below(most))
            .map(|_| match random.below(5) {
                0 | 1 => obj("x", "ℝ"),
                2 => obj("x", "U"),
                3 => fun("x", "U → U"),
                _ => sort("x"),
            })
            .collect()
    };
    let relation = ["x ∈ S", "x < y"][random.below(2)];
    let filter = match random.below(12) {
        0..3 => Filter::Top,
        3..5 => Filter::Cofinite,
        n => filters_with_formulas()[n - 5].clone(),
    };
    match random.below(22) {
        0 | 1 => Node::And(several(random, &mut inner)),
        2 | 3 => Node::Or(several(random, &mut inner)),
        4 => not(inner(random)),
        5 => iff(inner(random), inner(random)),
        6 => imp(inner(random), inner(random)),
        7 => Node::All(several_variables(random), Box::new(inner(random))),
        8 => Node::Ex(several_variables(random), Box::new(inner(random))),
        9 => exu([variable], and([a(relation), inner(random)])),
        10 => all([variable], imp(a(relation), inner(random))),
        11 => all([hyp("h", inner(random))], inner(random)),
        12 => ex([hyp("h", inner(random))], inner(random)),
        13 => ex([variable, hyp("h", inner(random))], inner(random)),
        14 => Node::Finite(several_variables(random), Box::new(inner(random))),
        15 => Node::Infinite(several_variables(random), Box::new(inner(random))),
        16 => not(fin([variable], and([a(relation), inner(random)]))),
        17 => evt(filter, variable, inner(random)),
        18 => evt(filter, variable, imp(a(relation), inner(random))),
        19 => frq(filter, variable, inner(random)),
        20 => frq(filter, variable, and([a(relation), inner(random)])),
        _ => all([variable, hyp("h", inner(random))], inner(random)),
    }
}

/// Every connective in every position of every other one.
#[test]
fn every_nesting_has_one_reading() {
    let shapes = every_shape(2);
    assert_eq!(shapes.len(), 1 + 22 * 27 + 4 * 27 * 27);
    for shape in &shapes {
        check_meaning(&unique(shape, &mut Names::default()));
    }
}

#[test]
fn random_statements_have_one_reading() {
    let mut random = Random(7);
    for _ in 0..4000 {
        let node = random_node(&mut random, 4, 1);
        check_meaning(&unique(&node, &mut Names::default()));
    }
}

/// The reader itself refuses an ambiguous sentence: the tests above would see one.
#[test]
fn the_reader_sees_ambiguity() {
    let readings = |text: &str, lang| {
        let items = vec![];
        understand(&Line { head: text, items }, lang).len()
    };
    for text in [
        "`A` et `B` ou `C`",
        "si `A`, alors `B` et `C`",
        "il n'est pas vrai que `A` et `B`",
        "pour tout `x : X`, `A` et `B`",
        "il existe `x : X` tel que `A` ou `B`",
        "pour tout `x : X`, `A` si et seulement si `B`",
        "pour tout `x : X` assez grand, `A` et `B`",
        "pour tout `x : X` sauf peut-être un nombre fini, `A` et `B`",
        "pour tout `x : X` appartenant à `s` et assez proche de `a`, `A` et `B`",
        "pour tout `x : X` strictement supérieur à `a` et assez proche de `a`, `A` et `B`",
        "pour presque tout `x : X`, au sens de la mesure `μ`, `A` et `B`",
        "pour presque tout `x : X`, au sens du filtre `l`, `A` et `B`",
        "au-delà de n'importe quel seuil, il existe `x : X` tel que `A` ou `B`",
    ] {
        assert!(readings(text, Lang::Fr) > 1, "{text}");
    }
    // The comma and "et" of the first words split nothing.
    for text in [
        "pour tout `x : X` strictement supérieur à `a` et assez proche de `a`, `A`",
        "au-delà de n'importe quel seuil, il existe `x : X` tel que `A`",
    ] {
        assert_eq!(readings(text, Lang::Fr), 1, "{text}");
    }
    assert_eq!(readings("si `A` et `B`, alors `C`", Lang::Fr), 1);
    assert!(readings("if `A`, then `B` and `C`", Lang::En) > 1);
}

// ---------------------------------------------------------------- arguments

fn fragments(text: &str) -> Vec<&str> {
    text.split('`').skip(1).step_by(2).collect()
}

fn atoms(node: &Node, out: &mut Vec<String>) {
    match node {
        Node::Atom(s) => out.push(s.clone()),
        Node::And(nodes) | Node::Or(nodes) => nodes.iter().for_each(|n| atoms(n, out)),
        Node::Not(inner) => atoms(inner, out),
        Node::Iff(s) | Node::Imp(s) => s.iter().for_each(|n| atoms(n, out)),
        Node::All(b, body)
        | Node::Ex(b, body)
        | Node::ExUnique(b, body)
        | Node::Finite(b, body)
        | Node::Infinite(b, body) => {
            b.iter()
                .filter_map(|b| b.p.as_ref())
                .for_each(|p| atoms(p, out));
            atoms(body, out);
        }
        Node::Eventually(filter, _, body) | Node::Frequently(filter, _, body) => {
            out.extend(formulas_of(filter).into_iter().flat_map(|(_, s)| s));
            atoms(body, out);
        }
    }
}

fn names_in(node: &Node, out: &mut Vec<(String, bool)>) {
    match node {
        Node::Atom(_) => {}
        Node::And(nodes) | Node::Or(nodes) => nodes.iter().for_each(|n| names_in(n, out)),
        Node::Not(inner) => names_in(inner, out),
        Node::Iff(s) | Node::Imp(s) => s.iter().for_each(|n| names_in(n, out)),
        Node::All(b, body)
        | Node::Ex(b, body)
        | Node::ExUnique(b, body)
        | Node::Finite(b, body)
        | Node::Infinite(b, body) => {
            for b in b {
                out.push((b.name.clone().unwrap(), b.p.is_some()));
                b.p.iter().for_each(|p| names_in(p, out));
            }
            names_in(body, out);
        }
        Node::Eventually(_, b, body) | Node::Frequently(_, b, body) => {
            out.push((b.name.clone().unwrap(), false));
            names_in(body, out);
        }
    }
}

/// Arguments of every kind, each type using earlier names at random.
fn random_theorem(random: &mut Random) -> Tree {
    let mut names = Names::default();
    let mut binders: Vec<Binder> = Vec::new();
    for _ in 0..1 + random.below(9) {
        let used = match binders.len() {
            0 => "c".to_owned(),
            n => binders[random.below(n)].name.clone().unwrap(),
        };
        let info = if random.below(2) == 0 {
            Info::Explicit
        } else {
            Info::Implicit
        };
        let b = match random.below(8) {
            0 => binder(&names.next("v"), "Type u", info, Class::Sort, None),
            1 | 2 => binder(&names.next("v"), "ℝ", info, Class::Obj, None),
            3 => binder(
                &names.next("v"),
                &format!("F {used}"),
                info,
                Class::Obj,
                None,
            ),
            4 => binder(
                &names.next("v"),
                &format!("{used} → G"),
                info,
                Class::Fn,
                None,
            ),
            5 => inst(&names.next("i"), &format!("Group {used}")),
            6 => fact(&names.next("i"), &format!("Fact {used}")),
            _ => {
                let p = and([
                    a(&format!("{used} = {used}")),
                    unique(&random_node(random, 2, 5), &mut names),
                ]);
                hyp(&names.next("h"), p)
            }
        };
        binders.push(b);
    }
    let concl = Some(unique(&random_node(random, 3, 5), &mut names));
    Tree {
        binders,
        concl,
        ..Tree::default()
    }
}

#[test]
fn nothing_is_lost_or_repeated() {
    let mut random = Random(99);
    for _ in 0..4000 {
        let tree = random_theorem(&mut random);
        let concl = tree.concl.as_ref().unwrap();
        // Formulas, with their number of occurrences.
        let mut formulas = Vec::new();
        let mut inner = Vec::new();
        for b in &tree.binders {
            match (&b.p, b.info) {
                (Some(_), Info::Inst) => formulas.push(b.ty.clone()),
                (Some(p), _) => {
                    atoms(p, &mut formulas);
                    names_in(p, &mut inner);
                }
                (None, _) if b.class == Class::Inst => formulas.push(b.ty.clone()),
                _ => {}
            }
        }
        atoms(concl, &mut formulas);
        names_in(concl, &mut inner);
        for lang in Lang::ALL {
            let text = read(common::named("t", Kind::Theorem), &tree, lang);
            let text = without_notes(text, lang, &notes_of(&tree));
            let mut left = fragments(&text);
            for formula in &formulas {
                let at = left.iter().position(|f| f == formula);
                left.remove(at.unwrap_or_else(|| panic!("`{formula}` is missing\n{text}")));
            }
            // `(x, y, z)`: one element of a finite or infinite set. Each part once.
            let (tuples, mut left): (Vec<&str>, Vec<&str>) =
                left.into_iter().partition(|f| f.starts_with("(x"));
            let parts = |tuple: &str| {
                let names = tuple.trim_matches(['(', ')']).split(", ");
                names.map(str::to_owned).collect::<Vec<_>>()
            };
            let tuples: Vec<Vec<String>> = tuples.into_iter().map(parts).collect();
            // What remains declares each name once, or is a type.
            let own = tree.binders.iter().map(|b| (b.name.clone().unwrap(), true));
            let inside = inner.iter().cloned();
            for (name, label) in own.chain(inside) {
                let declared = left
                    .iter()
                    .filter(|f| {
                        **f == name || f.strip_prefix(&name).is_some_and(|r| r.starts_with(" : "))
                    })
                    .count();
                // `x ∈ S` declares `x` and is a formula.
                let bound = !label
                    && formulas.iter().any(|f| {
                        f.starts_with(&format!("{name} ∈")) || f.starts_with(&format!("{name} <"))
                    });
                let mut tuples = tuples.iter().filter(|t| t.contains(&name));
                let (tuple, other) = (tuples.next(), tuples.next());
                assert!(other.is_none(), "`{name}` in two tuples\n{text}");
                // "couples de réels `(x, y)`" tells the type of the parts.
                let pair = tuple.is_some_and(|t| t.len() < 4);
                assert!(
                    declared == 1 || ((bound || pair) && declared == 0),
                    "`{name}`: {declared}\n{text}"
                );
                left.retain(|f| *f != name && !f.starts_with(&format!("{name} : ")));
            }
            for f in &left {
                // `U`, `U → U`: types of the variables of the quantifiers.
                let is_type = f.starts_with('U') || tree.binders.iter().any(|b| b.ty == *f);
                assert!(is_type, "`{f}` comes from nowhere\n{text}");
            }
            // A line uses only names declared above it, or on it.
            let position = |fragment: &str| {
                let quoted = format!("`{fragment}`");
                text.find(&quoted)
                    .unwrap_or_else(|| panic!("{fragment}\n{text}"))
            };
            for b in &tree.binders {
                let name = b.name.as_deref().unwrap();
                for other in &tree.binders {
                    let used = other.ty.split(' ').any(|w| w == name)
                        || other.p.iter().any(|p| {
                            let mut found = Vec::new();
                            atoms(p, &mut found);
                            found.iter().any(|f| f.split(' ').any(|w| w == name))
                        });
                    if used {
                        let other = other.name.as_deref().unwrap();
                        assert!(
                            position(name) < position(other),
                            "{name} after {other}\n{text}"
                        );
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- names used twice

/// Names as the extractor gives them: from a small stock, changed only to keep a visible name
/// visible.
#[derive(Default)]
struct Scope {
    /// Name shown, unique name.
    visible: Vec<(String, String)>,
    count: usize,
}

impl Scope {
    fn next(&mut self) -> usize {
        self.count += 1;
        self.count
    }

    fn free(&self, random: &mut Random) -> String {
        let base = ["x", "h"][random.below(2)];
        let taken = |n: &str| self.visible.iter().any(|(shown, _)| shown == n);
        let numbered = (1..).map(|i| format!("{base}_{i}"));
        [base.to_owned()]
            .into_iter()
            .chain(numbered)
            .find(|n| !taken(n))
            .unwrap()
    }

    /// A formula about some of the visible names, shown and unique.
    fn formula(&mut self, prefix: &str, random: &mut Random) -> (String, String) {
        let head = format!("{prefix}{}", self.next());
        let (mut shown, mut unique) = (head.clone(), head);
        for (s, u) in &self.visible {
            if random.below(2) == 0 {
                shown += &format!(" {s}");
                unique += &format!(" {u}");
            }
        }
        (shown, unique)
    }

    /// The statement as the reader gets it, and the same one with unique names.
    fn node(&mut self, node: &Node, random: &mut Random) -> (Node, Node) {
        let mut list = |nodes: &[Node]| -> (Vec<Node>, Vec<Node>) {
            nodes.iter().map(|n| self.node(n, random)).unzip()
        };
        match node {
            Node::Atom(s) => {
                // `x ∈ S`: about the variable just introduced.
                let (shown, unique) = match s.strip_prefix("x ") {
                    Some(rest) => {
                        // Lower case is for names.
                        let rest = format!("{}{}", rest.to_uppercase(), self.next());
                        let (s, u) = self.visible.last().unwrap();
                        (format!("{s} {rest}"), format!("{u} {rest}"))
                    }
                    None => self.formula("A", random),
                };
                (a(&shown), a(&unique))
            }
            Node::And(nodes) => {
                let (s, u) = list(nodes);
                (Node::And(s), Node::And(u))
            }
            Node::Or(nodes) => {
                let (s, u) = list(nodes);
                (Node::Or(s), Node::Or(u))
            }
            Node::Not(inner) => {
                let (s, u) = self.node(inner, random);
                (not(s), not(u))
            }
            Node::Iff(sides) | Node::Imp(sides) => {
                let (s, u) = list(sides.as_slice());
                let pair = |v: Vec<Node>| <[Node; 2]>::try_from(v).unwrap();
                let build = |[l, r]: [Node; 2]| match node {
                    Node::Iff(_) => iff(l, r),
                    _ => imp(l, r),
                };
                (build(pair(s)), build(pair(u)))
            }
            Node::All(b, body)
            | Node::Ex(b, body)
            | Node::ExUnique(b, body)
            | Node::Finite(b, body)
            | Node::Infinite(b, body) => {
                let outside = self.visible.len();
                let (shown, unique): (Vec<Binder>, Vec<Binder>) =
                    b.iter().map(|b| self.binder(b, random)).unzip();
                let (s, u) = self.node(body, random);
                self.visible.truncate(outside);
                (
                    same_quantifier(node, shown, s),
                    same_quantifier(node, unique, u),
                )
            }
            Node::Eventually(_, b, body) | Node::Frequently(_, b, body) => {
                // The variable is not visible in the filter.
                let (Node::Eventually(filter, ..) | Node::Frequently(filter, ..)) = node else {
                    unreachable!()
                };
                let texts = filter.texts().map(|_| self.formula("L", random));
                let (l, m): (Vec<String>, Vec<String>) = texts.unzip();
                let (mut l, mut m) = (l.into_iter(), m.into_iter());
                let outside = self.visible.len();
                let (shown, unique) = self.binder(b, random);
                let (s, u) = self.node(body, random);
                self.visible.truncate(outside);
                (
                    same_filter(node, || l.next().unwrap(), shown, s),
                    same_filter(node, || m.next().unwrap(), unique, u),
                )
            }
        }
    }

    /// Declares the binder. Its name is not visible in its own type.
    fn binder(&mut self, b: &Binder, random: &mut Random) -> (Binder, Binder) {
        let p = b.p.as_ref().map(|p| self.node(p, random));
        let (p, q) = p.unzip();
        let shown = self.free(random);
        let unique = format!("n{}", self.next());
        self.visible.push((shown.clone(), unique.clone()));
        let with = |name, p| Binder {
            name: Some(name),
            p,
            ..b.clone()
        };
        (with(shown, p), with(unique, q))
    }
}

type Environment = Vec<(String, String)>;

/// Declaration of each name of a formula, `None` when there is not exactly one.
fn look_up(formula: &str, seen: &Environment) -> Option<String> {
    let words = formula.split(' ').map(|word| {
        if !word.starts_with(|c: char| c.is_ascii_lowercase()) {
            return Some(word);
        }
        let mut found = seen.iter().filter(|(shown, _)| shown == word);
        match (found.next(), found.next()) {
            (Some((_, unique)), None) => Some(unique),
            _ => None,
        }
    });
    Some(words.collect::<Option<Vec<&str>>>()?.join(" "))
}

/// Gives a unique name to each declaration of a text. A name can be used:
/// - for a variable, until the end of the statement that follows it;
/// - for a hypothesis, in the rest of the conjunction or of the implication;
/// - never outside the parentheses or the item that holds it.
///
/// `None` when a formula uses a name that has not exactly one declaration there.
fn resolve(meaning: Meaning, seen: &mut Environment, count: &mut usize) -> Option<Meaning> {
    let outside = seen.len();
    let resolved = match meaning {
        // These two show names to what follows.
        Meaning::Named(name, inner) => {
            let inner = resolve(*inner, seen, count)?;
            seen.truncate(outside);
            *count += 1;
            seen.push((name, format!("t{count}")));
            return Some(Meaning::Named(format!("t{count}"), Box::new(inner)));
        }
        Meaning::And(items) => {
            let items = items.into_iter().map(|m| resolve(m, seen, count));
            return Some(Meaning::And(items.collect::<Option<_>>()?));
        }
        Meaning::Atom(s) => Meaning::Atom(look_up(&s, seen)?),
        Meaning::Group(inner) => resolve(*inner, seen, count)?,
        Meaning::Not(inner) => Meaning::Not(Box::new(resolve(*inner, seen, count)?)),
        Meaning::Or(items) => {
            let mut out = Vec::new();
            for item in items {
                out.push(resolve(item, seen, count)?);
                seen.truncate(outside);
            }
            Meaning::Or(out)
        }
        Meaning::Iff(sides) => {
            let [left, right] = *sides;
            let left = resolve(left, seen, count)?;
            seen.truncate(outside);
            Meaning::Iff(Box::new([left, resolve(right, seen, count)?]))
        }
        Meaning::If(hypotheses, conclusion) => {
            let hypotheses = hypotheses.into_iter().map(|m| resolve(m, seen, count));
            let hypotheses = hypotheses.collect::<Option<_>>()?;
            Meaning::If(hypotheses, Box::new(resolve(*conclusion, seen, count)?))
        }
        Meaning::Quantified(q, name, body) => {
            *count += 1;
            let unique = format!("t{count}");
            seen.push((name, unique.clone()));
            Meaning::Quantified(q, unique, Box::new(resolve(*body, seen, count)?))
        }
        Meaning::Along(formulas, inner) => {
            let formulas = formulas.iter().map(|s| look_up(s, seen));
            let formulas = formulas.collect::<Option<_>>()?;
            Meaning::Along(formulas, Box::new(resolve(*inner, seen, count)?))
        }
    };
    seen.truncate(outside);
    Some(resolved)
}

/// Numbers the declarations in their order: two meanings that differ only by names become equal.
/// A name declared outside stays.
fn numbered(meaning: Meaning, names: &mut BTreeMap<String, String>) -> Meaning {
    let declare = |name: String, names: &mut BTreeMap<String, String>| {
        let number = format!("{}", names.len());
        assert!(names.insert(name, number.clone()).is_none());
        number
    };
    let formula = |s: String, names: &BTreeMap<String, String>| {
        let words = s.split(' ').map(|w| names.get(w).map_or(w, String::as_str));
        words.collect::<Vec<_>>().join(" ")
    };
    let mut one = |m: Meaning| numbered(m, names);
    match meaning {
        Meaning::Atom(s) => Meaning::Atom(formula(s, names)),
        Meaning::Along(formulas, inner) => {
            let formulas = formulas.into_iter().map(|s| formula(s, names)).collect();
            Meaning::Along(formulas, Box::new(numbered(*inner, names)))
        }
        Meaning::Group(inner) => one(*inner),
        Meaning::And(items) => Meaning::And(items.into_iter().map(one).collect()),
        Meaning::Or(items) => Meaning::Or(items.into_iter().map(one).collect()),
        Meaning::Not(inner) => Meaning::Not(Box::new(one(*inner))),
        Meaning::Iff(sides) => Meaning::Iff(Box::new((*sides).map(one))),
        Meaning::If(hypotheses, conclusion) => {
            let hypotheses = hypotheses.into_iter().map(&mut one).collect();
            Meaning::If(hypotheses, Box::new(one(*conclusion)))
        }
        Meaning::Named(name, inner) => {
            let name = declare(name, names);
            Meaning::Named(name, Box::new(numbered(*inner, names)))
        }
        Meaning::Quantified(q, name, body) => {
            let name = declare(name, names);
            Meaning::Quantified(q, name, Box::new(numbered(*body, names)))
        }
    }
}

/// `line` has one meaning, the one of `unique`, and each name in it has one declaration.
#[track_caller]
fn check_names(line: &Line, lang: Lang, seen: &Environment, unique: &Node, text: &str) {
    let want = numbered(meaning(unique), &mut BTreeMap::new());
    let found: BTreeSet<Option<Meaning>> = understand(line, lang)
        .into_iter()
        .map(|m| match m {
            // The name of the item belongs to the caller.
            Meaning::Named(_, inner) if line.head.starts_with("(`") => *inner,
            other => other,
        })
        .map(|m| resolve(m, &mut seen.clone(), &mut 0))
        .map(|m| m.map(|m| numbered(plain(m), &mut BTreeMap::new())))
        .collect();
    assert!(
        found.len() == 1 && found.contains(&Some(want.clone())),
        "{}\n\nin\n{text}\n\nfound: {found:#?}\nexpected: {want:#?}",
        line.head
    );
}

#[test]
fn names_used_twice_are_not_confused() {
    let mut random = Random(5);
    for _ in 0..6000 {
        let node = random_node(&mut random, 4, 1);
        let (shown, unique) = Scope::default().node(&node, &mut random);
        let tree = theorem([], shown);
        for lang in Lang::ALL {
            let text = read(common::named("t", Kind::Theorem), &tree, lang);
            let text = without_notes(text, lang, &notes_of(&tree));
            let parsed = lines(&mut text.lines().peekable(), 0);
            check_names(&parsed[0], lang, &Vec::new(), &unique, &text);
        }
    }
}

/// Arguments of every kind. The types use the names above them. The unique name of an argument is
/// `@` and its name: arguments never share one.
fn scoped_arguments(random: &mut Random, scope: &mut Scope) -> (Vec<Binder>, Vec<Binder>) {
    (0..2 + random.below(7))
        .map(|_| {
            let ty = |scope: &mut Scope, random: &mut Random| scope.formula("F", random).0;
            let b = match random.below(8) {
                0 => sort("x"),
                1 | 2 => obj("x", "ℝ"),
                3 => obj("x", &ty(scope, random)),
                4 => fun("x", &ty(scope, random)),
                5 => inst("x", &ty(scope, random)),
                _ => hyp("x", random_node(random, 2, 1)),
            };
            let (shown, unique) = scope.binder(&b, random);
            let name = shown.name.clone().unwrap();
            scope.visible.last_mut().unwrap().1 = format!("@{name}");
            (shown, unique)
        })
        .unzip()
}

/// Reads the items of a list of hypotheses, each one after the names of the previous ones.
fn check_hypotheses(
    items: &[Line],
    lang: Lang,
    seen: &mut Environment,
    arguments: &(Vec<Binder>, Vec<Binder>),
    text: &str,
) {
    for item in items {
        let name = fragments(item.head)[0];
        assert!(item.head.starts_with("(`"), "{text}");
        let at = arguments
            .0
            .iter()
            .position(|b| b.name.as_deref() == Some(name));
        let unique = arguments.1[at.unwrap()].p.as_ref().expect("a hypothesis");
        check_names(item, lang, seen, unique, text);
        declare(name, seen, text);
    }
}

#[track_caller]
fn declare(name: &str, seen: &mut Environment, text: &str) {
    assert!(
        seen.iter().all(|(n, _)| n != name),
        "`{name}` twice\n{text}"
    );
    seen.push((name.to_owned(), format!("@{name}")));
}

/// A line of variables or of type classes: `x`, `y` of the type `F a`, or `F a` (`x`).
fn check_declaration(line: &str, seen: &mut Environment, arguments: &[Binder], text: &str) {
    let is_name = |f: &str| arguments.iter().any(|b| b.name.as_deref() == Some(f));
    let mut fragments = fragments(line);
    // `x` and `y` are not visible in their type.
    if !line.contains("(`") {
        fragments.sort_by_key(|f| is_name(f));
    }
    for f in fragments {
        if is_name(f) {
            declare(f, seen, text);
        } else {
            assert!(look_up(f, seen).is_some(), "`{f}` in {line}\n{text}");
            assert!(arguments.iter().any(|b| b.ty == f), "`{f}`\n{text}");
        }
    }
}

#[test]
fn arguments_and_inner_names_are_not_confused() {
    let mut random = Random(21);
    for _ in 0..6000 {
        let mut scope = Scope::default();
        let arguments = scoped_arguments(&mut random, &mut scope);
        let conclusion = random_node(&mut random, 3, 1);
        let (shown, unique) = scope.node(&conclusion, &mut random);
        let tree = Tree {
            binders: arguments.0.clone(),
            concl: Some(shown),
            ..Tree::default()
        };
        for lang in Lang::ALL {
            let text = read(common::named("t", Kind::Theorem), &tree, lang);
            let text = without_notes(text, lang, &notes_of(&tree));
            let parsed = lines(&mut text.lines().peekable(), 0);
            let (last, first) = parsed.split_last().unwrap();
            let mut seen = Environment::new();
            for line in first {
                if line.items.is_empty() {
                    check_declaration(line.head, &mut seen, &arguments.0, &text);
                } else {
                    check_hypotheses(&line.items, lang, &mut seen, &arguments, &text);
                }
            }
            assert_eq!(seen.len(), arguments.0.len(), "{text}");
            let start = if lang == Lang::Fr { "Alors" } else { "Then" };
            check_names(&after(last, start), lang, &seen, &unique, &text);
        }
    }
}

#[test]
fn structures_say_what_their_constructor_says() {
    let mut random = Random(33);
    let mut detailed = [0, 0, 0];
    for _ in 0..6000 {
        let mut scope = Scope::default();
        let fields = scoped_arguments(&mut random, &mut scope);
        let constructor = Tree {
            binders: fields.0.clone(),
            ..Tree::default()
        };
        let facts = fields.0.iter().filter(|b| b.p.is_some()).count();
        let proposition = facts == fields.0.len();
        let subject = Subject {
            tag: Some("structure"),
            stmt: Some(if proposition { "T : Prop" } else { "T : Type" }),
            constructor: Some(&constructor),
            ..common::named("T", Kind::Inductive)
        };
        for lang in Lang::ALL {
            let text = read(subject, &Tree::default(), lang);
            // The third shape shows no field.
            let listed = text.lines().nth(1).is_some_and(|l| l.starts_with("- "));
            let notes = if listed {
                notes_of(&constructor)
            } else {
                vec![]
            };
            let text = without_notes(text, lang, &notes);
            let parsed = lines(&mut text.lines().peekable(), 0);
            let mut seen = Environment::new();
            let heads: Vec<&str> = parsed.iter().map(|l| l.head).collect();
            let (data, properties) = match (lang, heads.as_slice()) {
                (Lang::Fr, ["`T` signifie :"]) | (Lang::En, ["`T` means:"]) => {
                    assert!(proposition);
                    detailed[0] += 1;
                    (None, Some(&parsed[0]))
                }
                (Lang::Fr, ["Un `T` est la donnée de :", rest @ ..])
                | (Lang::En, ["A `T` consists of:", rest @ ..]) => {
                    detailed[1] += 1;
                    assert!(matches!(rest, [] | ["vérifiant :" | "satisfying:"]));
                    (Some(&parsed[0]), parsed.get(1))
                }
                _ => {
                    // A property comes before a datum.
                    assert!(!fields.0.is_sorted_by_key(|b| b.p.is_some()), "{text}");
                    assert!(parsed.len() == 1 && parsed[0].items.is_empty(), "{text}");
                    detailed[2] += 1;
                    continue;
                }
            };
            for item in data.iter().flat_map(|l| &l.items) {
                assert!(item.items.is_empty());
                check_declaration(item.head, &mut seen, &fields.0, &text);
            }
            assert_eq!(seen.len(), fields.0.len() - facts, "{text}");
            let order = |keep: bool| {
                let kept = fields.0.iter().filter(move |b| b.p.is_some() == keep);
                kept.map(|b| b.name.clone().unwrap()).collect::<Vec<_>>()
            };
            let listed: Vec<String> = seen.iter().map(|(n, _)| n.clone()).collect();
            assert_eq!(listed, order(false), "{text}");
            let items = properties.map_or(&[][..], |l| &l.items);
            check_hypotheses(items, lang, &mut seen, &fields, &text);
            assert_eq!(seen.len(), fields.0.len(), "{text}");
        }
    }
    // Every shape was met often enough.
    assert!(detailed.iter().all(|n| *n > 100), "{detailed:?}");
}
