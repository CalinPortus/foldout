//! Markup of `summary.text`, see docs/format.md.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// Nesting level of a list item, 0 for the first level and for plain lines.
    pub level: usize,
    pub bullet: bool,
    pub spans: Vec<Span>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Span {
    Text(String),
    Lean(String),
}

pub fn parse(text: &str) -> Vec<Line> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let body = line.trim_start_matches(' ');
            let indent = line.len() - body.len();
            let (bullet, body) = match body.strip_prefix("- ") {
                Some(rest) => (true, rest),
                None => (false, body),
            };
            Line {
                level: indent / 2,
                bullet,
                spans: spans(body.trim_end()),
            }
        })
        .collect()
}

/// Docstring: Markdown, broken at 100 columns by its author. Joins the lines of a paragraph.
pub fn parse_doc(text: &str) -> Vec<Line> {
    let text = &without_codes(text);
    let mut out: Vec<String> = Vec::new();
    let mut paragraph = false;
    let mut code = false;
    let table = text.lines().any(is_rule);
    for line in text.lines() {
        if table && !code && line.trim().starts_with('|') {
            if !is_rule(line) {
                let cells = line.trim().trim_matches('|').split('|').map(str::trim);
                let cells: Vec<&str> = cells.filter(|cell| !cell.is_empty()).collect();
                out.push(format!("- {}", cells.join(" · ")));
            }
            paragraph = false;
            continue;
        }
        if line.trim_start().starts_with("```") {
            code = !code;
            paragraph = false;
            continue;
        }
        if code {
            // A backtick would end the fragment.
            if !line.trim().is_empty() && !line.contains('`') {
                out.push(format!("`{}`", line.trim_end()));
            }
            continue;
        }
        let line = line.trim();
        let item = line.strip_prefix("* ").or(line.strip_prefix("- "));
        match (item, out.last_mut()) {
            _ if line.is_empty() => paragraph = false,
            // `1. `: the number stays, it is the mark of the item.
            (None, last) if follows(line, last.as_ref().map(|last| last.as_str())) => {
                out.push(line.to_owned());
                paragraph = true;
            }
            (Some(item), _) => {
                out.push(format!("- {item}"));
                paragraph = true;
            }
            (None, Some(last)) if paragraph => {
                last.push(' ');
                last.push_str(line);
            }
            _ => {
                out.push(line.trim_start_matches('#').trim_start().to_owned());
                paragraph = true;
            }
        }
    }
    let mut lines = parse(&out.join("\n"));
    for line in &mut lines {
        for text in texts(&mut line.spans) {
            // `\*` is a star to show, not a mark.
            let marks = text.replace("\\*", STAR).replace("**", "");
            // Bold marks carry nothing here, and nothing opens a link.
            *text = without_links(&marks);
        }
        drop_emphasis(&mut line.spans, '*');
        drop_emphasis(&mut line.spans, '_');
        for text in texts(&mut line.spans) {
            *text = without_dollars(&text.replace(STAR, "*"));
        }
    }
    lines
}

/// Start of a long Markdown text: its titles, then its first paragraph up to the end of a sentence.
/// A formula or a list can come before that end. All of it when the rest is short.
pub fn opening(text: &str) -> &str {
    let text = text.trim_end();
    let mut end = 0;
    // Last line of the paragraph, once there is one.
    let mut last = None;
    for line in text.split_inclusive('\n') {
        let bare = line.trim();
        if bare.is_empty() {
            if last.is_some_and(ends_a_sentence) {
                break;
            }
        } else if !is_title(bare) {
            last = Some(bare);
        }
        end += line.len();
    }
    // A cut that hides little is not worth a click.
    match text.len() - end > 200 {
        true => text[..end].trim_end(),
        false => text,
    }
}

fn ends_a_sentence(line: &str) -> bool {
    let line = line.trim_end_matches(['*', '_', ')', '"', '`']);
    line.ends_with(['.', '!', '?'])
}

/// The title that a long text starts with. `None` when the text is short enough to show whole.
pub fn title_alone(text: &str) -> Option<&str> {
    let first = text.trim_start().lines().next()?;
    (is_title(first) && opening(text).len() < text.trim_end().len()).then_some(first)
}

/// `# Title`, `## Title`.
fn is_title(line: &str) -> bool {
    let words = line.trim_start_matches('#');
    words.len() < line.len() && words.starts_with(' ')
}

/// Parts of a long Markdown text: title if any, then what is under it.
pub fn parts(text: &str) -> Vec<(Option<String>, Vec<Line>)> {
    let mut parts: Vec<(Option<String>, String)> = vec![(None, String::new())];
    let mut code = false;
    for line in text.lines() {
        code ^= line.trim_start().starts_with("```");
        if !code && is_title(line.trim()) {
            let words: Vec<String> = parse_doc(line).iter().map(plain).collect();
            parts.push((Some(words.join(" ")), String::new()));
        } else if let Some((_, body)) = parts.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    let parts = parts
        .into_iter()
        .map(|(title, body)| (title, parse_doc(&body)));
    parts
        .filter(|(title, body)| title.is_some() || !body.is_empty())
        .collect()
}

/// `|---|:-:|`: line under the head of a table.
fn is_rule(line: &str) -> bool {
    let line = line.trim();
    line.starts_with('|') && line.contains("--") && line.chars().all(|c| "|-: ".contains(c))
}

/// First paragraph of a docstring, with the list or the code that follows it. Without the sentences
/// that send the reader to a text that is not there.
pub fn first_paragraph(text: &str) -> Vec<Line> {
    let mut lines = parse_doc(text);
    let mut kept = lines.len().min(1);
    if kept > 0 && ends_with_colon(&lines[0]) {
        kept += 1;
        // The whole block.
        while kept > 1 && lines.get(kept).is_some_and(is_code) && is_code(&lines[kept - 1]) {
            kept += 1;
        }
    }
    while let Some(line) = lines.get(kept)
        && (line.bullet || item_number(&plain(line)).is_some())
    {
        kept += 1;
    }
    lines.truncate(kept);
    for line in &mut lines {
        for text in texts(&mut line.spans) {
            *text = without_references(text);
        }
        line.spans
            .retain(|span| !matches!(span, Span::Text(text) if text.is_empty()));
    }
    lines.retain(|line| !line.spans.is_empty());
    lines
}

/// Line of a code block.
fn is_code(line: &Line) -> bool {
    !line.bullet && matches!(line.spans.as_slice(), [Span::Lean(_)])
}

fn plain(line: &Line) -> String {
    let text = |span: &Span| match span {
        Span::Text(text) | Span::Lean(text) => text.clone(),
    };
    line.spans.iter().map(text).collect()
}

/// `2` for `2. text`.
fn item_number(line: &str) -> Option<u32> {
    let (number, _) = line.split_once(". ")?;
    let is_number = !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
    is_number.then(|| number.parse().ok()).flatten()
}

/// `line` starts a numbered list, or goes on with the one of `last`. The end of a sentence can start
/// a line too: `is at most` / `2. Then`.
fn follows(line: &str, last: Option<&str>) -> bool {
    let before = last.and_then(item_number).unwrap_or(0);
    item_number(line).is_some_and(|number| number == before + 1)
}

/// Without the keys to type a sign in an editor: ``(typed as `\|`)``, ``(`⊤`, `\top`)``.
fn without_codes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("`\\") {
        let code = &rest[at + 1..];
        let end = code.find(['`', ' ', '\n']).filter(|&end| end > 1);
        let Some(end) = end.filter(|&end| code[end..].starts_with('`')) else {
            out.push_str(&rest[..at + 1]);
            rest = code;
            continue;
        };
        out.push_str(&rest[..at]);
        let after = &code[end + 1..];
        let before = out.strip_suffix("typed as ").unwrap_or(&out);
        let (cut, skipped) = if let Some(before) = before.strip_suffix(", ") {
            (before.len(), 0)
        } else if let (Some(before), true) = (before.strip_suffix(" ("), after.starts_with(')')) {
            (before.len(), 1)
        } else {
            // Part of a sentence: `can be typed with`.
            out.push_str(&rest[at..at + end + 2]);
            (out.len(), 0)
        };
        out.truncate(cut);
        rest = &after[skipped..];
    }
    out + rest
}

/// `$X_n$` becomes `X_n`.
fn without_dollars(text: &str) -> String {
    let parts: Vec<&str> = text.split('$').collect();
    let is_formula = |part: &&str| {
        !part.is_empty() && !part.starts_with(' ') && !part.ends_with(' ') && !part.contains('\\')
    };
    // One part of two is between two marks.
    let paired = parts.len() % 2 == 1 && parts.iter().skip(1).step_by(2).all(is_formula);
    if paired {
        parts.concat()
    } else {
        text.to_owned()
    }
}

fn without_references(text: &str) -> String {
    const STARTS: [&str; 5] = [
        "See the rest of this docstring",
        "For more information",
        "See note [",
        "See Note [",
        "See also note [",
    ];
    let mut out = text.to_owned();
    for start in STARTS {
        while let Some(at) = out.find(start) {
            let end = out[at..].find(". ").map_or(out.len(), |end| at + end + 2);
            out.replace_range(at..end, "");
            if at == out.len() {
                out.truncate(out.trim_end().len());
            }
        }
    }
    out
}

fn ends_with_colon(line: &Line) -> bool {
    match line.spans.last() {
        Some(Span::Text(text)) => text.trim_end().ends_with(':'),
        _ => false,
    }
}

/// Stands for an escaped star while the marks are removed. Private use: no text holds it.
const STAR: &str = "\u{e000}";

fn texts(spans: &mut [Span]) -> impl Iterator<Item = &mut String> {
    spans.iter_mut().filter_map(|span| match span {
        Span::Text(text) => Some(text),
        Span::Lean(_) => None,
    })
}

/// `*word*` becomes `word`, also around a Lean fragment. Same for another `mark`.
/// A star with a space on its inner side, or without a second one, stays: `a * b`, `C*-algebra`.
fn drop_emphasis(spans: &mut Vec<Span>, mark: char) {
    // A Lean fragment counts as a letter.
    const LEAN: char = 'x';
    // Span and offset of the last mark that opens.
    let mut open: Option<(usize, usize)> = None;
    let mut marks: Vec<(usize, usize)> = Vec::new();
    for (i, span) in spans.iter().enumerate() {
        let Span::Text(text) = span else { continue };
        for (at, _) in text.match_indices(mark) {
            let before = text[..at].chars().next_back();
            let before = before.or((i > 0).then_some(LEAN));
            let after = text[at + 1..].chars().next();
            let after = after.or((i + 1 < spans.len()).then_some(LEAN));
            let letter = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
            if letter(after) && !letter(before) {
                open = Some((i, at));
            } else if !letter(after)
                && before.is_some_and(|c| !c.is_whitespace())
                && let Some(start) = open.take()
            {
                marks.extend([start, (i, at)]);
            }
        }
    }
    // From the end: the offsets that remain stay right.
    for (i, at) in marks.into_iter().rev() {
        if let Span::Text(text) = &mut spans[i] {
            text.remove(at);
        }
    }
    spans.retain(|span| !matches!(span, Span::Text(text) if text.is_empty()));
}

/// `[text](address)` becomes `text`.
fn without_links(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let link = rest[open..].find("](").and_then(|middle| {
            let end = rest[open + middle..].find(')')?;
            let words = &rest[open + 1..open + middle];
            (!words.contains('[')).then_some((words, open + middle + end + 1))
        });
        let (words, next) = link.unwrap_or(("[", open + 1));
        out.push_str(&rest[..open]);
        out.push_str(words);
        rest = &rest[next..];
    }
    out + rest
}

fn spans(text: &str) -> Vec<Span> {
    let parts: Vec<&str> = text.split('`').collect();
    // An even number of parts means an unpaired backtick: keep it as text.
    let paired = if parts.len().is_multiple_of(2) {
        parts.len() - 2
    } else {
        parts.len()
    };
    let mut out = Vec::new();
    for (i, part) in parts[..paired].iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        out.push(if i % 2 == 0 {
            Span::Text((*part).to_owned())
        } else {
            Span::Lean((*part).to_owned())
        });
    }
    if paired < parts.len() {
        out.push(Span::Text(parts[paired..].join("`")));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(s: &str) -> Span {
        Span::Text(s.into())
    }
    fn lean(s: &str) -> Span {
        Span::Lean(s.into())
    }

    #[test]
    fn plain_lines_and_nested_items() {
        let lines = parse("Soit `n : ℕ`.\nAlors :\n- `a`\n  - et `b`, `c`\n\nFin.");
        assert_eq!(lines.len(), 5);
        assert_eq!(lines[0].spans, [text("Soit "), lean("n : ℕ"), text(".")]);
        assert!(!lines[1].bullet);
        assert_eq!((lines[2].level, lines[2].bullet), (0, true));
        assert_eq!((lines[3].level, lines[3].bullet), (1, true));
        assert_eq!(
            lines[3].spans,
            [text("et "), lean("b"), text(", "), lean("c")]
        );
    }

    #[test]
    fn unpaired_backtick_stays_text() {
        assert_eq!(parse("a `b")[0].spans, [text("a `b")]);
        assert_eq!(parse("`x` and ` y")[0].spans, [lean("x"), text(" and ` y")]);
    }

    #[test]
    fn docstrings_are_joined() {
        let lines = parse_doc("# Title\n\nFirst line of `a`\ngoes on.\n\n* one\n  more\n* two\n");
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[0].spans, [text("Title")]);
        assert_eq!(
            lines[1].spans,
            [text("First line of "), lean("a"), text(" goes on.")]
        );
        assert_eq!(
            (lines[2].bullet, &lines[2].spans),
            (true, &vec![text("one more")])
        );
    }

    #[test]
    fn a_long_text_starts_with_its_first_paragraph() {
        let rest = "word ".repeat(60);
        let cut = |start: &str| opening(&format!("{start}\n\n{rest}")).to_owned();
        for start in [
            "# Title\n\nFirst\nparagraph.",
            "# Title\n## Part\nFirst.",
            "First.",
            "Three things:\n\n* one\n* two.",
            "So\n\n`a = b`,\n\nwhich ends (here).",
        ] {
            assert_eq!(cut(start), start);
        }
        assert_eq!(
            opening("# Title\n\nFirst.\n\nEnd.\n"),
            "# Title\n\nFirst.\n\nEnd."
        );
        assert_eq!(opening("# Title"), "# Title");
        assert_eq!(opening(""), "");
        assert_eq!(
            title_alone(&format!("# Title\n\nFirst.\n\n{rest}")),
            Some("# Title")
        );
        assert_eq!(title_alone(&format!("First.\n\n{rest}")), None);
        assert_eq!(title_alone("# Title\n\nFirst."), None);
    }

    #[test]
    fn a_table_becomes_a_list() {
        let lines = parse_doc("Letters:\n| letter | is |\n| --- | :-: |\n| `q` | a prime |\nEnd.");
        let shown: Vec<(bool, String)> = lines.iter().map(|l| (l.bullet, plain(l))).collect();
        let row = |text: &str| (true, text.to_owned());
        assert_eq!(shown[1..3], [row("letter · is"), row("q · a prime")]);
        assert_eq!((shown.len(), shown[3].1.as_str()), (4, "End."));
        // Absolute values.
        assert_eq!(parse_doc("so\n|a| + |b|").len(), 1);
    }

    #[test]
    fn a_long_text_is_cut_at_its_titles() {
        let parts = parts("Start.\n\n# The `abc` part\n\n```\n# code\n```\n## Empty\n#hash");
        let titles: Vec<Option<&str>> = parts.iter().map(|(t, _)| t.as_deref()).collect();
        assert_eq!(titles, [None, Some("The abc part"), Some("Empty")]);
        assert_eq!(parts[0].1[0].spans, [text("Start.")]);
        assert_eq!(parts[1].1[0].spans, [lean("# code")]);
    }

    #[test]
    fn bold_marks_of_docstrings_are_dropped() {
        let lines = parse_doc("The **infinitude** of `a ** b`.");
        assert_eq!(
            lines[0].spans,
            [text("The infinitude of "), lean("a ** b"), text(".")]
        );
    }

    #[test]
    fn single_stars_of_docstrings_are_dropped_in_pairs() {
        let shown = |doc: &str| parse_doc(doc).remove(0).spans;
        for (doc, expected) in [
            (
                "then a and b are *equal*, meaning",
                "then a and b are equal, meaning",
            ),
            ("*Ex falso* for negation", "Ex falso for negation"),
            (
                "*Warning:* a *quasi-metric* or *semi-metric*.",
                "Warning: a quasi-metric or semi-metric.",
            ),
            ("a ***very*** strong word", "a very strong word"),
            (
                "a \\*-ring, with the trivial \\*-structure.",
                "a *-ring, with the trivial *-structure.",
            ),
            // Not marks.
            ("a * b * c and 2*x*y", "a * b * c and 2*x*y"),
            ("a C*-algebra and a *-ring", "a C*-algebra and a *-ring"),
            ("one *star alone", "one *star alone"),
        ] {
            assert_eq!(shown(doc), [text(expected)], "{doc}");
        }
        assert_eq!(
            shown("the *map `f * g` here* and `*p*`"),
            [
                text("the map "),
                lean("f * g"),
                text(" here and "),
                lean("*p*")
            ]
        );
        assert_eq!(shown("*`f`* only"), [lean("f"), text(" only")]);
        assert_eq!(parse_doc("* one *item*\n* two").len(), 2);
    }

    #[test]
    fn code_blocks_and_links_of_docstrings() {
        let doc = "Example:\n```\nexample : a := b\n```\nSee [the *book*](https://x.org/a_b#c), `[1]` and [2].";
        let lines = parse_doc(doc);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[1].spans, [lean("example : a := b")]);
        assert_eq!(
            lines[2].spans,
            [text("See the book, "), lean("[1]"), text(" and [2].")]
        );
        assert_eq!(without_links("a [b [c](d) e"), "a [b c e");
    }

    #[test]
    fn marks_of_a_formula_and_of_an_editor_are_dropped() {
        let shown = |doc: &str| plain(&parse_doc(doc)[0]);
        for (doc, expected) in [
            (
                "the monomial $X_n$ and $[a, b]$.",
                "the monomial X_n and [a, b].",
            ),
            (
                "the class of _subsingleton_ types",
                "the class of subsingleton types",
            ),
            ("a_b and _c, _d e", "a_b and _c, _d e"),
            ("costs $1 or $2", "costs $1 or $2"),
            ("$a \\in s$ holds", "$a \\in s$ holds"),
            ("`a ∣ b` (typed as `\\|`) means", "a ∣ b means"),
            ("The top (`⊤`, `\\top`) element", "The top (⊤) element"),
            ("denoted `•` (`\\bu`)", "denoted •"),
            ("enter it by typing `\\t`.", "enter it by typing \\t."),
            (
                "the spelling of `\\` in names",
                "the spelling of \\ in names",
            ),
            ("one `\\ alone", "one `\\ alone"),
        ] {
            assert_eq!(shown(doc), expected);
        }
    }

    #[test]
    fn empty_text() {
        assert!(parse("").is_empty());
        assert!(parse("\n \n").is_empty());
    }

    #[test]
    fn the_first_paragraph_goes_to_the_end_of_its_list() {
        let shown = |doc: &str| -> Vec<String> {
            let text = |span: Span| match span {
                Span::Text(text) | Span::Lean(text) => text,
            };
            let lines = first_paragraph(doc).into_iter();
            lines
                .map(|line| line.spans.into_iter().map(text).collect())
                .collect()
        };
        assert_eq!(shown("One `a`\ntwo.\n\nThree."), ["One a two."]);
        assert_eq!(shown("# Title\n\nText."), ["Title"]);
        assert_eq!(
            shown("Two cases:\n* one\n* two\n\nThe end."),
            ["Two cases:", "one", "two"]
        );
        assert_eq!(
            shown("Of the form:\n\n```\na / b\n```\nThe end."),
            ["Of the form:", "a / b"]
        );
        assert_eq!(
            shown("Example:\n```\na\nb\n```\nThe end."),
            ["Example:", "a", "b"]
        );
        assert_eq!(shown("Alone:"), ["Alone:"]);
        assert_eq!(
            shown("One of these holds.\n1. first\n   part\n2. second\n\nThe end."),
            ["One of these holds.", "1. first part", "2. second"]
        );
        assert_eq!(shown("It is at most\n2. Then"), ["It is at most 2. Then"]);
        // Nothing to see there.
        assert_eq!(
            shown("Easy to abuse. See the rest of this\ndocstring for details."),
            ["Easy to abuse."]
        );
        assert_eq!(
            shown("It holds. See note [a b]. It ends."),
            ["It holds. It ends."]
        );
        assert_eq!(
            shown("Not.\nFor more information: [Logic](https://a.b/c.d)"),
            ["Not."]
        );
        assert_eq!(shown("See Note [a b]."), [""; 0]);
        assert!(shown("").is_empty());
    }
}
