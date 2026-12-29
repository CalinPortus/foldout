//! What the printed Lean of a declaration names: other declarations, signs, conditions.
//!
//! - Only what the declaration uses can be found: a name alone proves nothing.
//! - No link when in doubt: a wrong one misleads, a missing one costs a search.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use crate::i18n::Key;
use crate::model::DeclId;
use crate::names;
use crate::signs::Signs;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mention {
    pub id: DeclId,
    pub external: bool,
}

/// What a piece of text stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meaning {
    Declaration(Mention),
    /// Name of a condition, such as `h` in `(h : 0 < n)`.
    Condition,
    /// Sign with a text and no declaration, such as `∀`.
    Language(Key),
}

/// A declaration that the text can name.
pub struct Used {
    pub mention: Mention,
    pub display: String,
    /// Name on screen, which the sentences around the Lean text use too.
    pub label: String,
    /// Shorter name that Lean prints after `export`: `P.mean` for the field `P.System.mean`.
    pub alias: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Mentions {
    /// The declaration that is read. The text names it, and it leads nowhere.
    own: DeclId,
    /// Names of the declaration that is read. A text that is one of them leads nowhere.
    own_names: Vec<String>,
    /// By name as printed. `None`: several declarations read the same.
    whole: HashMap<String, Option<Mention>>,
    /// Entries of `whole` that are a guess: `export` leaves no trace in the file.
    aliases: HashSet<String>,
    /// By last component, for `x.name`.
    ends: HashMap<String, Option<Mention>>,
    /// They hide a declaration of the same name.
    variables: HashSet<String>,
    /// Those of `variables` that name a condition, and nothing else.
    conditions: HashSet<String>,
    signs: Signs,
}

impl Mentions {
    /// `conditions`: names of the hypotheses. `signs` holds the ones that stand for a declaration too:
    /// `(insert : ∀ a s, motive (insert a s))`.
    pub fn explain(mut self, mut conditions: HashSet<String>, signs: Signs) -> Self {
        conditions.retain(|name| !signs.has(name));
        self.conditions = conditions;
        self.signs = signs;
        self
    }

    /// Every piece that can be explained, names included. In bytes and in order. `lean` can be on
    /// several lines.
    pub fn meanings(&self, lean: &str) -> Vec<(Range<usize>, Meaning)> {
        let (line, places) = one_line(lean);
        let mut out = self.named(&line);
        let signs = self.signs_in(&line, &out);
        out.extend(signs);
        out.sort_by_key(|(range, _)| range.start);
        for (range, _) in &mut out {
            let last = line[..range.end].char_indices().next_back();
            let end = last.map_or(0, |(at, c)| places[at] + c.len_utf8());
            *range = places[range.start]..end;
        }
        out
    }

    /// Signs of `lean` that can be explained, in order, as often as they are there.
    pub fn signs(&self, lean: &str) -> Vec<(String, Meaning)> {
        let (line, _) = one_line(lean);
        let signs = self.signs_in(&line, &self.named(&line)).into_iter();
        signs
            .map(|(range, meaning)| (line[range].to_owned(), meaning))
            .collect()
    }

    /// Names of declarations and of conditions. `line` is on one line, with single spaces.
    fn named(&self, line: &str) -> Vec<(Range<usize>, Meaning)> {
        let found = |(range, mention)| (range, Meaning::Declaration(mention));
        let mut out: Vec<_> = self.find(line).into_iter().map(found).collect();
        let names = names_of(line);
        let heads = names.iter().filter(|name| !name.after_dot);
        let conditions = heads
            .map(|name| name.parts[0].clone())
            .filter(|part| self.conditions.contains(&line[part.clone()]));
        out.extend(conditions.map(|part| (part, Meaning::Condition)));
        out
    }

    /// `names`: they come before a sign that looks like a part of them.
    fn signs_in(
        &self,
        line: &str,
        names: &[(Range<usize>, Meaning)],
    ) -> Vec<(Range<usize>, Meaning)> {
        let mut out = self.signs.find(line);
        out.retain(|(range, meaning)| {
            let overlaps = |(other, _): &(Range<usize>, Meaning)| {
                other.start < range.end && range.start < other.end
            };
            let is_variable = self.variables.contains(&line[range.clone()]);
            let is_own = matches!(meaning, Meaning::Declaration(m) if m.id == self.own);
            !is_own && !is_variable && !names.iter().any(overlaps)
        });
        out
    }

    /// - `inside`: namespace of the text. Lean leaves out the part that a name shares with it.
    /// - `recursive`: the text can use the declaration that is read. A statement cannot.
    pub fn new(
        own: &Used,
        recursive: bool,
        inside: &str,
        others: &[Used],
        variables: HashSet<String>,
    ) -> Self {
        let used = || recursive.then_some(own).into_iter().chain(others);
        let mut ends = HashMap::new();
        for Used {
            mention, display, ..
        } in used()
        {
            if !names::namespace(display).is_empty() {
                let end = names::last_component(display).to_owned();
                keep_if_same(ends.entry(end).or_insert(Some(*mention)), *mention);
            }
        }
        let mut whole = by_name(
            inside,
            used().map(|used| (used.display.as_str(), used.mention)),
        );
        // The sentences name the proof alone.
        for Used { mention, label, .. } in used().filter(|used| !used.mention.external) {
            let known = whole.entry(label.clone()).or_insert(Some(*mention));
            keep_if_same(known, *mention);
        }
        let short = used().filter_map(|used| Some((used.alias.as_deref()?, used.mention)));
        let mut aliases = by_name(inside, short);
        aliases.retain(|name, _| !whole.contains_key(name));
        let guesses = aliases.keys().cloned().collect();
        whole.extend(aliases);
        let end = names::last_component(&own.display).to_owned();
        Self {
            own: own.mention.id,
            own_names: vec![own.display.clone(), own.label.clone(), end],
            whole,
            aliases: guesses,
            ends,
            variables,
            ..Self::default()
        }
    }

    /// Places in `lean`, in bytes and in order.
    pub fn find(&self, lean: &str) -> Vec<(Range<usize>, Mention)> {
        let mut out = Vec::new();
        if self.own_names.iter().any(|name| name == lean) || self.aliases.contains(lean) {
            return out;
        }
        let bound = bound_in(lean);
        for Name { parts, after_dot } in names_of(lean) {
            let text = |part: &Range<usize>| &lean[part.clone()];
            let mut rest = parts.as_slice();
            // A signature starts with the full name: its first parts can be the name of a type.
            let full = parts[0].start..parts[parts.len() - 1].end;
            if !after_dot
                && self
                    .own_names
                    .first()
                    .is_some_and(|own| lean[full] == **own)
            {
                continue;
            }
            if !after_dot {
                let head = text(&parts[0]);
                // `{ rule := x }`, `f (n := 3)`: the owner of the label is not printed.
                if parts.len() == 1 && lean[parts[0].end..].starts_with(" :=") {
                    continue;
                }
                let whole = |count: &usize| {
                    let range = parts[0].start..parts[count - 1].end;
                    Some((*count, range.clone(), *self.whole.get(&lean[range])?))
                };
                let longest = (1..=parts.len()).rev();
                match longest.filter_map(|n| whole(&n)).next() {
                    _ if self.variables.contains(head) || bound.contains(head) => {
                        rest = &parts[1..];
                    }
                    Some((count, range, mention)) => {
                        out.extend(mention.map(|m| (range, m)));
                        rest = &parts[count..];
                    }
                    // A namespace that nothing here belongs to.
                    None if head.starts_with(char::is_uppercase) => continue,
                    None => rest = &parts[1..],
                }
            }
            for part in rest {
                if let Some(Some(mention)) = self.ends.get(text(part)) {
                    out.push((part.clone(), *mention));
                }
            }
        }
        out.retain(|(_, mention)| mention.id != self.own);
        out
    }

    /// `lean` is the name of one declaration and nothing else.
    pub fn sole(&self, lean: &str) -> Option<Mention> {
        match self.find(lean).as_slice() {
            [(range, mention)] if *range == (0..lean.len()) => Some(*mention),
            _ => None,
        }
    }
}

/// `text` with one space for each run of blanks, and the place in `text` of each byte.
fn one_line(text: &str) -> (String, Vec<usize>) {
    let mut line = String::with_capacity(text.len());
    let mut places = Vec::with_capacity(text.len());
    for (at, c) in text.char_indices() {
        if c.is_whitespace() {
            if !line.ends_with(' ') {
                line.push(' ');
                places.push(at);
            }
        } else {
            line.push(c);
            places.extend((0..c.len_utf8()).map(|i| at + i));
        }
    }
    (line, places)
}

/// Declarations by each name that Lean can print from `inside`. The innermost namespace wins.
fn by_name<'a>(
    inside: &str,
    used: impl Iterator<Item = (&'a str, Mention)>,
) -> HashMap<String, Option<Mention>> {
    let mut nearest: HashMap<String, (usize, Option<Mention>)> = HashMap::new();
    for (display, mention) in used {
        let mut from = inside;
        loop {
            if let Some(name) = names::inside(display, from) {
                let found = nearest.entry(name.to_owned());
                let (depth, known) = found.or_insert((from.len(), Some(mention)));
                if *depth < from.len() {
                    (*depth, *known) = (from.len(), Some(mention));
                } else if *depth == from.len() {
                    keep_if_same(known, mention);
                }
            }
            if from.is_empty() {
                break;
            }
            from = names::namespace(from);
        }
    }
    let name = |(name, (_, mention))| (name, mention);
    nearest.into_iter().map(name).collect()
}

fn keep_if_same(known: &mut Option<Mention>, mention: Mention) {
    if known.is_some_and(|known| known.id != mention.id) {
        *known = None;
    }
}

/// Variables that a text declares. They hide a declaration of the same name: Lean then prints the
/// declaration in another way. The end of their scope is not looked for.
pub fn bound_in(lean: &str) -> HashSet<&str> {
    const WORDS: [&str; 4] = ["fun", "let", "have", "λ"];
    const SIGNS: &str = "∀∃∑∏∫∮⋃⋂⨆⨅⨁⨂ΣΠ";
    let mut out = HashSet::new();
    let mut before = ' ';
    for (at, c) in lean.char_indices() {
        let rest = &lean[at + c.len_utf8()..];
        if "({[⦃".contains(c) {
            let (names, after) = names_in_row(rest);
            let is_set = c == '{' && [" |", " ∈ "].iter().any(|sign| after.starts_with(sign));
            if after.starts_with(" : ") || is_set {
                out.extend(names);
            } else if c == '{' && rest.starts_with(['(', '⟨']) {
                out.extend(
                    names_in_tuple(rest)
                        .filter(|(_, after)| after.starts_with(" |"))
                        .map(|(names, _)| names)
                        .into_iter()
                        .flatten(),
                );
            }
        }
        let is_word = |word: &&&str| {
            let rest = lean[at..].strip_prefix(**word);
            !before.is_alphanumeric()
                && !matches!(before, '_' | '.' | '\'')
                && rest.is_some_and(|rest| rest.starts_with(' '))
        };
        let after = match SIGNS.contains(c) {
            // `∃!`, `∀ᶠ`, `∑'`.
            true => rest.trim_start_matches(['!', '\'', 'ᶠ', 'ᵐ', '₀', '⁻']),
            false => WORDS
                .iter()
                .find(is_word)
                .map_or("", |word| &lean[at + word.len()..]),
        };
        let after = after.trim_start_matches(' ');
        out.extend(names_in_row(after).0);
        out.extend(
            names_in_tuple(after)
                .into_iter()
                .flat_map(|(names, _)| names),
        );
        before = c;
    }
    out
}

/// Names separated by one space, and the text after them.
fn names_in_row(text: &str) -> (Vec<&str>, &str) {
    let mut names = Vec::new();
    let mut end = 0;
    loop {
        let at = match names.is_empty() {
            true => 0,
            false if text[end..].starts_with(' ') => end + 1,
            false => break,
        };
        match component(text, at) {
            Some(range) if !["in", "with"].contains(&&text[range.clone()]) => {
                names.push(&text[range.clone()]);
                end = range.end;
            }
            _ => break,
        }
    }
    (names, &text[end..])
}

/// Names of the pattern `⟨a, b⟩` or `(a, b)` that starts the text, and the text after it.
fn names_in_tuple(text: &str) -> Option<(Vec<&str>, &str)> {
    let mut depth = 0;
    for (at, c) in text.char_indices() {
        match c {
            '(' | '⟨' => depth += 1,
            ')' | '⟩' => depth -= 1,
            _ if depth == 0 => return None,
            ',' | ' ' | '_' => {}
            // A type or a term: not a pattern.
            _ if !c.is_alphanumeric() && c != '\'' => return None,
            _ => {}
        }
        if depth == 0 {
            let end = at + c.len_utf8();
            let names = text[..end].split(['(', ')', '⟨', '⟩', ',', ' ']);
            return Some((
                names.filter(|name| !name.is_empty()).collect(),
                &text[end..],
            ));
        }
    }
    None
}

/// A dotted name in printed Lean.
struct Name {
    /// Components, in bytes. Never empty.
    parts: Vec<Range<usize>>,
    /// `(f x).name`, `⋯.name`.
    after_dot: bool,
}

/// `2.5` and `x.1` hold no name but `x`.
fn names_of(lean: &str) -> Vec<Name> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(c) = lean[at..].chars().next() {
        let Some(first) = component(lean, at) else {
            at += c.len_utf8();
            continue;
        };
        // `a..b` is an interval.
        let before = &lean[..at];
        let after_dot = before.ends_with('.') && !before.ends_with("..");
        let mut parts = vec![first.clone()];
        let mut end = first.end;
        while lean[end..].starts_with('.')
            && let Some(next) = component(lean, end + 1)
        {
            end = next.end;
            parts.push(next);
        }
        at = end;
        let is_number = |part: &Range<usize>| lean[part.clone()].starts_with(char::is_numeric);
        if !is_number(&first) {
            parts.retain(|part| !is_number(part));
            out.push(Name { parts, after_dot });
        }
    }
    out
}

/// Identifier that starts at `at`. `«a.b»` is one component.
fn component(lean: &str, at: usize) -> Option<Range<usize>> {
    let rest = &lean[at..];
    if rest.starts_with('«') {
        let end = rest.find('»')? + '»'.len_utf8();
        return Some(at..at + end);
    }
    if !rest.starts_with(|c| names::in_name(c) && !matches!(c, '\'' | '!' | '?')) {
        return None;
    }
    let end = rest.find(|c| !names::in_name(c)).unwrap_or(rest.len());
    Some(at..at + end)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mentions(inside: &str, used: &[&str], variables: &[&str]) -> Mentions {
        read(inside, used, variables, true)
    }

    /// The first one is read. `!` before the name: it belongs to the library.
    /// `S/f`: field `f` of the structure `S`.
    fn read(inside: &str, used: &[&str], variables: &[&str], recursive: bool) -> Mentions {
        let mut used: Vec<Used> = used
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let external = name.starts_with('!');
                let name = name.trim_start_matches('!');
                let display = name.replace('/', ".");
                let alias = name.split_once('/').map(|(owner, field)| {
                    let outer = names::namespace(owner);
                    format!("{outer}.{field}")
                });
                Used {
                    mention: Mention {
                        id: i as DeclId,
                        external,
                    },
                    label: names::relative(&display, "P.Q").to_owned(),
                    display,
                    alias,
                }
            })
            .collect();
        let variables = variables.iter().map(|v| (*v).to_owned()).collect();
        let own = used.remove(0);
        Mentions::new(&own, recursive, inside, &used, variables)
    }

    /// `text>id`, separated by spaces.
    fn found(mentions: &Mentions, lean: &str) -> String {
        let show =
            |(range, m): &(Range<usize>, Mention)| format!("{}>{}", &lean[range.clone()], m.id);
        let all: Vec<String> = mentions.find(lean).iter().map(show).collect();
        all.join(" ")
    }

    #[test]
    fn a_name_is_read_from_its_namespace() {
        let used = [
            "P.Q.R.own",
            "P.Q.R.Data",
            "P.Q.Scale",
            "Finset.card",
            "P.Seed.H",
        ];
        let m = mentions("P.Q.R", &used, &["σ", "K"]);
        assert_eq!(found(&m, "Data K σ → Scale"), "Data>1 Scale>2");
        assert_eq!(
            found(&m, "R.Data, Q.R.Data, P.Q.R.Data"),
            "R.Data>1 Q.R.Data>1 P.Q.R.Data>1"
        );
        assert_eq!(found(&m, "@Finset.card ℕ s ≤ 2.5"), "Finset.card>3");
        // Neither the declaration that is read nor a part of a longer word.
        assert_eq!(found(&m, "own, P.Q.R.own, Scales, MyData, Data'"), "");
        // `card` alone is not how Lean names it from here.
        assert_eq!(found(&m, "card s"), "");
        assert_eq!(found(&m, "Other.card s"), "");
    }

    /// Same as `found`, with `?` for a condition.
    fn explained(mentions: &Mentions, lean: &str) -> String {
        let show = |(range, meaning): (Range<usize>, Meaning)| match meaning {
            Meaning::Declaration(m) => format!("{}>{}", &lean[range], m.id),
            Meaning::Condition => format!("{}?", &lean[range]),
            Meaning::Language(_) => format!("{}!", &lean[range]),
        };
        let all: Vec<String> = mentions.meanings(lean).into_iter().map(show).collect();
        all.join(" ")
    }

    #[test]
    fn names_signs_and_conditions_are_explained() {
        let used = [
            "P.own",
            "P.Seed",
            "!Norm.norm",
            "!Eq",
            "!Real.pi",
            "P.«a‖b»",
        ];
        let sign = |sign: &str, id| {
            let external = true;
            (sign.to_owned(), Some(Mention { id, external }))
        };
        let signs = [
            sign("‖", 2),
            sign(" = ", 3),
            sign("π", 4),
            sign(" ⊢ ", 0),
            sign("∂", 4),
            ("insert".to_owned(), None),
        ];
        let conditions = ["hu", "h", "insert"].map(str::to_owned).into();
        let m = mentions("P", &used, &["u", "hu", "h", "π", "insert"]);
        let m = m.explain(conditions, Signs::new(signs));
        // `π` is a variable here. The sign of the declaration that is read leads nowhere.
        assert_eq!(explained(&m, "Seed u ⊢ ‖u‖ = π"), "Seed>1 ‖>2 ‖>2 =>3");
        assert_eq!(explained(&m, "(hu : ‖u‖ = 1)"), "hu? ‖>2 ‖>2 =>3");
        assert_eq!(explained(&m, "hu"), "hu?");
        // A condition, or `Insert.insert`.
        assert_eq!(explained(&m, "(insert : 0 < insert u)"), "");
        assert_eq!(explained(&m, "f ⟨u, h⟩ h.le x.h h' hu2"), "h? h?");
        assert_eq!(explained(&m, "«a‖b» u"), "«a‖b»>5");
        // On several lines: the places are those of the text.
        assert_eq!(
            explained(&m, "  (h : ‖u‖ =\n    1) :\n  Seed\n    u"),
            "h? ‖>2 ‖>2 =>3 Seed>1"
        );
        assert_eq!(explained(&m, ""), "");
        assert_eq!(explained(&m, " \n "), "");
        // The signs alone, without the names.
        let signs = m.signs("(h : ‖u‖ =\n    1) : Seed u ∧ «a‖b» = π");
        let signs: Vec<_> = signs
            .iter()
            .map(|(sign, meaning)| match meaning {
                Meaning::Declaration(m) => (sign.as_str(), m.id),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(signs, [("‖", 2), ("‖", 2), ("=", 3), ("=", 3)]);
    }

    #[test]
    fn the_name_at_the_head_of_a_signature_is_one_name() {
        let m = mentions("P.Nat", &["P.Nat.le", "P.Nat", "P.le"], &["n"]);
        assert_eq!(found(&m, "P.Nat.le (n : Nat) : P.le n"), "Nat>1 P.le>2");
        assert_eq!(found(&m, "P.Nat.lt n"), "P.Nat>1");
    }

    #[test]
    fn a_field_follows_its_object() {
        let used = [
            "P.own",
            "P.Seed.H",
            "P.Data.layout",
            "P.Layout.rel",
            "P.Data",
        ];
        let m = mentions("P", &used, &["seed", "d"]);
        assert_eq!(found(&m, "seed.H i"), "H>1");
        assert_eq!(found(&m, "d.layout.rel s"), "layout>2 rel>3");
        assert_eq!(found(&m, "(f x).rel s, ⋯.rel"), "rel>3 rel>3");
        assert_eq!(found(&m, "d.1.rel"), "rel>3");
        assert_eq!(found(&m, "Data.layout d"), "Data.layout>2");
        assert_eq!(found(&m, "Data.rel d"), "Data>4 rel>3");
        assert_eq!(found(&m, "a.b.c."), "");
    }

    #[test]
    fn no_link_when_in_doubt() {
        let used = [
            "P.own", "P.A.Spec", "P.B.Spec", "P.A.x", "P.y", "y", "P.C.p.q", "P.C.p.q",
        ];
        let m = mentions("P", &used, &["x", "A"]);
        assert_eq!(found(&m, "s.Spec"), "");
        assert_eq!(found(&m, "B.Spec"), "B.Spec>2");
        // Two private declarations with one name.
        assert_eq!(found(&m, "C.p.q"), "");
        // The variable hides the namespace.
        assert_eq!(found(&m, "A.Spec"), "");
        assert_eq!(found(&mentions("P.A", &used, &["x"]), "x + 1"), "");
        assert_eq!(
            found(&mentions("P.A", &used, &[]), "x + 1, Spec"),
            "x>3 Spec>1"
        );
        // `P.y` for Lean, and `y` for a sentence around it.
        assert_eq!(found(&m, "y, P.y"), "P.y>4");
    }

    /// The owner of a label is not printed: another declaration can have its name.
    #[test]
    fn a_label_before_its_value_is_not_a_link() {
        let used = ["P.own", "P.Grid.rule", "P.V", "P.rule"];
        let m = mentions("P", &used, &[]);
        assert_eq!(found(&m, "{ V := V n, rule := ⋯ }"), "V>2");
        assert_eq!(found(&m, "f (rule := V) rule"), "V>2 rule>3");
    }

    /// `n` is a declaration here, and a variable where the text declares it.
    #[test]
    fn a_variable_of_the_text_is_not_a_link() {
        let used = ["P.own", "P.n", "P.f", "P.Up", "P.Up.Rec"];
        let m = mentions("P", &used, &[]);
        assert_eq!(found(&m, "f n"), "f>2 n>1");
        for text in [
            "fun (n : ℕ) ↦ n + 1",
            "fun x n ↦ n",
            "fun ⟨n, h⟩ ↦ n",
            "∀ n ∈ s, 0 < n",
            "∃! n, 0 < n",
            "∀ᶠ (n : ℕ) in l, 0 < n",
            "∑' n, n",
            "∑ x ∈ s, ∑ n with 0 < n, n",
            "∫ n in a..b, n",
            "(n : ℕ) → 0 < n",
            "{m n : ℕ} → m < n",
            "{n | 0 < n}",
            "{n ∈ s | 0 < n}",
            "{(m, n) | m < n}",
            "let n := 3; n",
            "have n : ℕ := 3; n",
        ] {
            assert_eq!(found(&m, text), "", "{text}");
        }
        // Words and signs that declare nothing.
        for text in [
            "funny n",
            "s.fun n",
            "{n}",
            "(n, 2)",
            "f₀ | n => 3",
            "{3, n}",
        ] {
            assert_eq!(found(&m, text), "n>1", "{text}");
        }
        // The object is a variable: its field is not.
        assert_eq!(found(&m, "∃ (R : Up), R.Rec"), "Up>3 Rec>4");
        assert_eq!(found(&m, "∫ x in a..n, x"), "n>1");
        let m = mentions("P", &["P.own", "P.Bag.n"], &[]);
        assert_eq!(found(&m, "∃ n, b.n = n"), "n>1");
    }

    /// `export` gives a second name to a field.
    #[test]
    fn a_field_can_lose_the_name_of_its_structure() {
        let m = mentions(
            "P.R",
            &["P.R.own", "P.Q.System/mean", "P.Q.System/abv", "P.Q.abv"],
            &[],
        );
        assert_eq!(found(&m, "Q.mean f = 0"), "Q.mean>1");
        // A declaration that really has the name comes first.
        assert_eq!(found(&m, "Q.abv x"), "Q.abv>3");
        // A name alone can be the one of an argument.
        assert_eq!(
            found(&mentions("P.Q", &["P.Q.own", "P.Q.S/p"], &[]), "p"),
            ""
        );
    }

    /// A statement does not use the theorem that it states.
    #[test]
    fn a_theorem_does_not_hide_the_names_of_its_statement() {
        let used = ["P.W.wx", "P.wx", "P.Layout.map", "P.W"];
        let m = read("P.W", &used, &[], false);
        assert_eq!(found(&m, "W (wx i)"), "W>3 wx>1");
        for own in ["wx", "W.wx", "P.W.wx"] {
            assert_eq!(found(&m, own), "", "{own}");
        }
        let m = read("P.TP", &["P.TP.map", "P.Layout.map"], &["L"], false);
        assert_eq!(found(&m, "TP (L.map f)"), "map>1");
        // A definition can: two candidates.
        let m = read("P.TP", &["P.TP.map", "P.Layout.map"], &["L"], true);
        assert_eq!(found(&m, "TP (L.map f)"), "");
    }

    #[test]
    fn the_innermost_namespace_wins() {
        let used = ["P.Q.own", "!Rat", "P.Q.Rat", "!P.Rat"];
        for order in [[0, 1, 2, 3], [0, 3, 2, 1]] {
            let used = order.map(|i| used[i]);
            let place = used.iter().position(|name| *name == "P.Q.Rat").unwrap();
            let m = mentions("P.Q", &used, &[]);
            assert_eq!(found(&m, "Rat ι"), format!("Rat>{place}"));
        }
    }

    #[test]
    fn a_label_is_a_name_too() {
        // Read in another namespace: Lean would print `P.Q.R.Data`.
        let m = mentions("Z", &["Z.own", "P.Q.R.Data"], &[]);
        assert_eq!(found(&m, "R.Data"), "R.Data>1");
        // The same word for another declaration in the Lean text.
        let m = mentions("Z", &["Z.own", "P.Q.R.Data", "Z.R.Data"], &[]);
        assert_eq!(found(&m, "R.Data"), "");
    }

    #[test]
    fn a_whole_text_can_be_one_name() {
        let m = mentions("P", &["P.own", "P.NoTransport", "P.Q"], &["h"]);
        let id = |lean: &str| m.sole(lean).map(|m| m.id);
        assert_eq!(id("NoTransport"), Some(1));
        assert_eq!(id("P.NoTransport"), Some(1));
        for other in ["NoTransport 3", "¬NoTransport", "own", "h", "h.Q", ""] {
            assert_eq!(id(other), None, "{other}");
        }
    }

    #[test]
    fn components_keep_their_quotes() {
        let m = mentions("P", &["P.own", "P.«a b».c", "P.é₁'"], &[]);
        assert_eq!(found(&m, "«a b».c é₁' «open"), "«a b».c>1 é₁'>2");
    }
}
