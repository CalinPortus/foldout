//! What the program tells about one declaration. The right panel and the copy in Markdown both start
//! from here: same sections, same order, same words.

use crate::i18n::{Key, Lang, current, t, tf, tn};
use crate::markup::{self, Line, Span};
use crate::mentions::{Mention, Mentions};
use crate::model::DeclId;
use crate::names;
use crate::store::{
    Brief, Details, Kind, Link, Meta, Origin, Reading, Store, Term, Terms, best_reading,
};
use crate::tactics::{self, Proof};

const STANDARD_AXIOMS: [&str; 3] = ["propext", "Classical.choice", "Quot.sound"];
const UNFINISHED: &str = "sorryAx";
/// Lines of explanation shown at once. More would push the statement out of reach.
const TERMS_LINES: usize = 14;
/// Lines of a proof shown at once.
pub const PROOF_LINES: usize = 24;
/// Proofs shown after the one of the sheet. Few chains are longer: 1 in 20 in the large samples.
pub const FOLLOW_MAX: usize = 3;

/// Parts of a sheet that a reader can take or leave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    About,
    Twin,
    Doc,
    /// Text at the top of the file.
    File,
    Reading,
    Terms,
    Statement,
    Body,
    /// Steps of the proof, from the text of the author.
    Proof,
    /// In the copy only: the panel has tooltips.
    Signs,
    Axioms,
    Place,
    Uses,
    UsedBy,
    Source,
}

impl Section {
    pub const ALL: [Self; 15] = [
        Self::About,
        Self::Twin,
        Self::Doc,
        Self::File,
        Self::Reading,
        Self::Terms,
        Self::Statement,
        Self::Body,
        Self::Proof,
        Self::Signs,
        Self::Axioms,
        Self::Place,
        Self::Uses,
        Self::UsedBy,
        Self::Source,
    ];

    pub fn title(self) -> Key {
        match self {
            Self::About => Key::AboutTitle,
            Self::Twin => Key::TwinTitle,
            Self::Doc => Key::DocTitle,
            Self::Reading => Key::ReadingTitle,
            Self::Terms => Key::TermsTitle,
            Self::Statement => Key::StatementTitle,
            Self::Body => Key::BodyTitle,
            Self::Proof => Key::ProofTitle,
            Self::Signs => Key::SignsTitle,
            Self::File => Key::FileTitle,
            Self::Axioms => Key::AxiomsTitle,
            Self::Place => Key::PlaceTitle,
            Self::Uses => Key::UsesTitle,
            Self::UsedBy => Key::UsedByTitle,
            Self::Source => Key::SourceTitle,
        }
    }
}

/// Direct links on one side. The library is apart: `Nat` or `OfNat.ofNat` would hide the steps.
pub struct Links {
    pub steps: Vec<Link>,
    pub library: Vec<Link>,
}

impl Links {
    fn new(store: &Store, links: Vec<Link>) -> Self {
        let external = |link: &Link| store.brief(link.id).is_some_and(|b| b.external);
        let (library, steps) = links.into_iter().partition(external);
        Self { steps, library }
    }
}

/// Proof of the theorem that the line before names first.
pub struct Follow {
    pub id: DeclId,
    pub proof: Proof,
    pub mentions: Mentions,
}

pub struct Sheet {
    pub details: Details,
    pub terms: Terms,
    pub uses: Links,
    pub used_by: Links,
    /// Reading of the proof, and what it can name.
    pub proof: Option<(Proof, Mentions)>,
    /// When the proof is one line that names another theorem: the proof of that one, and so on.
    /// A chain, never a tree: one theorem after each line.
    pub follows: Vec<Follow>,
    /// The Lean texts hold a sign that can be explained.
    signed: bool,
}

impl Sheet {
    pub fn load(store: &Store, id: DeclId) -> Option<Self> {
        let mut sheet = Self {
            details: store.details(id)?,
            terms: store.terms(id),
            uses: Links::new(store, store.uses(id)),
            used_by: Links::new(store, store.used_by(id)),
            signed: false,
            proof: None,
            follows: Vec::new(),
        };
        sheet.proof = read_proof(store, &sheet.details);
        if let Some((proof, mentions)) = &sheet.proof {
            sheet.follows = follow(store, id, proof, mentions);
        }
        sheet.signed = !sheet.signs(usize::MAX).is_empty();
        Some(sheet)
    }

    /// Signs of the statement, of the body, of the reading and of the first `terms` terms, each one
    /// once and in this order. The text of the author is left out: Lean does not tell what its signs
    /// stand for.
    pub fn signs(&self, terms: usize) -> Vec<(String, Mention)> {
        let mut out = Vec::new();
        let mut read = |mentions: &Mentions, lean: &str| {
            for sign in mentions.signs(lean) {
                if !out.contains(&sign) {
                    out.push(sign);
                }
            }
        };
        let details = &self.details;
        let lang = current().code();
        for lean in details.statement.iter().chain(&details.value) {
            read(&details.printed_mentions, lean);
        }
        let told = details.reading(lang).map_or_else(Vec::new, lean_in);
        for lean in &told {
            read(&details.mentions, lean);
        }
        for term in self.terms.list.iter().take(terms) {
            let reading = best_reading(&term.readings, lang);
            let told = reading.map_or_else(Vec::new, lean_in);
            for lean in told.iter().chain(&term.value) {
                read(&term.mentions, lean);
            }
        }
        out
    }

    /// What there is to tell, from top to bottom.
    pub fn sections(&self, meta: &Meta) -> Vec<Section> {
        let details = &self.details;
        let brief = &details.brief;
        let presented = brief.is_root && meta.about().is_some();
        let doc = details.doc.is_some();
        let all = [
            (Section::About, presented),
            (Section::Twin, details.twin.is_some()),
            // The comment of the author: often the best key to the rest, unless there is a better one.
            (Section::Doc, doc && !presented),
            (Section::File, details.file_doc.is_some() && !presented),
            (Section::Reading, true),
            (Section::Terms, !self.terms.list.is_empty()),
            (Section::Statement, true),
            (Section::Body, details.value.is_some()),
            (Section::Proof, self.proof.is_some()),
            (Section::Signs, self.signed),
            (Section::Doc, doc && presented),
            (Section::File, details.file_doc.is_some() && presented),
            (Section::Axioms, brief.is_root),
            (Section::Place, !place_lines(details).is_empty()),
            // The file holds nothing about what the library uses: an empty list would be a lie.
            (Section::Uses, !brief.external),
            (
                Section::UsedBy,
                !(brief.is_root && self.used_by.steps.is_empty()),
            ),
            (Section::Source, details.source.is_some()),
        ];
        let there = all.into_iter().filter(|(_, there)| *there);
        there.map(|(section, _)| section).collect()
    }
}

/// Dresses a name for the place it goes to: as it is on screen, between backticks in Markdown.
pub type Dress = fn(&str) -> String;

pub fn kind_text(brief: &Brief) -> String {
    let kind = t(brief.kind_label());
    match brief.external {
        true => tf(Key::DetailsLibrary, &[("kind", &kind)]),
        false => kind.to_owned(),
    }
}

/// What the kind means, for the words that Lean alone uses that way.
pub fn remarks(brief: &Brief, dress: Dress) -> Vec<String> {
    let mut lines = Vec::new();
    lines.extend(brief.kind.hint().map(|hint| t(hint).to_owned()));
    if brief.kind == Kind::Constructor {
        // Type and constructor use each other: without this, the proof looks circular.
        let owner = match names::namespace(&brief.label) {
            "" => names::namespace(&brief.display),
            owner => owner,
        };
        if !owner.is_empty() {
            lines.push(tf(Key::DetailsConstructor, &[("name", &dress(owner))]));
        }
    }
    // An axiom is not verified. Its hint already says that there is nothing to unfold.
    if brief.external && brief.kind != Kind::Axiom {
        lines.push(t(Key::DetailsLibraryStop).to_owned());
    }
    lines
}

/// Where the statement already is, under which name, and what to make of it.
/// Outside Lean and Mathlib, the name comes after its library: `TauCeti: Foo.bar`.
pub fn twin_text(twin: &str) -> (String, &str, &'static str) {
    match twin.split_once(": ") {
        Some((library, name)) => (
            tf(Key::TwinOther, &[("library", &library)]),
            name,
            t(Key::TwinOtherAdvice),
        ),
        None => (t(Key::TwinBody).to_owned(), twin, t(Key::TwinAdvice)),
    }
}

/// `None`: the file does not name the module.
pub fn module_text(details: &Details, dress: Dress) -> Option<String> {
    if details.module.is_empty() {
        return None;
    }
    let module = dress(&details.module);
    Some(match details.line {
        // A line number is not a quantity: no thousands separator.
        Some(line) => tf(Key::DetailsPlace, &[("module", &module), ("line", &line)]),
        None => tf(Key::DetailsPlaceNoLine, &[("module", &module)]),
    })
}

/// `note`, then what is the reference: the statement below, when there is one.
pub fn with_reference(note: Key, statement_below: bool) -> String {
    match statement_below {
        true => format!("{} {}", t(note), t(Key::StatementReference)),
        false => t(note).to_owned(),
    }
}

/// Says that the reading is not in the language of the program.
pub fn other_language(reading: &Reading, dress: Dress) -> Option<String> {
    if reading.lang == current().code() {
        return None;
    }
    let name = match Lang::from_tag(&reading.lang) {
        Some(lang) => lang.name().to_owned(),
        None => dress(&reading.lang),
    };
    Some(tf(Key::ReadingOther, &[("lang", &name)]))
}

pub fn origin_note(origin: Origin) -> Key {
    match origin {
        Origin::Auto => Key::ReadingAuto,
        Origin::Model => Key::ReadingModel,
        Origin::Human => Key::ReadingHuman,
    }
}

pub fn lines_of(reading: &Reading) -> Vec<Line> {
    let mut lines = markup::parse(&reading.text);
    if let Some(lang) = Lang::from_tag(&reading.lang) {
        for span in lines.iter_mut().flat_map(|line| &mut line.spans) {
            if let Span::Text(text) = span {
                *text = lang.typography(text);
            }
        }
    }
    lines
}

fn read_proof(store: &Store, details: &Details) -> Option<(Proof, Mentions)> {
    let brief = &details.brief;
    if !is_theorem(brief) {
        return None;
    }
    let source = details.source.as_deref()?;
    let source = Some(source).filter(|source| tactics::is_about(source, &brief.display))?;
    let proof = tactics::read(source)?;
    let mentions = store.proof_mentions(brief.id, &proof.locals);
    Some((proof, mentions))
}

fn is_theorem(brief: &Brief) -> bool {
    matches!(brief.kind, Kind::Theorem | Kind::Lemma)
}

/// Stops at the first proof that has steps, at one that cannot be read, or at [`FOLLOW_MAX`].
fn follow(store: &Store, id: DeclId, proof: &Proof, mentions: &Mentions) -> Vec<Follow> {
    let mut seen = vec![id];
    let mut out: Vec<Follow> = Vec::new();
    while out.len() < FOLLOW_MAX {
        let (proof, mentions) = match out.last() {
            Some(last) => (&last.proof, &last.mentions),
            None => (proof, mentions),
        };
        let next = named_first(store, proof, mentions).filter(|id| !seen.contains(id));
        let read = next.and_then(|id| Some((id, read_proof(store, &store.details(id)?)?)));
        let Some((id, (proof, mentions))) = read else {
            break;
        };
        seen.push(id);
        out.push(Follow {
            id,
            proof,
            mentions,
        });
    }
    out
}

/// First theorem of the project that a proof of one line names.
fn named_first(store: &Store, proof: &Proof, mentions: &Mentions) -> Option<DeclId> {
    let [line] = proof.lines.as_slice() else {
        return None;
    };
    let lean = line.spans.iter().filter_map(|span| match span {
        Span::Lean(text) => Some(text),
        Span::Text(_) => None,
    });
    let mut named = lean.flat_map(|text| mentions.find(text));
    named.find_map(|(_, mention)| {
        let brief = store.brief(mention.id)?;
        (!brief.external && is_theorem(&brief)).then_some(mention.id)
    })
}

/// Lines of a proof shown at once. A cut that hides little is not worth a click.
pub fn proof_lines(proof: &Proof) -> usize {
    match proof.lines.len() {
        all if all <= PROOF_LINES + 6 => all,
        _ => PROOF_LINES,
    }
}

pub fn proof_notes<'a>(proofs: impl Iterator<Item = &'a Proof>) -> Vec<String> {
    let unread: usize = proofs.map(|proof| proof.unread).sum();
    let unread = (unread > 0).then(|| tn(Key::ProofUnread, unread as u64));
    let note = t(Key::ProofNote).to_owned();
    unread.into_iter().chain([note]).collect()
}

/// Lean fragments of a reading.
fn lean_in(reading: &Reading) -> Vec<String> {
    let lines = markup::parse(&reading.text).into_iter();
    let fragments = lines
        .flat_map(|line| line.spans)
        .filter_map(|span| match span {
            Span::Lean(text) => Some(text),
            Span::Text(_) => None,
        });
    fragments.collect()
}

/// Terms explained at once: those of the statement, then the next ones while they stay short.
pub fn first_terms(terms: &[Term], lang: &str) -> usize {
    let mut lines = 0;
    let fits = |term: &&Term| {
        let reading = best_reading(&term.readings, lang);
        lines += reading.map_or(1, |r| r.text.lines().count());
        lines += usize::from(term.value.is_some());
        term.via.is_none() || lines <= TERMS_LINES
    };
    terms.iter().take_while(fits).count()
}

/// Definition that brings the term, when the statement does not name it itself.
pub fn via_text(store: &Store, term: &Term, dress: Dress) -> Option<String> {
    let user = store.brief(term.via?)?;
    let name = dress(names::last_component(&user.label));
    Some(tf(Key::TermsVia, &[("name", &name)]))
}

/// Axioms that are not one of the three standard ones, `sorryAx` apart.
fn unusual(axioms: &[String]) -> Vec<&str> {
    axioms
        .iter()
        .map(String::as_str)
        .filter(|a| !STANDARD_AXIOMS.contains(a) && *a != UNFINISHED)
        .collect()
}

/// What makes the whole proof doubtful. Main theorems only.
pub fn axiom_warnings(details: &Details, dress: Dress) -> Vec<String> {
    let mut lines = Vec::new();
    let Some(axioms) = details.axioms.as_ref().filter(|_| details.brief.is_root) else {
        return lines;
    };
    if axioms.iter().any(|a| a == UNFINISHED) {
        lines.push(t(Key::AxiomsSorry).to_owned());
    }
    let others = unusual(axioms);
    if !others.is_empty() {
        let names: Vec<String> = others.iter().map(|name| dress(name)).collect();
        let names = names.join(", ");
        lines.push(current().n(Key::AxiomsOther, others.len() as u64, &[("names", &names)]));
    }
    lines
}

pub fn axioms_note(axioms: Option<&[String]>) -> Key {
    match axioms {
        None => Key::AxiomsUnknown,
        Some([]) => Key::AxiomsNone,
        Some(list) if list.iter().all(|a| STANDARD_AXIOMS.contains(&a.as_str())) => {
            Key::AxiomsUsual
        }
        Some(_) => Key::AxiomsStandard,
    }
}

/// What the two lists of links do not tell: they count the direct links.
pub fn place_lines(details: &Details) -> Vec<String> {
    let mut lines = Vec::new();
    let Some(place) = details.place else {
        return lines;
    };
    if details.brief.is_root {
        lines.push(t(Key::PlaceMain).to_owned());
    } else {
        for (key, count) in [
            (Key::PlaceOwn, place.dom_size),
            (Key::PlaceDownstream, place.downstream),
        ] {
            if count > 0 {
                lines.push(tn(key, count));
            }
        }
    }
    if place.upstream > 0 {
        lines.push(tn(Key::PlaceUpstream, place.upstream));
    }
    lines
}

/// The statement of the user names `brief`. `stated`: the list is about what a statement uses.
pub fn is_in_statement(link: &Link, brief: &Brief, stated: bool) -> bool {
    // Lean adds the instances by itself: the printed statement does not name them.
    stated && link.in_statement && brief.kind != Kind::Instance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_explanations_of_second_rank_wait() {
        let term = |lines: usize, via: Option<DeclId>| Term {
            id: 1,
            readings: vec![Reading {
                lang: "fr".into(),
                text: "ligne\n".repeat(lines),
                origin: Origin::Auto,
                reviewed_by: None,
            }],
            via,
            value: None,
            mentions: Mentions::default(),
        };
        let count = |list: &[Term]| first_terms(list, "fr");
        assert_eq!(count(&[term(40, None), term(3, None), term(1, Some(1))]), 2);
        assert_eq!(
            count(&[term(2, None), term(5, Some(1)), term(6, Some(1))]),
            3
        );
        assert_eq!(
            count(&[term(2, None), term(5, Some(1)), term(9, Some(1))]),
            2
        );
        assert_eq!(count(&[]), 0);
    }

    #[test]
    fn only_unusual_axioms_are_reported() {
        let list = |names: &[&str]| names.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert!(unusual(&list(&["propext", "Quot.sound", "Classical.choice"])).is_empty());
        assert_eq!(
            unusual(&list(&["propext", "sorryAx", "Lean.ofReduceBool"])),
            ["Lean.ofReduceBool"]
        );
        let note = |names: &[&str]| axioms_note(Some(&list(names)));
        assert_eq!(note(&["propext", "Quot.sound"]), Key::AxiomsUsual);
        assert_eq!(note(&["propext", "sorryAx"]), Key::AxiomsStandard);
        assert_eq!(note(&[]), Key::AxiomsNone);
        assert_eq!(axioms_note(None), Key::AxiomsUnknown);
    }

    #[test]
    fn every_section_is_listed_once() {
        for (i, section) in Section::ALL.into_iter().enumerate() {
            assert_eq!(section as usize, i);
        }
    }
}
