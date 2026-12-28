//! Every text shown to the user goes through this module.
//!
//! To add a language:
//! 1. copy `i18n/fr.rs` to `i18n/xx.rs` and translate it;
//! 2. add `xx` to the `languages!` line below.
//!
//! English is the reference: a key missing elsewhere shows the English text.
//! The tests fail on a missing key or on placeholders that differ.
//!
//! Text rules:
//! - `{name}` is a placeholder;
//! - plural forms are separated by `|`, in the order given by `Catalogue::plural`;
//! - write plain spaces and quotes, `Catalogue::typography` turns them into the right ones.

use std::fmt::Display;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

macro_rules! languages {
    ($($code:ident),+ $(,)?) => {
        $(mod $code;)+
        static CATALOGUES: &[&Catalogue] = &[$(&$code::CATALOGUE),+];
    };
}

// The first language is the reference and the fallback.
languages!(en, fr);

pub use en::Key;

pub struct Catalogue {
    /// Primary language subtag. Also the value of `summary.lang` in the database.
    pub code: &'static str,
    /// Name of the language, in that language.
    pub name: &'static str,
    /// Index of the plural form for a count.
    pub plural: fn(u64) -> usize,
    /// Thousands separator.
    pub group: char,
    /// Applied once to every text of the catalogue.
    pub typography: fn(&str) -> String,
    pub texts: &'static [(Key, &'static str)],
}

/// Index into the list of languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lang(usize);

static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// Language of the interface. Global: the panic message needs it too.
pub fn current() -> Lang {
    Lang(CURRENT.load(Ordering::Relaxed))
}

pub fn set_current(lang: Lang) {
    CURRENT.store(lang.0, Ordering::Relaxed);
}

impl Lang {
    pub const REFERENCE: Self = Self(0);

    pub fn all() -> impl Iterator<Item = Self> {
        (0..CATALOGUES.len()).map(Self)
    }

    /// Accepts `fr`, `fr-FR`, `fr_FR.UTF-8`.
    pub fn from_tag(tag: &str) -> Option<Self> {
        let primary = tag.split(['-', '_', '.']).next()?;
        Self::all().find(|l| l.code().eq_ignore_ascii_case(primary))
    }

    fn catalogue(self) -> &'static Catalogue {
        CATALOGUES[self.0]
    }

    pub fn code(self) -> &'static str {
        self.catalogue().code
    }

    pub fn name(self) -> &'static str {
        self.catalogue().name
    }

    pub fn t(self, key: Key) -> &'static str {
        &tables()[self.0][key as usize]
    }

    /// Text with placeholders.
    pub fn f(self, key: Key, args: &[(&str, &dyn Display)]) -> String {
        fill(self.t(key), args)
    }

    /// Text with a count: picks the plural form and fills `{n}`.
    pub fn n(self, key: Key, n: u64, args: &[(&str, &dyn Display)]) -> String {
        let forms: Vec<&str> = self.t(key).split('|').collect();
        let form = forms[(self.catalogue().plural)(n).min(forms.len() - 1)];
        let mut all: Vec<(&str, &dyn Display)> = args.to_vec();
        let count = self.number(n);
        all.push(("n", &count));
        fill(form, &all)
    }

    /// For text that comes from the database in this language.
    pub fn typography(self, text: &str) -> String {
        (self.catalogue().typography)(text)
    }

    pub fn number(self, n: u64) -> String {
        let digits = n.to_string();
        let mut out = String::with_capacity(digits.len() + 6);
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                out.push(self.catalogue().group);
            }
            out.push(c);
        }
        out
    }
}

pub fn t(key: Key) -> &'static str {
    current().t(key)
}

pub fn tf(key: Key, args: &[(&str, &dyn Display)]) -> String {
    current().f(key, args)
}

pub fn tn(key: Key, n: u64) -> String {
    current().n(key, n, &[])
}

pub fn num(n: u64) -> String {
    current().number(n)
}

/// One pass: a placeholder inside an argument is left alone.
fn fill(text: &str, args: &[(&str, &dyn Display)]) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let Some(len) = rest[start..].find('}') else {
            break;
        };
        let name = &rest[start + 1..start + len];
        out.push_str(&rest[..start]);
        match args.iter().find(|(n, _)| *n == name) {
            Some((_, value)) => out.push_str(&value.to_string()),
            None => out.push_str(&rest[start..=start + len]),
        }
        rest = &rest[start + len + 1..];
    }
    out.push_str(rest);
    out
}

fn tables() -> &'static [Vec<String>] {
    static TABLES: OnceLock<Vec<Vec<String>>> = OnceLock::new();
    TABLES.get_or_init(|| {
        CATALOGUES
            .iter()
            .map(|cat| {
                Key::ALL
                    .iter()
                    .map(|key| match cat.texts.iter().find(|(k, _)| k == key) {
                        Some((_, text)) => (cat.typography)(text),
                        None => en::CATALOGUE.texts[*key as usize].1.to_owned(),
                    })
                    .collect()
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeSet, HashMap};

    fn fr() -> Lang {
        Lang::from_tag("fr-FR").unwrap()
    }

    fn placeholders(text: &str) -> BTreeSet<&str> {
        text.split('{')
            .skip(1)
            .filter_map(|s| s.split_once('}').map(|(name, _)| name))
            .collect()
    }

    #[test]
    fn every_catalogue_has_every_key_once() {
        for cat in CATALOGUES {
            let mut seen: HashMap<Key, usize> = HashMap::new();
            for (key, text) in cat.texts {
                *seen.entry(*key).or_default() += 1;
                assert!(!text.trim().is_empty(), "{}: {key:?} is empty", cat.code);
            }
            let missing: Vec<_> = Key::ALL.iter().filter(|k| !seen.contains_key(k)).collect();
            assert!(missing.is_empty(), "{}: missing {missing:?}", cat.code);
            let twice: Vec<_> = seen.iter().filter(|(_, n)| **n > 1).collect();
            assert!(twice.is_empty(), "{}: repeated {twice:?}", cat.code);
        }
    }

    #[test]
    fn placeholders_match_english() {
        for cat in CATALOGUES {
            for (key, text) in cat.texts {
                let english = en::CATALOGUE.texts[*key as usize].1;
                assert_eq!(
                    placeholders(text),
                    placeholders(english),
                    "{}: {key:?}",
                    cat.code
                );
                // The last form serves every large count: it needs every placeholder.
                let last = text.rsplit('|').next().unwrap();
                assert_eq!(placeholders(last), placeholders(english), "{key:?}");
            }
        }
    }

    #[test]
    fn plural_forms_are_given_in_every_language() {
        for cat in CATALOGUES {
            let forms = (0..200).map(cat.plural).max().unwrap() + 1;
            for (key, text) in cat.texts {
                if en::CATALOGUE.texts[*key as usize].1.contains('|') {
                    assert_eq!(text.split('|').count(), forms, "{}: {key:?}", cat.code);
                } else {
                    assert!(!text.contains('|'), "{}: {key:?}", cat.code);
                }
            }
        }
    }

    #[test]
    fn plurals_follow_the_language() {
        let en = Lang::REFERENCE;
        assert_eq!(en.n(Key::CountSteps, 0, &[]), "0 steps");
        assert_eq!(en.n(Key::CountSteps, 1, &[]), "1 step");
        assert_eq!(en.n(Key::CountSteps, 2, &[]), "2 steps");
        assert_eq!(fr().n(Key::CountSteps, 0, &[]), "0 étape");
        assert_eq!(fr().n(Key::CountSteps, 1, &[]), "1 étape");
        assert_eq!(fr().n(Key::CountSteps, 2, &[]), "2 étapes");
    }

    #[test]
    fn numbers_are_grouped() {
        assert_eq!(Lang::REFERENCE.number(1_234_567), "1,234,567");
        assert_eq!(fr().number(1_234_567), "1\u{202f}234\u{202f}567");
        assert_eq!(fr().number(999), "999");
    }

    #[test]
    fn french_punctuation_has_no_break_spaces() {
        for key in Key::ALL {
            let text = fr().t(*key);
            let chars: Vec<char> = text.chars().collect();
            for (i, c) in chars.iter().enumerate() {
                let before = i.checked_sub(1).map(|j| chars[j]);
                match c {
                    ':' | '»' => assert_eq!(before, Some('\u{a0}'), "{key:?}: {text}"),
                    ';' | '!' | '?' => assert_eq!(before, Some('\u{202f}'), "{key:?}: {text}"),
                    '«' => assert_eq!(chars.get(i + 1), Some(&'\u{a0}'), "{key:?}: {text}"),
                    '\'' | '"' => panic!("{key:?}: straight quote in {text}"),
                    _ => {}
                }
            }
        }
    }

    /// A file may hold a part of the library itself, and its numbers count one file only.
    #[test]
    fn texts_claim_no_more_than_the_file_tells() {
        let says = |key: Key, words: &[&str]| {
            Lang::all().any(|lang| {
                let text = lang.t(key).to_lowercase();
                words.iter().any(|word| text.contains(word))
            })
        };
        let new = ["new", "introduc", "made for", "nouve", "introdui", "propre"];
        for key in [
            Key::LegendDefinition,
            Key::LegendType,
            Key::TermsHint,
            Key::WayDefinitionsHelp,
        ] {
            assert!(!says(key, &new), "{key:?}");
        }
        assert!(!says(Key::DetailsPlaceHint, &["proof", "preuve"]));
        assert!(!says(Key::NodeLibraryHint, &["checked", "vérifi"]));
        for (key, english, french) in [
            (Key::NodeOwnHint, "in this proof", "dans cette preuve"),
            (Key::PlaceOwn, "in this proof", "dans cette preuve"),
            (Key::LegendSheets, "in this proof", "dans cette preuve"),
            (Key::WayOutlineHelp, "in this proof", "dans cette preuve"),
            (Key::WayPivotalHelp, "shortest", "plus court"),
        ] {
            for form in Lang::REFERENCE.t(key).split('|') {
                assert!(form.contains(english), "{form}");
            }
            for form in fr().t(key).split('|') {
                assert!(form.contains(french), "{form}");
            }
        }
    }

    /// Lean uses the same words for the kinds of objects and for the properties,
    /// and a class or an instance may be about no set at all.
    #[test]
    fn a_kind_is_not_called_an_object_or_a_set() {
        for lang in Lang::all() {
            for key in [
                Key::HintStructure,
                Key::HintClass,
                Key::HintInstance,
                Key::HintInductive,
                Key::HintConstructor,
                Key::HintRecursor,
                Key::LegendType,
            ] {
                let text = lang.t(key).to_lowercase();
                let says = |words: &[&str]| words.iter().any(|word| text.contains(word));
                assert!(!says(&["a set ", "un ensemble "]), "{key:?}: {text}");
                let object = says(&["object", "objet"]);
                let property = says(&["propert", "propriété"]);
                assert!(!object || property, "{key:?}: {text}");
            }
        }
    }

    #[test]
    fn language_tags() {
        assert_eq!(Lang::from_tag("fr-FR"), Some(fr()));
        assert_eq!(Lang::from_tag("FR"), Some(fr()));
        assert_eq!(Lang::from_tag("en_US.UTF-8"), Some(Lang::REFERENCE));
        assert_eq!(Lang::from_tag("de-DE"), None);
        assert_eq!(Lang::from_tag(""), None);
    }

    #[test]
    fn arguments_are_not_expanded_again() {
        assert_eq!(
            fill("{a} {b} {c}", &[("a", &"{b}"), ("b", &2)]),
            "{b} 2 {c}"
        );
        assert_eq!(fill("open {", &[]), "open {");
    }
}
