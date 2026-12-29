//! Reading of a proof: one sentence for each step that its author wrote.
//!
//! - It starts from the source text. The file holds nothing about what is left to prove after a step:
//!   no sentence tells it.
//! - A step that no rule knows stays in Lean, with no sentence.
//! - No reading when the place where the proof starts is not certain.

use std::collections::HashSet;
use std::ops::Range;

use crate::i18n::{Key, t};
use crate::markup::{Line, Span};
use crate::mentions;

/// Longest piece of Lean in a sentence, in characters.
const LONGEST: usize = 180;
/// Entries of a list `[a, b, c]` told in a sentence.
const MOST_ENTRIES: usize = 8;
/// Deeper steps stay at this level: the panel is narrow.
const DEEPEST: usize = 6;

/// What follows these words belongs to them, up to the end of the lines indented under them.
/// No rule reads some of them: the whole step then stays in Lean.
const HOLDERS: [&str; 17] = [
    "case",
    "case'",
    "next",
    "all_goals",
    "any_goals",
    "on_goal",
    "focus",
    "try",
    "repeat",
    "repeat'",
    "iterate",
    "first",
    "conv",
    "conv_lhs",
    "conv_rhs",
    "calc",
    "·",
];
/// They hold what follows when it is a list of cases: `cases h with | a => …`.
const SPLITTERS: [&str; 5] = ["cases", "induction", "match", "fun_induction", "fun_cases"];
/// Each of these words has its own `:=`.
const LOCAL: [&str; 4] = ["let", "letI", "have", "haveI"];

pub struct Proof {
    pub lines: Vec<Line>,
    /// Names given in the text. They hide a declaration of the same name.
    pub locals: HashSet<String>,
    /// Steps left in Lean.
    pub unread: usize,
}

#[derive(Default)]
struct Step {
    spans: Vec<Span>,
    unread: bool,
    below: Vec<Step>,
}

/// `source`: whole text of a theorem, from its comment to the end of its proof.
pub fn read(source: &str) -> Option<Proof> {
    let text = without_comments(source);
    let (start, by_fields) = start_of_proof(&text)?;
    let (signature, proof) = text.split_at(start);
    let mut reader = Reader {
        text: &text,
        locals: HashSet::new(),
    };
    for part in [signature, proof] {
        let line = part.split_whitespace().collect::<Vec<_>>().join(" ");
        let bound = mentions::bound_in(&line).into_iter().map(str::to_owned);
        reader.locals.extend(bound);
        // Names of a case. One too many only takes a link away.
        for (at, _) in part.match_indices("=>") {
            if let Some(bar) = part[..at].rfind('|') {
                reader.name(&part[bar..at]);
            }
        }
    }
    let whole = end_of_proof(&text, signature.len());
    let whole = reader.trim(signature.len()..whole);
    if whole.is_empty() {
        return None;
    }
    let steps = match reader.word(&whole) {
        _ if by_fields => reader.fields(whole, false, signature.contains('↔'))?,
        "by" => reader.block(whole.start + 2..whole.end),
        "calc" => vec![reader.calc(whole.start + 4..whole.end)],
        _ => match reader.record(whole.clone(), signature.contains('↔')) {
            Some(fields) => fields,
            None => vec![reader.expression(whole)],
        },
    };
    let mut proof = Proof {
        lines: Vec::new(),
        locals: reader.locals,
        unread: 0,
    };
    proof.add(steps, 0);
    (!proof.lines.is_empty()).then_some(proof)
}

impl Proof {
    fn add(&mut self, steps: Vec<Step>, level: usize) {
        for step in steps {
            self.unread += usize::from(step.unread);
            self.lines.push(Line {
                level: level.min(DEEPEST),
                bullet: true,
                spans: step.spans,
            });
            self.add(step.below, level + 1);
        }
    }
}

/// The comments become spaces: the columns tell which step a line belongs to.
fn without_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut depth = 0;
    let mut line = false;
    let mut quoted = false;
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        let next = chars.peek().copied();
        if quoted {
            out.push(c);
            if c == '\\' {
                out.extend(chars.next());
            }
            quoted = c != '"';
        } else if c == '\n' {
            line = false;
            out.push(c);
        } else if line {
            out.push(' ');
        } else if c == '/' && next == Some('-') {
            depth += 1;
            chars.next();
            out.push_str("  ");
        } else if depth > 0 {
            if c == '-' && next == Some('/') {
                depth -= 1;
                chars.next();
                out.push(' ');
            }
            out.push(' ');
        } else if c == '-' && next == Some('-') {
            line = true;
            out.push(' ');
        } else {
            quoted = c == '"';
            out.push(c);
        }
    }
    out
}

/// Place after the `:=` of a theorem, or after its `where`: one proof for each field.
fn start_of_proof(text: &str) -> Option<(usize, bool)> {
    let mut theorem = false;
    // `theorem t : let x := 3; 0 < x := …`: each of these words has its own `:=`.
    let mut inner = 0;
    for (at, _) in outside(text) {
        if !theorem {
            theorem = word_at(text, at, "theorem") || word_at(text, at, "lemma");
        } else if LOCAL.iter().any(|word| word_at(text, at, word)) {
            inner += 1;
        } else if word_at(text, at, "where") {
            return (!by_cases(&text[..at])).then_some((at + "where".len(), true));
        } else if text[at..].starts_with(":=") {
            if inner == 0 {
                return (!by_cases(&text[..at])).then_some((at + 2, false));
            }
            inner -= 1;
        }
    }
    None
}

/// What follows the proof, such as the reason why a recursion ends, is not a step.
fn end_of_proof(text: &str, start: usize) -> usize {
    const AFTER: [&str; 3] = ["termination_by", "decreasing_by", "where"];
    let mut places = outside(&text[start..]).map(|(at, _)| start + at);
    let end = places.find(|&at| {
        let first = text[..at].trim_end_matches(' ').ends_with('\n');
        first && AFTER.iter().any(|word| word_at(text, at, word))
    });
    end.unwrap_or(text.len())
}

/// Characters outside any bracket and any quoted text, brackets left out.
fn outside(text: &str) -> impl Iterator<Item = (usize, char)> {
    let mut depth = 0usize;
    let mut quoted = false;
    let mut escaped = false;
    text.char_indices().filter(move |&(_, c)| {
        if quoted {
            quoted = c != '"' || escaped;
            escaped = c == '\\' && !escaped;
            return false;
        }
        if c == '"' {
            quoted = true;
            return false;
        }
        if "([{⟨⟦⌊⌈⟪".contains(c) {
            depth += 1;
            return false;
        }
        if ")]}⟩⟧⌋⌉⟫".contains(c) {
            depth = depth.saturating_sub(1);
            return false;
        }
        depth == 0
    })
}

fn in_name(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '\'' | '.' | '!' | '?')
}

fn word_at(text: &str, at: usize, word: &str) -> bool {
    text[at..].starts_with(word)
        && !text[..at].ends_with(in_name)
        && !text[at + word.len()..].starts_with(in_name)
}

/// First place of `word`, outside any bracket.
fn find_word(text: &str, word: &str) -> Option<usize> {
    outside(text)
        .map(|(at, _)| at)
        .find(|&at| word_at(text, at, word))
}

fn find_sign(text: &str, sign: &str) -> Option<usize> {
    outside(text)
        .map(|(at, _)| at)
        .find(|&at| text[at..].starts_with(sign))
}

/// `| 0 => a | n + 1 => b`: what follows a `:=` or a `by` can belong to one of the cases.
fn by_cases(text: &str) -> bool {
    let bar = outside(text).find(|&(at, c)| {
        let before = text[..at]
            .chars()
            .next_back()
            .is_none_or(char::is_whitespace);
        c == '|' && before && text[at + 1..].starts_with(char::is_whitespace)
    });
    bar.is_some_and(|(at, _)| find_sign(&text[at..], "=>").is_some())
}

/// The text of a generated theorem can be the one of the theorem it comes from.
pub fn is_about(source: &str, display: &str) -> bool {
    keyword(source, display).is_some()
}

/// The author wrote `lemma`, not `theorem`. The same thing for Lean.
pub fn is_lemma(source: &str, display: &str) -> bool {
    source.contains("lemma") && keyword(source, display) == Some("lemma")
}

/// `theorem` or `lemma`: the word that opens the text, when the text is about `display`.
fn keyword(source: &str, display: &str) -> Option<&'static str> {
    let text = without_comments(source);
    let mut words = text.split_whitespace();
    let keyword = words.find_map(|word| ["theorem", "lemma"].into_iter().find(|k| *k == word))?;
    let plain = |name: &str| name.replace(['«', '»'], "");
    let name = plain(words.next()?);
    let name = name.trim_start_matches("_root_.");
    let end = name.find(|c| "({[:".contains(c)).unwrap_or(name.len());
    let name = name[..end].trim_end_matches('.');
    let display = plain(display);
    let before = display.strip_suffix(name);
    let same = before.is_some_and(|before| before.is_empty() || before.ends_with('.'));
    (same && !name.is_empty()).then_some(keyword)
}

/// `head`, then what follows `word`.
fn split_word<'a>(text: &'a str, word: &str) -> (&'a str, Option<&'a str>) {
    match find_word(text, word) {
        Some(at) => (text[..at].trim(), Some(text[at + word.len()..].trim())),
        None => (text.trim(), None),
    }
}

/// `name : statement`, apart. `:=` is not the sign looked for.
fn split_type(text: &str) -> (&str, Option<&str>) {
    let mut places = outside(text).filter(|&(_, c)| c == ':');
    match places.find(|&(at, _)| !text[at..].starts_with(":=")) {
        Some((at, _)) => (text[..at].trim(), Some(text[at + 1..].trim())),
        None => (text.trim(), None),
    }
}

/// Entries of the first `[a, b]` of a text.
fn entries(text: &str) -> Option<Vec<&str>> {
    let open = text.find('[')?;
    let inside = &text[open + 1..];
    // Outside brackets, the first one that closes is not seen: count by hand.
    let mut depth = 0usize;
    let close = inside.char_indices().find(|&(_, c)| {
        depth += usize::from(c == '[');
        let last = c == ']' && depth == 0;
        depth -= usize::from(c == ']' && depth > 0);
        last
    })?;
    let inside = &inside[..close.0];
    let mut start = 0;
    let mut out = Vec::new();
    for (at, _) in outside(inside).filter(|&(_, c)| c == ',') {
        out.push(inside[start..at].trim());
        start = at + 1;
    }
    out.push(inside[start..].trim());
    out.retain(|entry| !entry.is_empty());
    Some(out)
}

/// `+decide (disch := simp) only [a, b]`: whether these rules are the only ones, then the rules.
/// `None`: the text is not made this way.
fn rules_in(text: &str) -> Option<(bool, Vec<&str>)> {
    let mut rest = text.trim();
    loop {
        let end = match rest.chars().next()? {
            '+' | '-' => rest.find(char::is_whitespace)?,
            '(' => {
                let (at, _) = outside(rest).next()?;
                rest[..at].contains(":=").then_some(at)?
            }
            _ => break,
        };
        rest = rest[end..].trim_start();
    }
    let only = word_at(rest, 0, "only");
    if only {
        rest = rest["only".len()..].trim_start();
    }
    let list = rest.starts_with('[') && rest.ends_with(']') && outside(rest).next().is_none();
    let rules = entries(rest).filter(|rules| list && !rules.is_empty())?;
    Some((only, rules))
}

/// On one line, cut between two words when it is too long.
fn lean(text: &str) -> Span {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let Some((end, _)) = line.char_indices().nth(LONGEST) else {
        return Span::Lean(line);
    };
    let end = line[..end].rfind(' ').unwrap_or(end);
    Span::Lean(format!("{} …", &line[..end]))
}

fn listed(entries: &[&str]) -> Vec<Span> {
    let mut out = Vec::new();
    for entry in entries.iter().take(MOST_ENTRIES) {
        if !out.is_empty() {
            out.push(Span::Text(", ".to_owned()));
        }
        let backwards = entry.strip_prefix('←').or(entry.strip_prefix("<-"));
        out.push(lean(backwards.unwrap_or(entry)));
        if backwards.is_some() {
            out.push(Span::Text(format!(" {}", t(Key::ProofBackwards))));
        }
    }
    if entries.len() > MOST_ENTRIES {
        out.push(Span::Text(", …".to_owned()));
    }
    out
}

/// Text of the catalogue, `{x}` replaced with `x`.
fn say(key: Key, x: Vec<Span>) -> Vec<Span> {
    let Some((before, after)) = t(key).split_once("{x}") else {
        return vec![Span::Text(t(key).to_owned())];
    };
    let mut out = vec![Span::Text(before.to_owned())];
    out.extend(x);
    out.push(Span::Text(after.to_owned()));
    out.retain(|span| *span != Span::Text(String::new()));
    out
}

/// Sentence that takes nothing, or that has a form for when nothing is given.
fn say_or(key: Key, x: &str, none: Key) -> Vec<Span> {
    match x.is_empty() {
        true => say(none, Vec::new()),
        false => say(key, vec![lean(x)]),
    }
}

impl Step {
    fn new(spans: Vec<Span>) -> Self {
        Self {
            spans,
            ..Self::default()
        }
    }

    fn unread(text: &str) -> Self {
        Self {
            unread: true,
            ..Self::new(vec![lean(text)])
        }
    }

    /// Adds a sentence.
    fn then(mut self, spans: Vec<Span>) -> Self {
        self.spans.push(Span::Text(" ".to_owned()));
        self.spans.extend(spans);
        self
    }

    fn with(mut self, below: Vec<Step>) -> Self {
        self.below = below;
        self
    }

    /// A single step below goes on the same line.
    fn joined(self) -> Self {
        match self.below.as_slice() {
            [only] if only.below.is_empty() && !only.unread => {
                let mut step = self;
                let only = step.below.remove(0);
                step.then(only.spans)
            }
            _ => self,
        }
    }
}

struct Reader<'a> {
    text: &'a str,
    locals: HashSet<String>,
}

impl<'a> Reader<'a> {
    fn trim(&self, range: Range<usize>) -> Range<usize> {
        let text = &self.text[range.clone()];
        let start = range.start + text.len() - text.trim_start().len();
        start..start.max(range.start + text.trim_end().len())
    }

    /// First word.
    fn word(&self, range: &Range<usize>) -> &'a str {
        let text = &self.text[range.clone()];
        &text[..text.find(|c| !in_name(c)).unwrap_or(text.len())]
    }

    fn column(&self, at: usize) -> usize {
        let line = self.text[..at].rfind('\n').map_or(0, |end| end + 1);
        self.text[line..at].chars().count()
    }

    fn first_of_line(&self, at: usize) -> bool {
        let before = self.text[..at].trim_end_matches(' ');
        before.is_empty() || before.ends_with('\n')
    }

    /// Names in what an author writes to receive a result: `⟨x, hx⟩ | rfl`.
    fn name(&mut self, pattern: &str) {
        let names = pattern.split(|c| !in_name(c) || c == '.');
        let names = names.filter(|name| name.starts_with(|c: char| c.is_alphabetic()));
        self.locals.extend(names.map(str::to_owned));
    }

    fn expression(&mut self, range: Range<usize>) -> Step {
        let text = &self.text[range];
        let places = || text.char_indices().map(|(at, _)| at);
        let has = |word| places().any(|at| word_at(text, at, word));
        let steps = ["by", "calc", "suffices"].into_iter().chain(LOCAL).any(has);
        let key = match steps {
            true => Key::ProofExpressionSteps,
            false => Key::ProofExpression,
        };
        Step::new(say(key, vec![lean(text)]))
    }

    /// `{ a := x, b := y }`. `None`: anything else between braces, such as a set.
    fn record(&mut self, range: Range<usize>, sides: bool) -> Option<Vec<Step>> {
        let range = self.trim(range);
        let text = &self.text[range.clone()];
        let whole = text.starts_with('{') && text.ends_with('}') && outside(text).next().is_none();
        if !whole || text.len() < 2 {
            return None;
        }
        let inside = self.trim(range.start + 1..range.end - 1);
        if inside.is_empty() {
            return None;
        }
        self.fields(inside, true, sides)
    }

    /// One proof for each field, one under the other. `commas`: or on one line.
    /// `None`: where one of them ends is not certain.
    /// `sides`: the statement is an equivalence. Its fields are `mp` and `mpr`.
    fn fields(&mut self, range: Range<usize>, commas: bool, sides: bool) -> Option<Vec<Step>> {
        let all = self.text;
        let range = self.trim(range);
        let column = self.column(range.start);
        let mut starts = vec![range.start];
        for (at, c) in outside(&all[range.clone()]) {
            let at = range.start + at;
            let next = self.trim(at + c.len_utf8()..range.end).start;
            let below = c == '\n' && next < range.end;
            if below && self.column(next) < column {
                return None;
            }
            if below && self.column(next) == column || commas && c == ',' {
                starts.push(next);
            }
        }
        starts.dedup();
        starts.retain(|&at| at < range.end);
        let ends = starts.iter().skip(1).copied().chain([range.end]);
        let fields: Vec<_> = starts.iter().copied().zip(ends).collect();
        let mut out = Vec::new();
        for (start, end) in fields {
            let field = self.trim(start..end);
            let text = all[field.clone()].trim_end_matches(',').trim_end();
            let at = find_sign(text, ":=")?;
            let (head, _) = split_type(text[..at].trim());
            let (name, given) = head.split_once(char::is_whitespace).unwrap_or((head, ""));
            // `__ := base` takes fields from elsewhere.
            let known = !name.is_empty()
                && !name.starts_with("__")
                && name.chars().all(|c| in_name(c) || "«»".contains(c));
            if !known || by_cases(&text[..at]) || find_word(head, "with").is_some() {
                return None;
            }
            // `size := size S`: the second one is a theorem. The first one must not be a link.
            let label = vec![Span::Text(name.to_owned())];
            self.name(given);
            let name = match name {
                "mp" if sides => say(Key::ProofForward, label),
                "mpr" if sides => say(Key::ProofBackward, label),
                _ => say(Key::ProofField, label),
            };
            let proof = field.start + at + 2..field.start + text.len();
            let mut step = Step::new(name);
            if given.chars().any(char::is_alphanumeric) {
                step = step.then(say(Key::ProofGiven, vec![lean(given.trim())]));
            }
            out.push(match self.record(proof.clone(), false) {
                Some(below) => step.with(below),
                None => self.proved(step, proof),
            });
        }
        Some(out)
    }

    /// Steps written one under the other, or between `;`.
    fn block(&mut self, range: Range<usize>) -> Vec<Step> {
        let mut out = Vec::new();
        for item in self.items(range) {
            self.item(item, &mut out);
        }
        out
    }

    fn items(&self, range: Range<usize>) -> Vec<Range<usize>> {
        let range = self.trim(range);
        let base = self.column(range.start);
        let holds = |at: usize| {
            let rest = &self.text[at..range.end];
            rest.starts_with('·') || HOLDERS.iter().any(|word| word_at(self.text, at, word))
        };
        let splits = |at: usize| SPLITTERS.iter().any(|word| word_at(self.text, at, word));
        let mut out = Vec::new();
        let mut start = range.start;
        let mut held = holds(start);
        for (at, c) in outside(&self.text[range.clone()]) {
            let at = range.start + at;
            if at < start {
                continue;
            }
            let ends = match c {
                '\n' => {
                    let next = self.trim(at..range.end).start;
                    let rest = &self.text[next..range.end];
                    // `| zero => …` belongs to the `induction` above.
                    let goes_on = rest.starts_with("<;>") || rest.starts_with("| ");
                    self.column(next) == base && !goes_on
                }
                ';' => !held && !self.text[..at].ends_with('<'),
                _ => {
                    held |= word_at(self.text, at, "by") || word_at(self.text, at, "calc");
                    held |= splits(start)
                        && word_at(self.text, at, "with")
                        && self.text[at + 4..].trim_start().starts_with('|');
                    false
                }
            };
            if ends {
                out.push(self.trim(start..at));
                start = self.trim(at + 1..range.end).start;
                held = holds(start);
            }
        }
        out.push(self.trim(start..range.end));
        out.retain(|item| !item.is_empty());
        out
    }

    fn item(&mut self, item: Range<usize>, out: &mut Vec<Step>) {
        let all = self.text;
        let text = &all[item.clone()];
        if text.starts_with('·') {
            let below = self.block(item.start + '·'.len_utf8()..item.end);
            out.push(Step::new(say(Key::ProofPoint, Vec::new())).with(below));
            return;
        }
        let word = self.word(&item);
        let held = match word {
            "all_goals" | "any_goals" => Some(Key::ProofEach),
            "try" => Some(Key::ProofTry),
            "repeat" => Some(Key::ProofRepeat),
            _ => None,
        };
        if let Some(key) = held {
            let below = self.block(item.start + word.len()..item.end);
            out.push(Step::new(say(key, Vec::new())).with(below).joined());
            return;
        }
        // `by a <;> b`: both are in the inner proof.
        // Inside the first case, it does not cut the others.
        let holder = HOLDERS.contains(&word) || SPLITTERS.contains(&word);
        let arrow = find_sign(text, "=>").filter(|_| holder);
        let inner = [find_word(text, "by"), find_word(text, "calc"), arrow];
        let inner = inner.into_iter().flatten().min().unwrap_or(text.len());
        if let Some(at) = find_sign(&text[..inner], "<;>") {
            let at = item.start + at;
            if all[at + 3..item.end].trim_start().starts_with('[') {
                // One step for each point, not each step for all.
                out.push(Step::unread(text));
                return;
            }
            self.item(self.trim(item.start..at), out);
            let below = self.block(at + 3..item.end);
            out.push(
                Step::new(say(Key::ProofEach, Vec::new()))
                    .with(below)
                    .joined(),
            );
            return;
        }
        if text.starts_with('(') && text.ends_with(')') && outside(text).next().is_none() {
            out.extend(self.block(item.start + 1..item.end - 1));
            return;
        }
        if word == "classical" {
            // `classical simp`: two steps on one line.
            out.push(Step::new(say(Key::ProofClassical, Vec::new())));
            out.extend(self.block(item.start + word.len()..item.end));
            return;
        }
        let step = self.tactic(word, item.start + word.len()..item.end);
        out.push(step.unwrap_or_else(|| Step::unread(text)));
    }

    /// Text before the inner proof, then its steps.
    fn inner(&mut self, range: Range<usize>) -> (&'a str, Option<Vec<Step>>) {
        let all = self.text;
        let text = &all[range.clone()];
        let by = find_word(text, "by");
        let calc = find_word(text, "calc");
        let first = by.into_iter().chain(calc).min();
        if first.is_some_and(|at| by_cases(&text[..at])) {
            return (text.trim(), None);
        }
        match (by, calc) {
            (by, Some(calc)) if by.is_none_or(|by| calc < by) => {
                let steps = self.calc(range.start + calc + 4..range.end);
                (text[..calc].trim(), Some(vec![steps]))
            }
            (Some(by), _) => {
                let steps = self.block(range.start + by + 2..range.end);
                (text[..by].trim(), Some(steps))
            }
            _ => (text.trim(), None),
        }
    }

    /// Chain `a = b := …`, `_ ≤ c := …`.
    fn calc(&mut self, range: Range<usize>) -> Step {
        let range = self.trim(range);
        let all = self.text;
        let places = outside(&all[range.clone()]).map(|(at, _)| range.start + at);
        let mut links: Vec<usize> = places
            .filter(|&at| at > range.start && self.first_of_line(at) && word_at(all, at, "_"))
            .collect();
        // Those further right belong to a chain inside this one.
        let column = links.iter().map(|&at| self.column(at)).min();
        links.retain(|&at| Some(self.column(at)) == column);
        if let Some(&next) = links.first() {
            let deeper = self.first_of_line(range.start) && column > Some(self.column(range.start));
            if deeper && find_word(&all[range.start..next], "calc").is_some() {
                links.clear();
            }
        }
        let mut starts = vec![range.start];
        starts.extend(links);
        starts.push(range.end);
        let mut below = Vec::new();
        for ends in starts.windows(2) {
            let link = self.trim(ends[0]..ends[1]);
            let text = &all[link.clone()];
            if text.is_empty() {
                continue;
            }
            below.push(match find_sign(text, ":=") {
                Some(at) => {
                    let step = Step::new(vec![lean(&text[..at])]);
                    self.proved(step, link.start + at + 2..link.end)
                }
                None => Step::new(vec![lean(text)]),
            });
        }
        Step::new(say(Key::ProofChain, Vec::new())).with(below)
    }

    /// `step`, then how it is proved.
    fn proved(&mut self, step: Step, proof: Range<usize>) -> Step {
        let (term, below) = self.inner(proof);
        let step = match (term.is_empty(), below.is_some()) {
            (true, _) => return step.with(below.unwrap_or_default()).joined(),
            (false, false) => step.then(say(Key::ProofBecause, vec![lean(term)])),
            (false, true) => step.then(say(Key::ProofBecause, vec![lean(&format!("{term} …"))])),
        };
        // On its own line: it is about the missing piece, not about the whole statement.
        step.with(below.unwrap_or_default())
    }

    /// `conv => lhs; rw [h]`: the place first, then what is done there.
    fn conv(&mut self, word: &str, range: Range<usize>) -> Option<Step> {
        let all = self.text;
        // `conv at h =>` and `conv in x + y =>` work elsewhere.
        let body = all[range.clone()].trim_start().strip_prefix("=>")?;
        let mut left = match word {
            "conv_lhs" => Some(true),
            "conv_rhs" => Some(false),
            _ => None,
        };
        let mut part = false;
        let mut steps = Vec::new();
        for item in self.items(range.end - body.len()..range.end) {
            let word = self.word(&item);
            match word {
                "lhs" | "rhs" if steps.is_empty() && left.is_none() && !part => {
                    left = Some(word == "lhs");
                }
                "lhs" | "rhs" | "arg" | "enter" | "ext" if steps.is_empty() => {
                    if matches!(word, "ext" | "enter") {
                        self.name(&all[item.start + word.len()..item.end]);
                    }
                    part = true;
                }
                "rw" | "rewrite" | "simp" | "simp_rw" | "norm_num" | "ring_nf" | "unfold" => {
                    self.item(item, &mut steps);
                }
                _ => return None,
            }
        }
        if steps.is_empty() || steps.iter().any(|step| step.unread) {
            return None;
        }
        let key = match (left, part) {
            (Some(true), false) => Key::ProofOnlyLeft,
            (Some(false), false) => Key::ProofOnlyRight,
            (Some(true), true) => Key::ProofPartLeft,
            (Some(false), true) => Key::ProofPartRight,
            (None, _) => Key::ProofPart,
        };
        // Neither a side nor a part: the whole of it.
        (left.is_some() || part).then(|| Step::new(say(key, Vec::new())).with(steps).joined())
    }

    /// `head with | a => … | b => …`.
    fn cases(&mut self, key: Key, range: Range<usize>) -> Option<Step> {
        let all = self.text;
        let text = &all[range.clone()];
        let (head, rest) = split_word(text, "with");
        let mut step = Step::default();
        let (subject, general) = split_word(head, "generalizing");
        let (subject, using) = split_word(subject, "using");
        // `cases h : f x` names the equality.
        let subject = match split_type(subject) {
            (name, Some(subject)) if name.chars().all(in_name) => {
                self.name(name);
                subject
            }
            _ => subject,
        };
        step.spans = say(key, vec![lean(subject)]);
        if let Some(using) = using {
            step = step.then(say(Key::ProofWith, vec![lean(using)]));
        }
        if let Some(general) = general {
            step = step.then(say(Key::ProofForAll, vec![lean(general)]));
        }
        let Some(rest) = rest else {
            return (!head.is_empty() && find_word(text, "by").is_none()).then_some(step);
        };
        if !rest.starts_with('|') {
            // `cases' h with a b`.
            self.name(rest);
            let named = rest.chars().all(|c| in_name(c) || c == ' ');
            return named.then_some(step);
        }
        // `rest` is a part of `all`.
        let first = rest.as_ptr() as usize - all.as_ptr() as usize;
        let column = self.column(first);
        let mut starts = Vec::new();
        for (at, _) in outside(&all[first..range.end]).filter(|&(_, c)| c == '|') {
            let at = first + at;
            let own_line = self.first_of_line(at) && self.column(at) == column;
            if at == first || own_line {
                starts.push(at);
            }
        }
        starts.push(range.end);
        let mut below = Vec::new();
        for ends in starts.windows(2) {
            below.push(self.case(ends[0] + 1..ends[1])?);
        }
        Some(step.with(below))
    }

    /// `name x hx => …`.
    fn case(&mut self, range: Range<usize>) -> Option<Step> {
        let text = &self.text[range.clone()];
        let at = find_sign(text, "=>")?;
        let (pattern, body) = (text[..at].trim(), range.start + at + 2..range.end);
        // `| inl h => a | inr h => b` on one line: where the first ends is not certain.
        let line = self.text[body.clone()].lines().next().unwrap_or_default();
        if find_sign(line, " | ").is_some() {
            return None;
        }
        self.name(pattern);
        let below = self.block(body);
        Some(Step::new(say(Key::ProofCase, vec![lean(pattern)])).with(below))
    }

    /// `from`, received as `pattern`.
    fn received(&mut self, from: Vec<Span>, pattern: &str) -> Step {
        self.name(pattern);
        let words = |name: &&str| !matches!(*name, "" | "_" | "rfl" | "-");
        let plain = pattern.chars().all(|c| in_name(c) || "⟨⟩, -".contains(c));
        let names: Vec<&str> = pattern.split(|c| !in_name(c)).filter(words).collect();
        let shown = match plain {
            true if names.is_empty() => Vec::new(),
            true => listed(&names),
            false => vec![lean(pattern)],
        };
        let step = Step::new(match shown.is_empty() {
            true => say(Key::ProofUseResult, from),
            false => {
                // With a type, `|` can be an absolute value.
                let several = find_sign(pattern, " | ").is_some()
                    || pattern.contains('|') && !pattern.contains(':');
                let key = match several {
                    true => Key::ProofSplit,
                    false => Key::ProofObtain,
                };
                let mut spans = say(key, from);
                spans.push(Span::Text(" ".to_owned()));
                spans.extend(shown);
                spans.push(Span::Text(".".to_owned()));
                spans
            }
        });
        let replaces = pattern.split(|c| !in_name(c)).any(|name| name == "rfl");
        match replaces {
            true => step.then(say(Key::ProofReplace, Vec::new())),
            false => step,
        }
    }

    /// `None`: no rule, or a form that the rule does not know.
    fn tactic(&mut self, word: &str, range: Range<usize>) -> Option<Step> {
        let all = self.text;
        let args = all[range.clone()].trim();
        match word {
            "obtain" | "rcases" => return self.obtain(word, range),
            "have" | "haveI" | "replace" | "let" | "letI" | "set" => {
                return self.have(word, range);
            }
            "calc" => return Some(self.calc(range)),
            "cases" | "cases'" | "match" => return self.cases(Key::ProofCases, range),
            "induction" | "induction'" => return self.cases(Key::ProofInduction, range),
            "case" => return self.case(range),
            "conv" | "conv_lhs" | "conv_rhs" => return self.conv(word, range),
            "next" => {
                // `next h => …`: the next point, and names for what has none.
                let at = find_sign(&all[range.clone()], "=>")?;
                let names = all[range.start..range.start + at].trim();
                self.name(names);
                let below = self.block(range.start + at + 2..range.end);
                let step = Step::new(say(Key::ProofPoint, Vec::new()));
                let step = match names.is_empty() {
                    true => step,
                    false => step.then(say(Key::ProofRename, vec![lean(names)])),
                };
                return Some(step.with(below));
            }
            "suffices" | "show" => {
                // `show P from proof`: the proof is given. `suffices P from …` tells why it is enough.
                let (head, below) = match find_word(&all[range.clone()], "from") {
                    Some(at) => {
                        let step = Step::default();
                        let step = self.proved(step, range.start + at + 4..range.end);
                        let head = all[range.start..range.start + at].trim();
                        let below = match step.spans.is_empty() {
                            true => step.below,
                            false => vec![Step {
                                spans: step.spans[1..].to_vec(),
                                ..step
                            }],
                        };
                        (head, Some(below))
                    }
                    None => self.inner(range),
                };
                let (key, head) = match word {
                    "suffices" => {
                        let (name, statement) = split_type(head);
                        if statement.is_some() {
                            self.name(name);
                        }
                        (Key::ProofSuffices, statement.unwrap_or(name))
                    }
                    _ if below.is_some() => (Key::ProofShow, head),
                    _ => (Key::ProofChange, head),
                };
                if head.is_empty() {
                    return None;
                }
                let mut step = Step::new(say(key, vec![lean(head)]));
                if word == "suffices" && below.is_some() {
                    step = step.then(say(Key::ProofEnough, Vec::new()));
                }
                return Some(step.with(below.unwrap_or_default()).joined());
            }
            _ => {}
        }
        let (args, below) = match self.inner(range) {
            (head, Some(below)) => (format!("{head} …"), below),
            (_, None) => (args.to_owned(), Vec::new()),
        };
        let step = self.simple(word, &args)?;
        // Several sentences on one line would hide what the inner proof is for.
        Some(step.with(below))
    }

    fn obtain(&mut self, word: &str, range: Range<usize>) -> Option<Step> {
        let all = self.text;
        let text = &all[range.clone()];
        if word == "rcases" {
            let (from, pattern) = split_word(text, "with");
            let from = match split_type(from) {
                // `rcases h : f x with …` names the equality.
                (name, Some(from)) => {
                    self.name(name);
                    from
                }
                (from, None) => from,
            };
            if find_word(from, "by").is_some() {
                return None;
            }
            return Some(match pattern {
                Some(pattern) => self.received(vec![lean(from)], pattern),
                None => Step::new(say(Key::ProofCases, vec![lean(from)])),
            });
        }
        let at = find_sign(text, ":=");
        let (pattern, statement) = split_type(&text[..at.unwrap_or(text.len())]);
        if pattern.is_empty() {
            return None;
        }
        let Some(at) = at else {
            // The proof is the next point.
            return statement.map(|statement| self.received(vec![lean(statement)], pattern));
        };
        let proof = range.start + at + 2..range.end;
        if let Some(statement) = statement {
            let step = self.received(vec![lean(statement)], pattern);
            return Some(self.proved(step, proof));
        }
        let (term, below) = self.inner(proof);
        let from = match below {
            Some(_) => lean(&format!("{term} …")),
            None => lean(term),
        };
        let step = self.received(vec![from], pattern);
        Some(step.with(below.unwrap_or_default()))
    }

    fn have(&mut self, word: &str, range: Range<usize>) -> Option<Step> {
        let all = self.text;
        let text = &all[range.clone()];
        let at = find_sign(text, ":=");
        let head = &text[..at.unwrap_or(text.len())];
        if by_cases(head) || LOCAL.iter().any(|word| find_word(head, word).is_some()) {
            return None;
        }
        let (name, statement) = split_type(head);
        let sets = matches!(word, "let" | "letI" | "set");
        let Some(at) = at else {
            // `have : P` alone: its proof is the next point. `have h | x => …` is not read.
            let statement = statement.filter(|_| !sets && !head.contains("=>"))?;
            self.name(name);
            return Some(Step::new(self.established(name, statement)));
        };
        let proof = range.start + at + 2..range.end;
        if name.starts_with('⟨') {
            let (term, below) = self.inner(proof);
            if term.is_empty() {
                return None;
            }
            let step = self.received(vec![lean(term)], name);
            return Some(step.with(below.unwrap_or_default()));
        }
        self.name(name.split_whitespace().next().unwrap_or_default());
        if sets {
            let (mut term, mut below) = self.inner(proof);
            if word == "set" {
                let (value, names) = split_word(term, "with");
                self.name(names.unwrap_or_default());
                term = value;
            }
            let term = match below.is_some() {
                true => format!("{term} …"),
                false => term.to_owned(),
            };
            let term = term.trim();
            let step = Step::new(match name.is_empty() {
                true => say(Key::ProofKnow, vec![lean(term)]),
                false => say(Key::ProofLet, vec![lean(&format!("{name} := {term}"))]),
            });
            return Some(step.with(below.take().unwrap_or_default()));
        }
        if let Some(statement) = statement {
            let step = Step::new(self.established(name, statement));
            return Some(self.proved(step, proof));
        }
        let (term, below) = self.inner(proof);
        if term.is_empty() {
            // `have key := calc …`: the chain tells the statement.
            let below = below.filter(|_| !name.is_empty())?;
            return Some(Step::new(say(Key::ProofNamed, vec![lean(name)])).with(below));
        }
        let term = match below.is_some() {
            true => format!("{term} …"),
            false => term.to_owned(),
        };
        let mut step = Step::new(say(Key::ProofKnow, vec![lean(&term)]));
        if !name.is_empty() {
            step = step.then(say(Key::ProofNamed, vec![lean(name)]));
        }
        Some(step.with(below.unwrap_or_default()))
    }

    fn established(&self, name: &str, statement: &str) -> Vec<Span> {
        let mut spans = say(Key::ProofHave, vec![lean(statement)]);
        if !name.is_empty() {
            spans.push(Span::Text(" ".to_owned()));
            spans.extend(say(Key::ProofNamed, vec![lean(name)]));
        }
        spans
    }

    /// Steps told by a sentence of their own. `args` is what follows the word.
    fn simple(&mut self, word: &str, args: &str) -> Option<Step> {
        if let Some(key) = automatic(word) {
            // `congr 1`: how deep to compare.
            let args = match word {
                "congr" => args.trim_start_matches(|c: char| c.is_ascii_digit()),
                _ => args,
            };
            return Some(self.options(Step::new(say(key, Vec::new())), args));
        }
        let (plain, place) = split_word(args, "at");
        let step = match word {
            "rintro" if args == "rfl" => Step::new(say(Key::ProofIntroEqual, Vec::new())),
            "intro" if args.is_empty() => Step::new(say(Key::ProofIntroOne, Vec::new())),
            "intro" | "intros" | "rintro" => {
                self.name(args);
                let mut step = Step::new(say_or(Key::ProofIntro, args, Key::ProofIntroAll));
                // With a type, `|` can be an absolute value.
                if args.contains('|') && !args.contains(':') {
                    step = step.then(say(Key::ProofOpens, Vec::new()));
                }
                match args.split(|c| !in_name(c)).any(|name| name == "rfl") {
                    true => step.then(say(Key::ProofReplace, Vec::new())),
                    false => step,
                }
            }
            "ext" | "ext1" | "funext" => {
                // `ext x : 1`: how deep to look.
                let args = split_type(args).0;
                self.name(args);
                Step::new(say_or(Key::ProofExtNamed, args, Key::ProofExt))
            }
            "exact" | "exact_mod_cast" | "refine" | "refine'" | "apply" | "use" | "exists"
            | "convert" | "unfold" | "subst" | "specialize" | "change" | "by_cases" | "choose"
            | "rename_i" | "generalize" | "filter_upwards" | "fin_cases" | "interval_cases"
                if args.is_empty() =>
            {
                return None;
            }
            "exact" => Step::new(say(Key::ProofExact, vec![lean(args)])),
            "exact_mod_cast" => Step::new(say(Key::ProofExact, vec![lean(args)]))
                .then(say(Key::ProofCast, Vec::new())),
            "refine" | "refine'" => {
                let step = Step::new(say(Key::ProofUseResult, vec![lean(args)]));
                match args.contains("?_") {
                    true => step.then(say(Key::ProofHoles, vec![lean("?_")])),
                    false => step,
                }
            }
            "apply" => {
                let step = Step::new(say(Key::ProofApply, vec![lean(plain)]));
                return Some(placed(step, place));
            }
            "use" | "exists" => Step::new(say(Key::ProofUse, vec![lean(args)])),
            "convert" => {
                // `using 2`: how deep to compare.
                let (args, names) = split_word(args, "with");
                self.name(names.unwrap_or_default());
                let (term, _) = split_word(args, "using");
                Step::new(say(Key::ProofConvert, vec![lean(term)]))
            }
            "rw" | "rewrite" | "rwa" | "simp_rw" | "erw" | "grw" => {
                let (_, rules) = rules_in(plain)?;
                let key = match word {
                    "grw" => Key::ProofRewriteOrder,
                    _ => Key::ProofRewrite,
                };
                let step = placed(Step::new(say(key, listed(&rules))), place);
                return Some(match word {
                    "rwa" => step.then(say(Key::ProofAssumption, Vec::new())),
                    _ => step,
                });
            }
            "simpa" => {
                let (rest, using) = match split_word(args, "using!") {
                    (rest, Some(using)) => (rest, Some(using)),
                    _ => split_word(args, "using"),
                };
                let step = match using {
                    Some(using) => Step::new(say(Key::ProofSimpaUsing, vec![lean(using)])),
                    None => Step::new(say(Key::ProofSimpa, Vec::new())),
                };
                return Some(self.options(step, rest));
            }
            "unfold" => {
                let names: Vec<&str> = plain.split_whitespace().collect();
                let step = Step::new(say(Key::ProofUnfold, listed(&names)));
                return Some(placed(step, place));
            }
            "change" => {
                let step = Step::new(say(Key::ProofChange, vec![lean(plain)]));
                return match place {
                    Some(place) => {
                        let step = Step::new(say(Key::ProofChangeAt, vec![lean(plain)]));
                        Some(placed(step, Some(place)))
                    }
                    None => Some(step),
                };
            }
            "subst" => Step::new(say(Key::ProofSubst, vec![lean(args)])),
            "specialize" => Step::new(say(Key::ProofSpecialize, vec![lean(args)])),
            "by_cases" => {
                let (name, statement) = split_type(args);
                if statement.is_some() {
                    self.name(name);
                }
                Step::new(say(
                    Key::ProofByCases,
                    vec![lean(statement.unwrap_or(name))],
                ))
            }
            "by_contra" | "by_contra!" => {
                let (name, _) = split_type(args);
                self.name(name);
                let step = Step::new(say(Key::ProofContra, Vec::new()));
                match name.is_empty() {
                    true => step,
                    false => step.then(say(Key::ProofNamed, vec![lean(name)])),
                }
            }
            "choose" => {
                let (names, using) = split_word(args, "using");
                self.name(names);
                let shown = match names.contains(['(', '⟨']) {
                    true => vec![lean(names)],
                    false => listed(&names.split_whitespace().collect::<Vec<_>>()),
                };
                let step = Step::new(say(Key::ProofChoose, shown));
                match using {
                    Some(using) => step.then(say(Key::ProofBecause, vec![lean(using)])),
                    None => step,
                }
            }
            "rename_i" => {
                self.name(args);
                Step::new(say(Key::ProofRename, vec![lean(args)]))
            }
            "generalize" => {
                let step = Step::new(say(Key::ProofGeneralize, vec![lean(plain)]));
                return Some(placed(step, place));
            }
            "filter_upwards" => {
                let (rest, using) = split_word(args, "using");
                let step = Step::new(say(Key::ProofEventually, Vec::new()));
                let step = self.options(step, rest);
                return Some(match using {
                    None | Some("…") => step,
                    Some(using) => step.then(say(Key::ProofBecause, vec![lean(using)])),
                });
            }
            "fin_cases" | "interval_cases" => Step::new(say(Key::ProofEachValue, vec![lean(args)])),
            _ => return None,
        };
        Some(step)
    }

    /// `only [a, b] at h`, after an automatic step.
    fn options(&mut self, step: Step, args: &str) -> Step {
        let (args, names) = split_word(args, "with");
        let (args, using) = split_word(args, "using");
        let (args, place) = split_word(args, "at");
        let step = match rules_in(args) {
            Some((only, rules)) => {
                // `simp [-a]`: without `a`.
                let (without, rules): (Vec<&str>, Vec<&str>) =
                    rules.iter().partition(|rule| rule.starts_with('-'));
                let key = match only {
                    true => Key::ProofOnly,
                    false => Key::ProofWith,
                };
                let mut step = step;
                if !rules.is_empty() {
                    step = step.then(say(key, listed(&rules)));
                }
                if !without.is_empty() {
                    let names = without.iter().map(|rule| rule[1..].trim_start());
                    let names: Vec<&str> = names.collect();
                    step = step.then(say(Key::ProofWithout, listed(&names)));
                }
                step
            }
            _ => match args {
                "" | "only" => step,
                // `linear_combination 2 * h`.
                _ => step.then(say(Key::ProofWith, vec![lean(args)])),
            },
        };
        let step = match using {
            Some(using) => step.then(say(Key::ProofWith, vec![lean(using)])),
            None => step,
        };
        let step = placed(step, place);
        let Some(names) = names else {
            return step;
        };
        self.name(names);
        step.then(say(Key::ProofNamed, vec![lean(names)]))
    }
}

/// `at h`: where the step acts. Nothing is said when it acts on what is to prove.
fn placed(step: Step, place: Option<&str>) -> Step {
    match place {
        None | Some("" | "⊢") => step,
        Some("*") => step.then(say(Key::ProofEverywhere, Vec::new())),
        Some(place) => step.then(say(Key::ProofAt, vec![lean(place)])),
    }
}

/// Steps where Lean searches by itself, and short steps that take no name.
fn automatic(word: &str) -> Option<Key> {
    Some(match word {
        "simp" | "simp_all" | "simp?" => Key::ProofSimp,
        "dsimp" => Key::ProofDsimp,
        "linarith" | "nlinarith" => Key::ProofLinear,
        "bound" => Key::ProofInequality,
        "linear_combination" => Key::ProofCombination,
        "gcongr" => Key::ProofCompare,
        "omega" | "lia" => Key::ProofIntegers,
        "positivity" => Key::ProofPositive,
        "ring" | "ring_nf" | "abel" | "noncomm_ring" | "group" | "field_simp" | "module" => {
            Key::ProofAlgebra
        }
        "norm_num" => Key::ProofNumbers,
        "push_cast" | "norm_cast" => Key::ProofCasts,
        "decide" | "native_decide" => Key::ProofDecide,
        "aesop" | "grind" | "tauto" | "trivial" | "fun_prop" | "measurability"
        | "infer_instance" | "finiteness" => Key::ProofSearch,
        "push_neg" => Key::ProofNegation,
        "rfl" => Key::ProofSame,
        "assumption" => Key::ProofAssumption,
        "contradiction" => Key::ProofContradiction,
        "exfalso" => Key::ProofFalse,
        "constructor" => Key::ProofConstructor,
        "left" => Key::ProofLeft,
        "right" => Key::ProofRight,
        "symm" => Key::ProofSymm,
        "congr" => Key::ProofCongr,
        "split" | "split_ifs" => Key::ProofIf,
        "sorry" => Key::ProofSorry,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One line of text for each line of the reading, two spaces for each level.
    fn told(source: &str) -> Vec<String> {
        let lines = read(source).map_or_else(Vec::new, |proof| proof.lines);
        let text = |span: &Span| match span {
            Span::Text(text) => text.clone(),
            Span::Lean(text) => format!("`{text}`"),
        };
        let line = |line: &Line| {
            let spans: String = line.spans.iter().map(text).collect();
            "  ".repeat(line.level) + &spans
        };
        lines.iter().map(line).collect()
    }

    #[test]
    fn the_steps_in_order() {
        let source = "/-- About. -/
theorem t (h : let n := 3; 0 < n) : P := by
  intro x hx -- a comment; with a sign
  obtain ⟨y, hy, rfl⟩ := small x (by simp)
  rcases hy with ha | hb
  · use y, hx
  · rw [a, ← b y] at hx ⊢
    simp only [c]; omega
  have key : 0 < x := by positivity
  have := key.le
  exact foo
    key";
        assert_eq!(
            told(source),
            [
                "We take `x hx`: objects or assumptions of what is to prove.",
                "From `small x (by simp)`, we get `y`, `hy`. An equality found this way is used \
                 at once to replace one side with the other.",
                "From `hy`, we get several cases: `ha | hb`.",
                "One of the points to prove.",
                "  We give what is asked for: `y, hx`.",
                "One of the points to prove.",
                "  We rewrite with `a`, `b y` (from right to left). Where: `hx ⊢`.",
                "  Automatic simplification. With these rules only: `c`.",
                "  Automatic arithmetic on integers.",
                "We establish `0 < x`. Name: `key`. Automatic proof that an expression is \
                 above zero, at least zero, or not zero.",
                "We have `key.le` at hand.",
                "`foo key` gives exactly what is to prove.",
            ]
        );
    }

    #[test]
    fn cases_chains_and_goals() {
        let source = "lemma t : a = c := by
  induction n with
  | zero => rfl
  | succ n ih =>
    calc a
      _ = b := by ring
      _ ≤ c := le ih
  constructor <;> intro z; simp
termination_by n";
        assert_eq!(
            told(source),
            [
                "We reason by induction on `n`.",
                "  Case `zero`.",
                "    Both sides are the same, by definition.",
                "  Case `succ n ih`.",
                "    Chain of comparisons or equalities:",
                "      `a`",
                "      `_ = b` Automatic algebraic calculation.",
                "      `_ ≤ c` It comes from `le ih`.",
                "We prove each part separately.",
                "For each point still to prove: We take `z`: objects or assumptions of what is \
                 to prove.",
                "Automatic simplification.",
            ]
        );
    }

    #[test]
    fn no_sentence_when_in_doubt() {
        // A step that no rule knows stays as it is, and counts.
        let proof = read("theorem t : P := by\n  mystery [a]\n  simp").unwrap();
        assert_eq!(proof.unread, 1);
        assert_eq!(proof.lines[0].spans, [Span::Lean("mystery [a]".to_owned())]);
        // Two cases on one line: where the first one ends is not certain.
        let one = read("theorem t : P := by\n  cases h with | inl a => x | inr b => y").unwrap();
        assert_eq!((one.unread, one.lines.len()), (1, 1));
        // Not a proof: a field, a definition, an equation by cases.
        for source in [
            "pos : 0 < n := by simp",
            "def f := 3",
            "theorem t : ∀ n, P n\n  | 0 => a",
            "theorem t : ∀ n, P n\n  | 0 => a\n  | n + 1 => have := x; y",
        ] {
            assert!(read(source).is_none(), "{source}");
        }
        assert_eq!(
            told("theorem t : P := f a"),
            ["The proof is a single expression, with no separate steps: `f a`."]
        );
    }

    #[test]
    fn one_side_alone() {
        assert_eq!(
            told(
                "theorem t : A = B := by\n  conv => lhs; rw [← f a]\n  conv_rhs =>\n    arg 1\n    \
                 rw [g]\n    simp only [h]\n  conv => enter [2, x]; rw [k]\n  rfl"
            ),
            [
                "We work on the left side alone. We rewrite with `f a` (from right to left).",
                "We work on a part of the right side alone.",
                "  We rewrite with `g`.",
                "  Automatic simplification. With these rules only: `h`.",
                "We work on a part of what is to prove alone. We rewrite with `k`.",
                "Both sides are the same, by definition.",
            ]
        );
        for step in [
            "conv at h => lhs; rw [f]",
            "conv => lhs; trace_state",
            "conv => rw [f]",
        ] {
            let proof = read(&format!("theorem t : A = B := by\n  {step}")).unwrap();
            assert_eq!((proof.unread, proof.lines.len()), (1, 1), "{step}");
        }
    }

    #[test]
    fn a_proof_field_by_field() {
        assert_eq!(
            told(
                "theorem t : Laws where\n  one := f a\n  two x _ := by\n    intro y\n    simp\n  \
                 three _ _ := by simp\n  «open» : A := by\n    exact f\n      (n := 3)"
            ),
            [
                "For “one”: It comes from `f a`.",
                "For “two”: We take `x _`.",
                "  We take `y`: objects or assumptions of what is to prove.",
                "  Automatic simplification.",
                "For “three”: Automatic simplification.",
                "For “«open»”: `f (n := 3)` gives exactly what is to prove.",
            ]
        );
        assert_eq!(
            told("theorem t : A ↔ B where\n  mp h := f h\n  mpr := g"),
            [
                "From left to right (mp): We take `h`. It comes from `f h`.",
                "From right to left (mpr): It comes from `g`.",
            ]
        );
        // Between braces, on one line or not, and one inside the other.
        assert_eq!(
            told("theorem t : L := { a := f [x, y], b := by simp }"),
            [
                "For “a”: It comes from `f [x, y]`.",
                "For “b”: Automatic simplification.",
            ]
        );
        assert_eq!(
            told("theorem t : L where\n  small r := {\n    a := f\n    b := g }\n  big := h"),
            [
                "For “small”: We take `r`.",
                "  For “a”: It comes from `f`.",
                "  For “b”: It comes from `g`.",
                "For “big”: It comes from `h`.",
            ]
        );
        // Where a field ends is not certain, or it is not a list of fields.
        for source in [
            "theorem t : L where\n  a\n    | 0 => x\n    | n + 1 => y\n  b := z",
            "theorem t : L where a := by\n    have h := x\n    simp\n  b := y",
        ] {
            assert!(read(source).is_none(), "{source}");
        }
        for source in ["{ base with a := f }", "{x | 0 < x}", "{a, b}"] {
            let told = told(&format!("theorem t : L := {source}"));
            assert!(told[0].starts_with("The proof is"), "{told:?}");
        }
    }

    #[test]
    fn names_given_in_the_proof_are_known() {
        let source =
            "theorem t : P := by\n  obtain ⟨sum, h⟩ := a\n  intro add\n  exact fun mul => sum";
        let locals = read(source).unwrap().locals;
        assert!(
            ["sum", "h", "add", "mul"]
                .iter()
                .all(|name| locals.contains(*name))
        );
        assert!(!locals.contains("a"));
    }

    #[test]
    fn the_forms_that_real_proofs_have() {
        let by = |steps: &str| told(&format!("theorem t : P := by\n  {steps}"));
        // `<;>` in a case leaves the next ones where they are.
        assert_eq!(
            by("cases h with\n  | a => split <;> rfl\n  | b => omega"),
            [
                "We treat separately each form that `h` can take.",
                "  Case `a`.",
                "    We treat separately each case of a definition by cases.",
                "    For each point still to prove: Both sides are the same, by definition.",
                "  Case `b`.",
                "    Automatic arithmetic on integers.",
            ]
        );
        assert_eq!(by("cases h; rfl").len(), 2);
        assert_eq!(
            by("simpa [a, -b] using! h"),
            ["`h` gives the result, after automatic simplification. With: `a`. Without: `b`."]
        );
        assert_eq!(
            by("suffices a = b from f this"),
            ["It is enough to prove `a = b`. Why this is enough: It comes from `f this`."]
        );
        assert_eq!(
            by("conv => lhs; rw [a]"),
            ["We work on the left side alone. We rewrite with `a`."]
        );
        assert_eq!(by("classical simp").len(), 2);
        assert_eq!(
            by("rintro rfl"),
            ["We take an equality, and use it at once to replace one side with the other."]
        );
        // A chain in the first link of another one.
        assert_eq!(
            by(
                "calc\n    a = b := by\n      calc a\n        _ = d := x\n        _ = b := y\n    _ = c := z"
            ),
            [
                "Chain of comparisons or equalities:",
                "  `a = b`",
                "    Chain of comparisons or equalities:",
                "      `a`",
                "      `_ = d` It comes from `x`.",
                "      `_ = b` It comes from `y`.",
                "  `_ = c` It comes from `z`.",
            ]
        );
        // A local definition in the statement, and one in a step.
        let local = "theorem t : letI x := 3; 0 < x := by simp";
        assert_eq!(told(local), ["Automatic simplification."]);
        let inner = read("theorem t : P := by have h : letI x := 3; Q := a").unwrap();
        assert_eq!(inner.unread, inner.lines.len(), "no sentence");
        // Steps inside an expression.
        assert_eq!(
            told("theorem t : P := f (by simp)"),
            ["The proof is an expression: `f (by simp)`."]
        );
        let cases = "theorem t : P := by\n  exact fun\n    | 0 => by simp\n    | n + 1 => by omega";
        let cases = told(cases);
        assert_eq!(cases.len(), 1, "{cases:?}");
    }

    #[test]
    fn options_are_not_told_as_mathematics() {
        let by = |steps: &str| told(&format!("theorem t : P := by\n  {steps}"));
        for (lean, sentence) in [
            (
                "linear_combination h + f (by simp [l]) r",
                "Combination of known equalities or inequalities, checked by calculation. \
                 With: `h + f (by simp [l]) r`.",
            ),
            (
                "simp +decide (disch := simp [c]) only [a]",
                "Automatic simplification. With these rules only: `a`.",
            ),
            (
                "congr 1",
                "To prove an equality, we compare the two sides piece by piece.",
            ),
            (
                "split_ifs at * with h",
                "We treat separately each case of a definition by cases. Everywhere, assumptions \
                 included. Name: `h`.",
            ),
            (
                "filter_upwards [a] with x hx using f hx",
                "The property is only needed near a limit, or almost everywhere: we prove it \
                 where the assumptions hold. With: `a`. Name: `x hx`. It comes from `f hx`.",
            ),
            (
                "choose f (g : A) using h",
                "For each value there is an object: we choose one each time, which gives \
                 `f (g : A)`. It comes from `h`.",
            ),
            (
                "obtain ⟨x, near : |x| ≤ r⟩ := h",
                "From `h`, we get `⟨x, near : |x| ≤ r⟩`.",
            ),
            (
                "induction h : l using f generalizing r",
                "We reason by induction on `l`. With: `f`. The assumption of the induction holds \
                 for every: `r`.",
            ),
            (
                "convert h using 2",
                "`h` gives nearly what is to prove. The differences are left to prove.",
            ),
            (
                "intro",
                "We take one object or assumption of what is to prove.",
            ),
            ("split <;> [a; b]", "`split <;> [a; b]`"),
        ] {
            assert_eq!(by(lean), [sentence]);
        }
        assert_eq!(
            by("next h => rfl"),
            [
                "One of the points to prove. We name what had no name yet: `h`.",
                "  Both sides are the same, by definition.",
            ]
        );
        // The step of the missing piece is not the one of the statement.
        assert_eq!(by("have h : a = b := f fun x => by simp").len(), 2);
        assert!(
            told("theorem t : P := let x := 3; f x")[0].starts_with("The proof is an expression:")
        );
    }

    #[test]
    fn the_text_of_another_theorem_is_not_read() {
        assert!(is_about(
            "/-- theorem x -/ @[simp] theorem S.t (h : P) : Q := a",
            "A.S.t"
        ));
        assert!(is_about("lemma t.{u}: Q := a", "t"));
        assert!(!is_about("@[ext] theorem ext : a = b := c", "Sub.ext_iff"));
        assert!(!is_about("theorem xt : a := c", "ext"));
        assert!(is_lemma(
            "/-- theorem -/ @[simp] private lemma «t» : Q := a",
            "A.t"
        ));
        assert!(!is_lemma("/-- lemma t -/ theorem t : Q := a", "t"));
        assert!(!is_lemma("theorem t : Q := lemma t", "t"));
        assert!(!is_lemma("lemma s : Q := a", "t"));
    }

    #[test]
    fn odd_texts_do_not_stop_the_program() {
        let source = "theorem t : P := by\n  rcases (h : é) with ⟨«a b», -⟩ | _\n  rw [← a, [b]] at *\n  · ·\n  calc\n  have ⟨x\n  \"; by\\\"\"";
        for (end, _) in source.char_indices() {
            let _ = read(&source[..end]);
        }
        let _ = read(source);
    }

    /// `FOLDOUT_FILE`: an atlas. Prints samples, and what no rule reads.
    #[test]
    #[ignore = "needs a file"]
    fn whole_atlas() {
        let file = std::env::var("FOLDOUT_FILE").expect("FOLDOUT_FILE");
        let conn = rusqlite::Connection::open(file).unwrap();
        let sql = "SELECT display, source FROM decl
                   WHERE kind = 'theorem' AND external = 0 AND source IS NOT NULL ORDER BY id";
        let mut query = conn.prepare(sql).unwrap();
        let rows = query.query_map([], |r| Ok((r.get(0)?, r.get(1)?)));
        let rows: Vec<(String, String)> = rows.unwrap().map(Result::unwrap).collect();
        let (mut steps, mut unread, mut none, mut longest) = (0, 0, 0, 0);
        let mut slowest = std::time::Duration::ZERO;
        let mut heads = std::collections::HashMap::<String, usize>::new();
        for (at, (name, source)) in rows.iter().enumerate() {
            let start = std::time::Instant::now();
            let proof = read(source);
            slowest = slowest.max(start.elapsed());
            let Some(proof) = proof else {
                none += 1;
                continue;
            };
            longest = longest.max(proof.lines.len());
            steps += proof.lines.len();
            unread += proof.unread;
            for line in &proof.lines {
                if let [Span::Lean(text)] = line.spans.as_slice() {
                    let head = text.split(' ').next().unwrap_or_default();
                    if std::env::var("FOLDOUT_WORD").is_ok_and(|word| word == head) {
                        println!("## {name}: {text}");
                    }
                    *heads.entry(head.to_owned()).or_default() += 1;
                }
            }
            if at % (rows.len() / 12).max(1) == 7 {
                println!("--- {name}\n{source}\n>>>\n{}", told(source).join("\n"));
            }
        }
        let mut heads: Vec<_> = heads.into_iter().collect();
        heads.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        heads.truncate(40);
        println!("{} theorems, {none} with no reading", rows.len());
        println!("{steps} lines, {unread} unread, longest {longest}, slowest {slowest:?}");
        println!("{heads:?}");
    }
}
