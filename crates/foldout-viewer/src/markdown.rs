//! One declaration as Markdown (CommonMark), for a message or a note.

use std::rc::Rc;

use crate::i18n::{Key, current, t, tf, tn};
use crate::markup::{self, Line, Span};
use crate::mentions::Meaning;
use crate::model::PAGE;
use crate::sheet::{self, Links, Section, Sheet};
use crate::signs;
use crate::store::{Brief, Link, Meta, Store, best_reading};

mod object;
pub use object::{Export, export};

/// What a reader wants in the copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    ticked: [bool; Section::ALL.len()],
    /// Whole lists. Else they stop where the panel stops when it opens.
    pub full: bool,
}

impl Default for Choice {
    /// What the declaration says, without the lists of what is around it.
    fn default() -> Self {
        let around = [
            Section::Place,
            Section::Uses,
            Section::UsedBy,
            Section::Source,
        ];
        Self {
            ticked: Section::ALL.map(|section| !around.contains(&section)),
            full: false,
        }
    }
}

impl Choice {
    pub fn has(&self, section: Section) -> bool {
        self.ticked[section as usize]
    }

    pub fn tick(&mut self, section: Section) -> &mut bool {
        &mut self.ticked[section as usize]
    }

    /// Sections that this declaration does not have included: the choice serves the next ones.
    pub fn tick_all(&mut self, ticked: bool) {
        self.ticked = [ticked; Section::ALL.len()];
    }
}

/// `apart`: the main theorem does not rest on this declaration.
/// Name, kind, module, proof and warnings are always there: a copy travels alone.
pub fn page(store: &Store, meta: &Meta, sheet: &Sheet, apart: bool, choice: &Choice) -> String {
    let details = &sheet.details;
    let brief = &details.brief;
    let mut page = Page::default();
    page.add(format!("# {}", code(&brief.label)));
    if brief.label != brief.display {
        page.add(code(&brief.display));
    }
    let proof = tf(Key::CopyProof, &[("title", &escape(meta.title()))]);
    let facts = [
        Some(sheet::kind_text(brief)),
        sheet::module_text(details, code),
        Some(proof),
    ];
    page.list(facts.into_iter().flatten());
    for remark in sheet::remarks(brief, code) {
        page.add(remark);
    }
    if apart {
        page.add(t(Key::DetailsApart));
    }
    for warning in sheet::axiom_warnings(details, code) {
        page.add(format!("**{warning}**"));
    }
    // A note must not point to a statement left out.
    let stated = details.statement.is_some() && choice.has(Section::Statement);
    let signs = sheet.signs(match choice.has(Section::Terms) {
        true => terms_shown(sheet, choice.full),
        false => 0,
    });
    for section in sheet.sections(meta) {
        // The signs can all be in the terms left out.
        if !choice.has(section) || (section == Section::Signs && signs.is_empty()) {
            continue;
        }
        page.add(format!("## {}", t(section.title())));
        match section {
            Section::About => {
                page.paragraphs(&current().typography(meta.about().unwrap_or_default()));
                page.note(Key::AboutNote, stated);
            }
            Section::Twin => {
                let twin = details.twin.as_deref().unwrap_or_default();
                let (body, name, advice) = sheet::twin_text(twin);
                page.add(body);
                page.add(code(name));
                page.add(advice);
            }
            Section::Doc => page.quote(details.doc.as_deref().unwrap_or_default()),
            Section::Reading => page.reading(sheet, stated),
            Section::Terms => page.terms(store, sheet, choice.full),
            Section::Statement => match &details.statement {
                Some(statement) => page.lean(statement),
                None => page.add(t(Key::StatementNone)),
            },
            Section::Body => page.lean(details.value.as_deref().unwrap_or_default()),
            Section::Proof => {
                let Some((proof, _)) = &sheet.proof else {
                    continue;
                };
                let shown = match choice.full {
                    true => proof.lines.len(),
                    false => sheet::proof_lines(proof),
                };
                page.prose(&proof.lines[..shown]);
                if shown < proof.lines.len() {
                    page.add(t(Key::ProofCut));
                }
                // The short copy stops at the names.
                let follows = || sheet.follows.iter().filter(|_| choice.full);
                for next in follows() {
                    if let Some(brief) = store.brief(next.id) {
                        page.add(format!("### {}", code(&brief.display)));
                    }
                    page.prose(&next.proof.lines);
                }
                let read = std::iter::once(proof).chain(follows().map(|next| &next.proof));
                for note in sheet::proof_notes(read) {
                    page.add(format!("*{note}*"));
                }
            }
            Section::Signs => page.signs(store, &signs),
            Section::File => {
                let whole = details.file_doc.as_deref().unwrap_or_default();
                let start = markup::opening(whole);
                page.quote(if choice.full { whole } else { start });
                if !choice.full && start.len() < whole.len() {
                    page.add(t(Key::FileCut));
                }
                page.add(format!("*{}*", t(Key::FileNote)));
            }
            Section::Axioms => {
                let axioms = details.axioms.as_deref();
                let names = axioms.unwrap_or_default().iter().map(|name| code(name));
                page.add(names.collect::<Vec<_>>().join(", "));
                page.add(t(sheet::axioms_note(axioms)));
            }
            Section::Place => page.list(sheet::place_lines(details).into_iter()),
            Section::Uses => page.links(store, &sheet.uses, true, choice.full),
            Section::UsedBy => page.links(store, &sheet.used_by, false, choice.full),
            Section::Source => page.lean(details.source.as_deref().unwrap_or_default()),
        }
    }
    page.0.join("\n\n") + "\n"
}

/// How many terms the copy explains.
fn terms_shown(sheet: &Sheet, full: bool) -> usize {
    match full {
        true => sheet.terms.list.len(),
        false => sheet::first_terms(&sheet.terms.list, current().code()),
    }
}

/// Blocks, a blank line between two of them: without it, two paragraphs become one, and a paragraph
/// after a list becomes part of its last item.
#[derive(Default)]
struct Page(Vec<String>);

impl Page {
    fn add(&mut self, block: impl Into<String>) {
        let block = block.into();
        if !block.is_empty() {
            self.0.push(block);
        }
    }

    fn list(&mut self, items: impl Iterator<Item = String>) {
        let items: Vec<String> = items.map(|item| format!("- {item}")).collect();
        self.add(items.join("\n"));
    }

    /// Plain text of the file.
    fn paragraphs(&mut self, text: &str) {
        for line in text.split(['\n', '\r']) {
            self.add(escape(line));
        }
    }

    fn note(&mut self, note: Key, stated: bool) {
        self.add(format!("*{}*", sheet::with_reference(note, stated)));
    }

    /// Lean text, whole.
    fn lean(&mut self, text: &str) {
        let fence = "`".repeat(longest_run(text).max(2) + 1);
        self.add(format!("{fence}lean\n{}\n{fence}", text.trim_end()));
    }

    /// Comment of the author: Markdown already. A quote keeps its titles and its open blocks inside.
    /// HTML shows as text: an open tag would hide all that follows.
    fn quote(&mut self, text: &str) {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let text = without_html(text.trim()).replace('\t', "    ");
        let lines = text.lines().map(|line| match line.trim() {
            "" => ">".to_owned(),
            _ => format!("> {line}"),
        });
        self.add(lines.collect::<Vec<_>>().join("\n"));
    }

    fn prose(&mut self, lines: &[Line]) {
        // Level of the item above.
        let mut above: Option<usize> = None;
        for line in lines {
            let text = spans(&line.spans);
            if text.is_empty() {
                // A lone dash would turn the item above into a title.
                continue;
            }
            if !line.bullet {
                above = None;
                self.add(text);
                continue;
            }
            // Two levels at once would read as a block of code.
            let level = above.map_or(0, |above| line.level.min(above + 1));
            let item = format!("{}- {text}", "  ".repeat(level));
            match self.0.last_mut() {
                Some(list) if above.is_some() => {
                    list.push('\n');
                    list.push_str(&item);
                }
                _ => self.add(item),
            }
            above = Some(level);
        }
    }

    fn reading(&mut self, sheet: &Sheet, stated: bool) {
        let Some(reading) = sheet.details.reading(current().code()) else {
            self.note(Key::ListNoReading, stated);
            return;
        };
        self.add(sheet::other_language(reading, code).unwrap_or_default());
        self.prose(&sheet::lines_of(reading));
        self.note(sheet::origin_note(reading.origin), stated);
        if let Some(name) = &reading.reviewed_by {
            self.add(tf(Key::ReadingReviewed, &[("name", &escape(name))]));
        }
    }

    fn terms(&mut self, store: &Store, sheet: &Sheet, full: bool) {
        let lang = current().code();
        let list = &sheet.terms.list;
        let shown = terms_shown(sheet, full);
        self.add(t(Key::TermsHint));
        for term in &list[..shown] {
            let Some(brief) = store.brief(term.id) else {
                continue;
            };
            self.add(format!("### {}", code(&brief.display)));
            let kind = sheet::kind_text(&brief);
            let via = sheet::via_text(store, term, code);
            let module = homonym(&brief);
            self.add(
                [Some(kind), module, via]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(FACTS),
            );
            match best_reading(&term.readings, lang) {
                Some(reading) => self.prose(&sheet::lines_of(reading)),
                None => self.add(t(Key::ListNoReading)),
            }
            if let Some(value) = &term.value {
                self.add(format!("{} {}", t(Key::TermsValue), code(value)));
            }
        }
        match (list.len() - shown, sheet.terms.cut) {
            (0, true) => self.add(t(Key::TermsCut)),
            (0, false) => {}
            (left, true) => self.add(tn(Key::CopyTermsLeftOfMany, left as u64)),
            (left, false) => self.add(tn(Key::CopyTermsLeft, left as u64)),
        }
    }

    /// What the tooltips of the panel say. Signs that stand for the same thing, such as `⟪` and `⟫_`,
    /// go together.
    fn signs(&mut self, store: &Store, found: &[(String, Meaning)]) {
        type Row<'a> = (Vec<&'a str>, Option<Rc<Brief>>, Option<Key>);
        let mut rows: Vec<Row<'_>> = Vec::new();
        for (sign, meaning) in found {
            let (brief, own) = match meaning {
                Meaning::Declaration(mention) => {
                    let Some(brief) = store.brief(mention.id) else {
                        continue;
                    };
                    let own = signs::own_text(sign, &brief.display).filter(|_| brief.external);
                    (Some(brief), own)
                }
                Meaning::Language(key) => (None, Some(*key)),
                Meaning::Condition => continue,
            };
            let id = brief.as_ref().map(|brief| brief.id);
            let same = rows
                .iter()
                .position(|(_, known, text)| known.as_ref().map(|b| b.id) == id && *text == own);
            match same {
                Some(at) => rows[at].0.push(sign.as_str()),
                None => rows.push((vec![sign.as_str()], brief, own)),
            }
        }
        let mut items = Vec::new();
        for (signs, brief, own) in &rows {
            let signs: Vec<String> = signs.iter().map(|sign| code(sign)).collect();
            let told: Vec<String> = match own {
                Some(key) => vec![t(*key).to_owned()],
                None => {
                    let doc = brief
                        .as_ref()
                        .and_then(|brief| brief.library_doc.as_deref());
                    let doc = doc.map_or_else(Vec::new, markup::first_paragraph);
                    let lines = doc.iter().map(|line| spans(&line.spans));
                    lines.filter(|line| !line.is_empty()).collect()
                }
            };
            let mut told = told.into_iter();
            let facts = [
                Some(signs.join(" ")),
                brief.as_ref().map(|brief| code(&brief.display)),
                brief.as_ref().and_then(|brief| homonym(brief)),
                told.next(),
            ];
            let facts: Vec<String> = facts.into_iter().flatten().collect();
            items.push(format!("- {}", facts.join(FACTS)));
            // List that follows the first sentence.
            items.extend(told.map(|line| format!("  - {line}")));
        }
        self.add(t(Key::SignsHint));
        self.add(items.join("\n"));
    }

    /// Steps of the proof, then the library.
    fn links(&mut self, store: &Store, links: &Links, stated: bool, full: bool) {
        self.add(tn(Key::CountSteps, links.steps.len() as u64));
        let most = if full { usize::MAX } else { PAGE };
        self.rows(store, &links.steps, stated, most);
        if links.library.is_empty() {
            return;
        }
        self.add(tn(Key::ListLibrary, links.library.len() as u64));
        self.rows(store, &links.library, stated, most);
    }

    fn rows(&mut self, store: &Store, links: &[Link], stated: bool, most: usize) {
        self.list(links.iter().take(most).filter_map(|link| {
            let brief = store.brief(link.id)?;
            let named = sheet::is_in_statement(link, &brief, stated);
            let facts = [
                Some(code(&brief.display)),
                Some(t(brief.kind_label()).to_owned()),
                homonym(&brief),
                named.then(|| t(Key::ListInStatement).to_owned()),
            ];
            Some(facts.into_iter().flatten().collect::<Vec<_>>().join(FACTS))
        }));
        let left = links.len().saturating_sub(most);
        if left > 0 {
            self.add(tn(Key::CopyLeft, left as u64));
        }
    }
}

/// Between two facts.
const FACTS: &str = " · ";

/// Module of a declaration, when another one has the same name.
fn homonym(brief: &Brief) -> Option<String> {
    let module = code(&brief.module.as_ref()?.name);
    Some(tf(Key::DetailsPlaceNoLine, &[("module", &module)]))
}

fn spans(spans: &[Span]) -> String {
    let mut out = String::new();
    for span in spans {
        match span {
            Span::Lean(text) => {
                if out.ends_with('`') && !out.ends_with("\\`") {
                    // Two fragments that touch would be one.
                    out.push(' ');
                }
                out.push_str(&code(text));
            }
            Span::Text(text) if out.is_empty() => out.push_str(&escape(text)),
            Span::Text(text) => out.push_str(&escape_inside(text)),
        }
    }
    out.trim_end().to_owned()
}

/// Text that starts a line. Its marks show as they are.
fn escape(text: &str) -> String {
    let text = text.trim_start();
    let number = text.trim_start_matches(|c: char| c.is_ascii_digit());
    let opens = text.starts_with(['#', '>', '+', '-']);
    let counts = number.len() < text.len() && number.starts_with(['.', ')']);
    let at = match (opens, counts) {
        (true, _) => 0,
        (_, true) => text.len() - number.len(),
        _ => return escape_inside(text),
    };
    format!("{}\\{}", &text[..at], escape_inside(&text[at..]))
}

fn escape_inside(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    for (at, c) in text.char_indices() {
        let after = &text[at + c.len_utf8()..];
        let marks = match c {
            '\\' | '`' | '*' | '[' | ']' | '<' | '~' | '$' => true,
            // Inside a word, it marks nothing. An address keeps it.
            '_' => {
                let letter = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
                !(letter(text[..at].chars().next_back()) && letter(after.chars().next()))
            }
            // `&lt;`, `&#60;`
            '&' => {
                let name =
                    after.trim_start_matches(|c: char| c == '#' || c.is_ascii_alphanumeric());
                name.len() < after.len() && name.starts_with(';')
            }
            _ => false,
        };
        if marks {
            out.push('\\');
        }
        out.push(if matches!(c, '\n' | '\r') { ' ' } else { c });
    }
    out
}

/// The tags of a Markdown text show as they are written. Code stays the same.
fn without_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    // Marks that opened the block of code.
    let mut fence: Option<&str> = None;
    for line in text.split_inclusive('\n') {
        let start = line.trim_start();
        let run = |mark: char| start.len() - start.trim_start_matches(mark).len();
        let marks = &start[..run('`').max(run('~'))];
        match fence {
            Some(open) => {
                if marks.starts_with(open) && start.trim() == marks {
                    fence = None;
                }
                out.push_str(line);
            }
            None if marks.len() >= 3 => {
                fence = Some(marks);
                out.push_str(line);
            }
            None => out.push_str(&line_without_html(line)),
        }
    }
    out
}

/// `https://example.org>`: a link, not a tag.
fn is_address(text: &str) -> bool {
    let Some((address, _)) = text.split_once('>') else {
        return false;
    };
    let Some((scheme, _)) = address.split_once(':') else {
        return false;
    };
    (2..=32).contains(&scheme.len())
        && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
        && !address.contains(|c: char| c.is_whitespace() || c == '<')
}

fn line_without_html(line: &str) -> String {
    let mut out = String::with_capacity(line.len() + 8);
    let mut rest = line;
    while let Some(c) = rest.chars().next() {
        let run = rest.len() - rest.trim_start_matches('`').len();
        let length = match c {
            '`' => {
                // Up to the run of the same length: a fragment of code.
                let mut end = run;
                loop {
                    let Some(next) = rest[end..].find('`').map(|at| end + at) else {
                        break run;
                    };
                    let after = rest[next..].trim_start_matches('`');
                    end = rest.len() - after.len();
                    if end - next == run {
                        break end;
                    }
                }
            }
            // The next character is escaped already.
            '\\' => 1 + rest[1..].chars().next().map_or(0, char::len_utf8),
            '<' if is_address(&rest[1..]) => 1,
            '<' if rest[1..]
                .starts_with(|c: char| c.is_ascii_alphabetic() || "/!?".contains(c)) =>
            {
                out.push('\\');
                1
            }
            _ => c.len_utf8(),
        };
        out.push_str(&rest[..length]);
        rest = &rest[length..];
    }
    out
}

/// Lean fragment or name on one line.
fn code(text: &str) -> String {
    let text = text.replace(['\n', '\r'], " ");
    if text.is_empty() {
        return text;
    }
    let ticks = "`".repeat(longest_run(&text) + 1);
    let side = |c: char| text.starts_with(c) || text.ends_with(c);
    // One space on each side is dropped by the reader of the Markdown.
    let blank = text.trim().is_empty();
    let pad = if !blank && (side('`') || side(' ')) {
        " "
    } else {
        ""
    };
    format!("{ticks}{pad}{text}{pad}{ticks}")
}

/// Longest run of backticks: a longer one closes nothing inside.
fn longest_run(text: &str) -> usize {
    let runs = text.split(|c| c != '`');
    runs.map(str::len).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use crate::markup;

    fn text(text: &str) -> Span {
        Span::Text(text.into())
    }

    fn blocks(add: impl FnOnce(&mut Page)) -> Vec<String> {
        let mut page = Page::default();
        add(&mut page);
        page.0
    }

    #[test]
    fn a_list_and_the_text_around_it_stay_apart() {
        let lines = markup::parse("Soit `n`.\nOn suppose :\n- `a`\n  - `b`\n- `c`\nAlors `d`.");
        assert_eq!(
            blocks(|page| page.prose(&lines)),
            [
                "Soit `n`.",
                "On suppose :",
                "- `a`\n  - `b`\n- `c`",
                "Alors `d`."
            ]
        );
    }

    #[test]
    fn a_list_never_starts_too_deep() {
        let lines = markup::parse("    - `a`\n        - `b`\n- `c`\n      - `d`");
        assert_eq!(
            blocks(|page| page.prose(&lines)),
            ["- `a`\n  - `b`\n- `c`\n  - `d`"]
        );
        let lines = markup::parse("- `a`\n  - \n  - `b`\n-  \n    - `c`");
        assert_eq!(
            blocks(|page| page.prose(&lines)),
            ["- `a`\n  - `b`\n    - `c`"],
            "an empty item is left out"
        );
    }

    #[test]
    fn code_keeps_its_backticks_and_its_spaces() {
        for (lean, expected) in [
            ("a + b", "`a + b`"),
            ("a ` b", "``a ` b``"),
            ("``x", "``` ``x ```"),
            (" a ", "`  a  `"),
            ("a\nb", "`a b`"),
            (" ", "` `"),
            ("", ""),
        ] {
            assert_eq!(code(lean), expected, "{lean:?}");
        }
    }

    #[test]
    fn a_lean_block_is_longer_than_what_it_holds() {
        assert_eq!(blocks(|p| p.lean("a\n  b\n")), ["```lean\na\n  b\n```"]);
        assert_eq!(
            blocks(|p| p.lean("a\n````\nb")),
            ["`````lean\na\n````\nb\n`````"]
        );
    }

    #[test]
    fn marks_in_a_text_show_as_they_are() {
        for (plain, expected) in [
            ("a * b_c [d] <e> $x$", "a \\* b_c \\[d\\] \\<e> \\$x\\$"),
            ("_a_ _", "\\_a\\_ \\_"),
            ("R&D &lt; &#60; & &;", "R&D \\&lt; \\&#60; & &;"),
            ("https://a.org/b_c?d=1&e=2", "https://a.org/b_c?d=1&e=2"),
            ("# titre", "\\# titre"),
            ("- 1", "\\- 1"),
            ("+ 1", "\\+ 1"),
            ("> a", "\\> a"),
            ("12. a", "12\\. a"),
            ("1) a", "1\\) a"),
            ("12 a. b - c # d > e", "12 a. b - c # d > e"),
            ("  a", "a"),
        ] {
            assert_eq!(escape(plain), expected, "{plain}");
        }
        assert_eq!(
            spans(&[Span::Lean("a".into()), text(" - b * "), text("1. ")]),
            "`a` - b \\* 1."
        );
        let (a, b) = (Span::Lean("a".into()), Span::Lean("b".into()));
        assert_eq!(spans(&[a, b]), "`a` `b`", "two fragments");
    }

    #[test]
    fn the_comment_of_the_author_stays_in_its_quote() {
        let doc = "\n# Title\r\n\r\n```\n  open\n\nend\rlast\n";
        assert_eq!(
            blocks(|page| page.quote(doc)),
            ["> # Title\n>\n> ```\n>   open\n>\n> end\n> last"]
        );
        assert!(blocks(|page| page.quote(" \n")).is_empty());
    }

    #[test]
    fn html_in_a_comment_shows_as_text() {
        for (doc, expected) in [
            ("a <!-- b", "a \\<!-- b"),
            ("<style>\n</div> <?x", "\\<style>\n\\</div> \\<?x"),
            ("a < b <= c <é>", "a < b <= c <é>"),
            // Code shows what it holds.
            ("`x<y` ``a`<b`` <i>", "`x<y` ``a`<b`` \\<i>"),
            ("```\n<a>\n````\n<b>", "```\n<a>\n````\n\\<b>"),
            ("~~~\n```\n<a>\n~~~\n<b>", "~~~\n```\n<a>\n~~~\n\\<b>"),
            ("a ` <b>", "a ` \\<b>"),
            ("<https://a.org/b>: <a:b c>", "<https://a.org/b>: \\<a:b c>"),
            ("<b title='x:y'>", "\\<b title='x:y'>"),
            ("\\<b> \\\\<b> é\\", "\\<b> \\\\\\<b> é\\"),
        ] {
            assert_eq!(without_html(doc), expected, "{doc:?}");
        }
    }

    /// They go to the copy without being escaped.
    #[test]
    fn texts_of_the_catalogues_hold_no_mark() {
        for lang in Lang::all() {
            for key in Key::ALL {
                // Buttons of the canvas.
                if matches!(key, Key::NodeMore) {
                    continue;
                }
                for line in lang.t(*key).lines() {
                    assert_eq!(escape(line), line.trim_start(), "{key:?}");
                }
            }
        }
    }

    #[test]
    fn the_usual_copy_says_what_the_declaration_says() {
        let mut choice = Choice::default();
        assert!(choice.has(Section::Reading) && choice.has(Section::Statement));
        assert!(!choice.has(Section::UsedBy) && !choice.full);
        *choice.tick(Section::UsedBy) = true;
        assert!(choice.has(Section::UsedBy) && !choice.has(Section::Uses));
        choice.tick_all(false);
        assert!(Section::ALL.iter().all(|section| !choice.has(*section)));
    }
}
