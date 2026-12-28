//! Source text of the declarations, read from a checkout of the proof.

use crate::fold::Decl;
use crate::import::parent;
use crate::jsonl::Kind;
use anyhow::{Context, Result, bail};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Default, PartialEq)]
pub struct Sources {
    /// Text of each declaration, by position in the input.
    pub texts: Vec<Option<String>>,
    /// Module → text at the top of its file.
    pub files: BTreeMap<String, String>,
    /// Declarations with a line range whose file was not found.
    pub without_file: usize,
    /// Declarations whose range ends after the last line: the checkout is another version.
    pub out_of_range: usize,
}

/// Reads the lines of `dir/<module path>.lean` for each project declaration.
/// Rules: `docs/format.md`, "Source text".
pub fn collect(dir: &Path, decls: &[Decl]) -> Result<Sources> {
    if !dir.is_dir() {
        bail!("source folder not found: {}", dir.display());
    }
    let mut sources = Sources {
        texts: vec![None; decls.len()],
        ..Sources::default()
    };
    let mut by_module: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, decl) in decls.iter().enumerate() {
        if !decl.external && range(decl).is_some() {
            by_module.entry(&decl.module).or_default().push(i);
        }
    }
    let parts = parts_of_types(decls);
    // Ranges of the constructors, with their type.
    let constructors: HashSet<(usize, Range)> = parts
        .iter()
        .filter(|(i, _)| decls[**i].kind == Kind::Ctor)
        .filter_map(|(&i, part)| Some((part.owner, range(&decls[i])?)))
        .collect();
    for (module, members) in by_module {
        let path = module_path(module)
            .map(|p| dir.join(p))
            .filter(|p| p.is_file());
        let Some(path) = path else {
            sources.without_file += members.len();
            continue;
        };
        let bytes =
            std::fs::read(&path).with_context(|| format!("cannot read {}", path.display()))?;
        let text = String::from_utf8_lossy(&bytes);
        if let Some(doc) = file_doc(&text) {
            sources.files.insert(module.to_owned(), doc);
        }
        let lines: Vec<&str> = text.lines().collect();
        let read = |(line, end): Range| Some(lines.get(line - 1..end)?.join("\n"));
        for i in members {
            let Some(own) = range(&decls[i]) else {
                continue;
            };
            let Some(mut text) = read(own) else {
                sources.out_of_range += 1;
                continue;
            };
            if let Some(part) = parts.get(&i) {
                let header = part.constructor || constructors.contains(&(part.owner, own));
                let range = if header || is_cut(&text) {
                    part.whole
                } else {
                    (own.0, end_of_field(&lines, own, part.whole.1))
                };
                text = read(range).unwrap_or(text);
            }
            sources.texts[i] = (!only_attributes(&text)).then_some(text);
        }
    }
    Ok(sources)
}

/// First and last line, 1-based.
type Range = (usize, usize);

fn range(decl: &Decl) -> Option<Range> {
    let (line, end) = (decl.line? as usize, decl.end_line? as usize);
    (end >= line).then_some((line, end))
}

/// A declaration written inside the text of a type.
struct Part {
    /// Position of the type.
    owner: usize,
    /// Lines of the type.
    whole: Range,
    /// A constructor, or a helper made from one: `mk.noConfusion`. Otherwise a field.
    constructor: bool,
}

fn parts_of_types(decls: &[Decl]) -> HashMap<usize, Part> {
    let index = decls.iter().enumerate();
    let index: HashMap<&str, usize> = index.map(|(i, d)| (d.name.as_str(), i)).collect();
    let find = |decl: &Decl| {
        let (line, end) = range(decl)?;
        let mut owner = parent(&decl.name, &index)?;
        let mut constructor = decl.kind == Kind::Ctor;
        if decls[owner].kind == Kind::Ctor {
            owner = parent(&decls[owner].name, &index)?;
            constructor = true;
        }
        let whole = range(&decls[owner])?;
        let inside = decls[owner].kind == Kind::Inductive
            && decls[owner].module == decl.module
            && whole.0 <= line
            && end <= whole.1;
        inside.then_some(Part {
            owner,
            whole,
            constructor,
        })
    };
    let found = decls.iter().enumerate();
    found.filter_map(|(i, d)| Some((i, find(d)?))).collect()
}

/// Lean can give the first line of a field only. The next lines belong to it while they are
/// indented deeper. `last`: last line of the type.
fn end_of_field(lines: &[&str], (line, mut end): Range, last: usize) -> usize {
    let indent = |line: &str| line.len() - line.trim_start().len();
    let first = indent(lines[line - 1]);
    let deeper = |line: &&str| !line.trim().is_empty() && indent(line) > first;
    while end < last && lines.get(end).is_some_and(deeper) {
        end += 1;
    }
    end
}

/// The proof that a field has by default starts on the next line.
fn is_cut(text: &str) -> bool {
    let text = text.trim_end();
    text.ends_with(":=") || text.split_whitespace().next_back() == Some("by")
}

/// Nothing but attributes and comments: Lean made the declaration from another one, as with
/// `@[to_additive]`.
fn only_attributes(text: &str) -> bool {
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        let end = if rest.starts_with("@[") {
            closing_bracket(rest)
        } else if let Some(end) = comment(rest) {
            end
        } else {
            return false;
        };
        rest = rest[end..].trim_start();
    }
    true
}

/// The `/-! … -/` comments at the top. Rules: `docs/format.md`, "Text of a file".
fn file_doc(text: &str) -> Option<String> {
    let mut docs: Vec<&str> = Vec::new();
    let mut rest = text.trim_start_matches('\u{feff}').trim_start();
    // A `namespace` or the like was met: what follows can be about a part.
    let mut opened = false;
    while !rest.is_empty() {
        let end = if let Some(end) = comment(rest) {
            let inner = rest[..end].strip_prefix("/-!");
            // An open comment is not a text to show.
            if let Some(doc) = inner.and_then(|doc| doc.strip_suffix("-/")) {
                let doc = doc.trim();
                if !only_titles(doc) && (!opened || doc.starts_with("# ")) {
                    docs.push(doc);
                }
            }
            end
        } else {
            let end = rest.find('\n').unwrap_or(rest.len());
            match before_code(&rest[..end]) {
                Some(Before::File) => {}
                Some(Before::Part) => opened = true,
                None => break,
            }
            end
        };
        rest = rest[end..].trim_start();
    }
    (!docs.is_empty()).then(|| docs.join("\n\n").replace("\r\n", "\n"))
}

/// Nothing but titles: a mark in the file, not an explanation.
fn only_titles(doc: &str) -> bool {
    let mut lines = doc.lines().map(str::trim);
    lines.all(|line| line.is_empty() || line.trim_start_matches('#').starts_with(' '))
}

/// Line that comes before the first declaration.
enum Before {
    /// Import, or section of the whole file.
    File,
    /// `namespace` and the like.
    Part,
}

/// `None`: the code starts here.
fn before_code(line: &str) -> Option<Before> {
    let line = line.split("--").next().unwrap_or_default();
    let mut words = line.split_whitespace().peekable();
    while words
        .next_if(|w| ["@[expose]", "public", "private", "meta", "noncomputable"].contains(w))
        .is_some()
    {}
    match words.next()? {
        "import" => Some(Before::File),
        "module" | "prelude" | "section" => words.next().is_none().then_some(Before::File),
        // `open X in` is a part of a declaration.
        "namespace" | "universe" | "open" | "set_option" if !line.trim_end().ends_with(" in") => {
            Some(Before::Part)
        }
        _ => None,
    }
}

/// Length of the comment at the start of `text`. An open comment goes to the end.
fn comment(text: &str) -> Option<usize> {
    if text.starts_with("--") {
        return Some(text.find('\n').unwrap_or(text.len()));
    }
    if !text.starts_with("/-") {
        return None;
    }
    let (mut depth, mut at) = (0usize, 0);
    while let Some(first) = text[at..].chars().next() {
        let rest = &text[at..];
        if rest.starts_with("/-") {
            depth += 1;
            at += 2;
        } else if rest.starts_with("-/") {
            depth -= 1;
            at += 2;
            if depth == 0 {
                break;
            }
        } else {
            at += first.len_utf8();
        }
    }
    Some(at)
}

/// Length of `@[…]`, comments and strings inside included.
fn closing_bracket(text: &str) -> usize {
    let (mut depth, mut at) = (0usize, 0);
    let mut string = false;
    while let Some(first) = text[at..].chars().next() {
        if !string && let Some(end) = comment(&text[at..]) {
            at += end;
            continue;
        }
        at += first.len_utf8();
        match first {
            '\\' if string => at += text[at..].chars().next().map_or(0, char::len_utf8),
            '"' => string = !string,
            '[' if !string => depth += 1,
            ']' if !string => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
    }
    at
}

/// `A.«b-c».D` → `A/b-c/D.lean`. `None` when a component could leave the source folder.
fn module_path(module: &str) -> Option<PathBuf> {
    let mut path = PathBuf::new();
    for component in crate::names::components(module) {
        let name = component.trim_start_matches('«').trim_end_matches('»');
        let unsafe_name =
            name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\', ':', '\0']);
        if unsafe_name {
            return None;
        }
        path.push(name);
    }
    path.as_mut_os_string().push(".lean");
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_without_a_declaration() {
        for text in [
            "@[to_additive]",
            "@[to_additive (attr := simp)]",
            "@[default_instance high, to_additive toSMul]",
            "@[to_additive /-- Sum of [a. -/]\n/-- Product. /- inner -/ of a -/",
            "@[to_additive \"a ] \\\" b\"] -- note",
            "@[simp]\n@[to_additive\n  /-- Cut here.",
            "",
        ] {
            assert!(only_attributes(text), "{text}");
        }
        for text in [
            "@[mk_iff] class C : Prop",
            "@[simp] theorem a : b[0] = 1 := by",
            "instance : Preorder ℕ := inferInstance",
            "/-- Doc. -/\ndef a := 1",
            "attribute [to_additive] a",
        ] {
            assert!(!only_attributes(text), "{text}");
        }
        assert!(is_cut("  h : a = b := by "));
        assert!(is_cut("  h : a = b :="));
        assert!(!is_cut("  h : a = standby"));
    }

    #[test]
    fn text_at_the_top_of_a_file() {
        let doc = |text| file_doc(text);
        let found = |text: &str| Some(text.to_owned());
        let start = "/- Copyright. -/\nmodule\n\npublic import A.B -- why\nimport all C\n";
        let text = format!("{start}\n/-!\n# Title\n\nBody /- inner -/ `x`.\n-/\n\nopen Nat\n");
        assert_eq!(doc(&text), found("# Title\n\nBody /- inner -/ `x`."));
        let two = "import A\n/-! One. -/\n-- note\n/-! Two. -/\ntheorem a : b\n/-! Three. -/";
        assert_eq!(doc(two), found("One.\n\nTwo."));
        let section = "module\n@[expose] public section\nnoncomputable section\n/-! Text. -/";
        assert_eq!(doc(section), found("Text."));
        // After a `namespace`: a title of the first level is about the file.
        let named = "import A\nnamespace A\nopen B C\nuniverse u\n/-! # File\n\nText. -/";
        assert_eq!(doc(named), found("# File\n\nText."));
        // The title of a part is not a text.
        let part = "/-! # File\n\nText. -/\n\n/-! ### Part -/\nsection Part";
        assert_eq!(doc(part), found("# File\n\nText."));
        for none in [
            "",
            "/-! # Title\n\n## Part -/",
            "namespace A\n/-! ## Part\n\nText. -/",
            "open A in\n/-! # File\n\nText. -/",
            "import A\ntheorem a : b\n/-! ### Part -/",
            "/-- Doc of a declaration. -/\ndef a := 1",
            "section Part\n/-! Of the part. -/",
            "/-!  -/",
            "import A\n/-! Open.",
            "namespace A\n/-! ### Part -/",
        ] {
            assert_eq!(doc(none), None, "{none}");
        }
    }

    #[test]
    fn module_paths() {
        let path = |m| module_path(m).map(|p| p.to_string_lossy().replace('\\', "/"));
        assert_eq!(path("A.B").as_deref(), Some("A/B.lean"));
        assert_eq!(path("A.«b-c.d»").as_deref(), Some("A/b-c.d.lean"));
        for bad in ["", "A..B", "A.«..»", "A.«/etc/passwd»", "A.«..\\x»", "«C:»"] {
            assert_eq!(path(bad), None, "{bad}");
        }
    }
}
