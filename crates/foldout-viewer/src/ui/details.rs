//! Right panel: everything about the selected declaration.

use eframe::egui::{self, Align, Button, Label, Layout, RichText, ScrollArea, Ui};

use super::copy::{self, Done};
use super::theme::{BODY, colors, small, title};
use super::widgets::{self, RowStyle, callout, decl_row, lean_block, section};
use crate::i18n::{Key, current, num, t, tf, tn};
use crate::markdown::{self, Export};
use crate::markup::{self, Line, Span};
use crate::model::{DeclId, PAGE};
use crate::sheet::{self, Section, Sheet};
use crate::store::{Details, Link, Meta, Store, Terms, best_reading};

/// What a list of links shows for now.
struct Shown {
    steps: usize,
    library: usize,
    library_open: bool,
}

impl Default for Shown {
    fn default() -> Self {
        Self {
            steps: PAGE,
            library: PAGE,
            library_open: false,
        }
    }
}

/// Long texts that the reader asked to see whole.
#[derive(Default)]
struct Whole {
    statement: bool,
    value: bool,
    file: bool,
    proof: bool,
    source: bool,
}

#[derive(Default)]
pub struct DetailsPanel {
    id: Option<DeclId>,
    sheet: Option<Sheet>,
    whole: Whole,
    terms_shown: usize,
    uses: Shown,
    used_by: Shown,
    statement_copied: Done,
    sheet_copied: Done,
    /// Shown apart from the roots.
    pub apart: bool,
    /// Shows the proof that a proof of one line refers to. Stays from one step to the next.
    pub follow: bool,
    /// Check runs: offset of the panel.
    pub scroll: Option<f32>,
    /// Check runs: opens the menu of the copy.
    pub open_copy: bool,
    /// Text to save. The dialog of the system needs the window.
    pub export: Option<Export>,
}

impl DetailsPanel {
    fn load(&mut self, store: &Store, id: Option<DeclId>) {
        if self.id == id {
            return;
        }
        *self = Self {
            id,
            sheet: id.and_then(|id| Sheet::load(store, id)),
            apart: self.apart,
            follow: self.follow,
            scroll: self.scroll,
            ..Self::default()
        };
    }

    /// Returns the declaration clicked in a list.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        store: &Store,
        meta: &Meta,
        id: Option<DeclId>,
    ) -> Option<DeclId> {
        self.load(store, id);
        let Some(sheet) = self.sheet.take() else {
            ui.add_space(24.0);
            ui.vertical_centered(|ui| {
                ui.label(small(t(Key::DetailsEmpty), colors(ui.visuals())));
            });
            return None;
        };
        let mut area = ScrollArea::vertical()
            .id_salt(("details", id))
            .auto_shrink(false);
        if let Some(offset) = self.scroll {
            area = area.vertical_scroll_offset(offset);
        }
        let clicked = area
            .show(ui, |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin {
                        left: 16,
                        right: 16,
                        top: 14,
                        bottom: 28,
                    })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        self.content(ui, store, meta, &sheet)
                    })
                    .inner
            })
            .inner;
        self.sheet = Some(sheet);
        clicked
    }

    fn content(
        &mut self,
        ui: &mut Ui,
        store: &Store,
        meta: &Meta,
        sheet: &Sheet,
    ) -> Option<DeclId> {
        let palette = colors(ui.visuals());
        let details = &sheet.details;
        let sections = sheet.sections(meta);
        let open = std::mem::take(&mut self.open_copy);
        let choice = header(ui, details, |ui| {
            copy::menu(
                ui,
                &mut self.sheet_copied,
                details.brief.id,
                &sections,
                open,
            )
        });
        if let Some(choice) = choice {
            let page = markdown::page(store, meta, sheet, self.apart, &choice);
            self.sheet_copied.copy(ui, page);
        }
        // On its own row: beside the other button, it would cover the kind in a narrow panel.
        if details.brief.kind.is_notion() && !details.brief.external {
            ui.add_space(2.0);
            let button = ui.add(Button::new(t(Key::ObjectExport)).small());
            if button.on_hover_text(t(Key::ObjectExportHint)).clicked() {
                self.export = Some(markdown::export(store, meta, sheet, self.apart));
            }
        }
        if self.apart {
            ui.add_space(4.0);
            callout(ui, palette.note_bg, |ui| ui.label(t(Key::DetailsApart)));
        }
        axiom_warnings(ui, details);
        let mut clicked = None;
        for section in sections {
            clicked = clicked.or(self.section(ui, store, meta, sheet, section));
        }
        if details.source.is_none() {
            ui.add_space(12.0);
        }
        module(ui, details);
        clicked
    }

    fn section(
        &mut self,
        ui: &mut Ui,
        store: &Store,
        meta: &Meta,
        sheet: &Sheet,
        section: Section,
    ) -> Option<DeclId> {
        let details = &sheet.details;
        match section {
            Section::About => about(ui, meta, details),
            Section::Twin => return twin(ui, store, details),
            Section::Doc => {
                heading(ui, section);
                let doc = details.doc.as_deref().unwrap_or_default();
                widgets::prose(ui, &markup::parse_doc(doc));
            }
            Section::Reading => return reading(ui, store, details),
            Section::Terms => return terms(ui, store, &sheet.terms, &mut self.terms_shown),
            Section::Statement => self.statement(ui, store, details),
            Section::Body => {
                heading(ui, section);
                let value = details.value.as_deref().unwrap_or_default();
                let mentions = Some((store, &details.printed_mentions));
                lean_block(ui, value.trim_end(), &mut self.whole.value, mentions);
            }
            Section::Proof => {
                return proof(ui, store, sheet, &mut self.whole.proof, &mut self.follow);
            }
            // Each sign has a tooltip.
            Section::Signs => {}
            Section::File => file(ui, details, &mut self.whole.file),
            Section::Axioms => axioms(ui, details),
            Section::Place => {
                heading(ui, section);
                for line in sheet::place_lines(details) {
                    ui.add(Label::new(line).wrap());
                }
            }
            Section::Uses => return links(ui, store, section, &sheet.uses, &mut self.uses),
            Section::UsedBy => {
                return links(ui, store, section, &sheet.used_by, &mut self.used_by);
            }
            Section::Source => {
                ui.add_space(12.0);
                let source = details.source.as_deref().unwrap_or_default();
                egui::CollapsingHeader::new(title(t(section.title()), 15.0))
                    .id_salt(("source", details.brief.id))
                    .show_unindented(ui, |ui| {
                        // Written by the author: Lean does not tell what its signs stand for.
                        lean_block(ui, source.trim_end(), &mut self.whole.source, None);
                    });
            }
        }
        None
    }

    fn statement(&mut self, ui: &mut Ui, store: &Store, details: &Details) {
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.label(title(t(Section::Statement.title()), 15.0));
            let Some(statement) = &details.statement else {
                return;
            };
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let copied = &mut self.statement_copied;
                if copied.button(ui, Key::Copy, Key::CopyHint).clicked() {
                    copied.copy(ui, statement.clone());
                }
            });
        });
        match &details.statement {
            Some(statement) => {
                let mentions = Some((store, &details.printed_mentions));
                lean_block(
                    ui,
                    statement.trim_end(),
                    &mut self.whole.statement,
                    mentions,
                );
            }
            None => {
                ui.label(small(t(Key::StatementNone), colors(ui.visuals())));
            }
        }
    }
}

fn heading(ui: &mut Ui, part: Section) {
    section(ui, part.title());
}

/// `corner` goes on the right of the kind.
fn header<R>(ui: &mut Ui, details: &Details, corner: impl FnOnce(&mut Ui) -> R) -> R {
    let palette = colors(ui.visuals());
    let brief = &details.brief;
    let short = &brief.label;
    ui.add(Label::new(RichText::new(short).monospace().size(17.0)).wrap());
    if *short != brief.display {
        ui.add(
            Label::new(
                RichText::new(&brief.display)
                    .monospace()
                    .size(12.0)
                    .color(palette.weak),
            )
            .wrap(),
        );
    }
    if let Some(module) = &brief.module {
        let place = tf(Key::DetailsPlaceNoLine, &[("module", &module.name)]);
        ui.add(Label::new(small(place, palette)).wrap());
    }
    let result = ui.horizontal(|ui| {
        let size = egui::vec2(12.0, 18.0);
        let mark = |ui: &mut Ui| {
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            let look = super::theme::Look::of(brief);
            widgets::kind_mark(ui.painter(), rect.center(), 5.5, look, palette);
        };
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            let result = corner(ui);
            ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                mark(ui);
                ui.add(Label::new(sheet::kind_text(brief)).wrap());
            });
            result
        })
        .inner
    });
    for line in sheet::remarks(brief, str::to_owned) {
        ui.add(Label::new(small(line, palette)).wrap());
    }
    result.inner
}

fn module(ui: &mut Ui, details: &Details) {
    let Some(text) = sheet::module_text(details, str::to_owned) else {
        return;
    };
    ui.add(Label::new(small(text, colors(ui.visuals()))).wrap())
        .on_hover_text(t(Key::DetailsPlaceHint));
}

fn about(ui: &mut Ui, meta: &Meta, details: &Details) {
    let Some(text) = meta.about() else { return };
    let palette = colors(ui.visuals());
    ui.add_space(8.0);
    callout(ui, palette.note_bg, |ui| {
        ui.label(title(t(Key::AboutTitle), 15.0));
        let text = RichText::new(current().typography(text)).size(BODY + 0.5);
        ui.add(Label::new(text.line_height(Some(21.0))).wrap());
        let note = sheet::with_reference(Key::AboutNote, details.statement.is_some());
        ui.add(Label::new(small(note, palette).italics()).wrap());
    });
}

fn reading(ui: &mut Ui, store: &Store, details: &Details) -> Option<DeclId> {
    let palette = colors(ui.visuals());
    heading(ui, Section::Reading);
    let Some(reading) = details.reading(current().code()) else {
        let note = sheet::with_reference(Key::ListNoReading, details.statement.is_some());
        ui.add(Label::new(small(note, palette)).wrap());
        return None;
    };
    if let Some(text) = sheet::other_language(reading, str::to_owned) {
        callout(ui, palette.note_bg, |ui| ui.add(Label::new(text).wrap()));
    }
    let mentions = Some((store, &details.mentions));
    let clicked = widgets::linked_prose(ui, &sheet::lines_of(reading), mentions);
    let origin = sheet::origin_note(reading.origin);
    let note = sheet::with_reference(origin, details.statement.is_some());
    ui.add(Label::new(small(note, palette).italics()).wrap());
    if let Some(name) = &reading.reviewed_by {
        let text = tf(Key::ReadingReviewed, &[("name", name)]);
        ui.add(Label::new(small(text, palette)).wrap());
    }
    clicked
}

/// What a click explains, and what is left to explain when it is more.
fn more_terms(hidden: usize, cut: bool) -> String {
    let next = hidden.min(PAGE) as u64;
    let key = match cut {
        true => Key::TermsMoreOfMany,
        false if hidden > PAGE => Key::TermsMoreOf,
        false => Key::TermsMore,
    };
    let left = num(hidden as u64);
    current().n(key, next, &[("left", &left)])
}

/// A statement means nothing to a reader who does not know the words it is made of.
/// Its own words are always explained. Those of their definitions wait when they are many.
fn terms(ui: &mut Ui, store: &Store, terms: &Terms, more: &mut usize) -> Option<DeclId> {
    let Terms { list, cut } = terms;
    if list.is_empty() {
        return None;
    }
    let palette = colors(ui.visuals());
    let mut clicked = None;
    heading(ui, Section::Terms);
    ui.add(Label::new(small(t(Key::TermsHint), palette)).wrap());
    let shown = sheet::first_terms(list, current().code()) + *more;
    ui.push_id("terms", |ui| {
        for term in list.iter().take(shown) {
            let Some(brief) = store.brief(term.id) else {
                continue;
            };
            ui.add_space(4.0);
            let tag = sheet::via_text(store, term, str::to_owned);
            let style = RowStyle {
                tag: tag.as_deref(),
                ..RowStyle::default()
            };
            if decl_row(ui, &brief, style).clicked() {
                clicked = Some(term.id);
            }
            egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: 25,
                    ..egui::Margin::ZERO
                })
                .show(ui, |ui| {
                    let mentions = Some((store, &term.mentions));
                    let mut linked = |ui: &mut Ui, lines: &[Line]| {
                        clicked = clicked.or(widgets::linked_prose(ui, lines, mentions));
                    };
                    match best_reading(&term.readings, current().code()) {
                        Some(reading) => linked(ui, &sheet::lines_of(reading)),
                        None => {
                            let none = small(t(Key::ListNoReading), palette);
                            ui.add(Label::new(none).wrap());
                        }
                    }
                    if let Some(value) = &term.value {
                        let value = Span::Lean(value.clone());
                        let line = Line {
                            level: 0,
                            bullet: false,
                            spans: vec![Span::Text(format!("{} ", t(Key::TermsValue))), value],
                        };
                        linked(ui, &[line]);
                    }
                });
        }
        let hidden = list.len().saturating_sub(shown);
        ui.add_space(3.0);
        if hidden > 0 {
            if ui.link(more_terms(hidden, *cut)).clicked() {
                *more += hidden.min(PAGE);
            }
        } else if *cut {
            ui.add(Label::new(small(t(Key::TermsCut), palette)).wrap());
        }
    });
    clicked
}

fn axiom_warnings(ui: &mut Ui, details: &Details) {
    let palette = colors(ui.visuals());
    for text in sheet::axiom_warnings(details, str::to_owned) {
        ui.add_space(4.0);
        callout(ui, palette.warning_bg, |ui| {
            ui.horizontal_top(|ui| {
                let size = egui::vec2(14.0, 18.0);
                let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                let look = super::theme::Look::Axiom;
                widgets::kind_mark(ui.painter(), rect.center(), 6.5, look, palette);
                ui.add(Label::new(RichText::new(text).color(palette.warning)).wrap());
            });
        });
    }
}

/// Steps of the proof: the first ones, then all of them on demand.
fn proof(
    ui: &mut Ui,
    store: &Store,
    sheet: &Sheet,
    whole: &mut bool,
    follow: &mut bool,
) -> Option<DeclId> {
    let (proof, mentions) = sheet.proof.as_ref()?;
    let palette = colors(ui.visuals());
    heading(ui, Section::Proof);
    let shown = match *whole {
        true => proof.lines.len(),
        false => sheet::proof_lines(proof),
    };
    let lines = &proof.lines[..shown];
    let mut clicked = widgets::linked_prose(ui, lines, Some((store, mentions)));
    if sheet::proof_lines(proof) < proof.lines.len() {
        let label = match *whole {
            true => t(Key::ShowLess).to_owned(),
            false => tn(Key::ProofMore, proof.lines.len() as u64),
        };
        if ui.link(label).clicked() {
            *whole = !*whole;
        }
    }
    if !sheet.follows.is_empty() {
        ui.checkbox(follow, small(t(Key::ProofFollow), palette))
            .on_hover_text(tf(Key::ProofFollowHint, &[("n", &sheet::FOLLOW_MAX)]));
    }
    for next in sheet.follows.iter().filter(|_| *follow) {
        let Some(brief) = store.brief(next.id) else {
            continue;
        };
        ui.push_id(("follow", next.id), |ui| {
            ui.add_space(4.0);
            if decl_row(ui, &brief, RowStyle::default()).clicked() {
                clicked = Some(next.id);
            }
            let shown = sheet::proof_lines(&next.proof);
            let lines = &next.proof.lines[..shown];
            let link = widgets::linked_prose(ui, lines, Some((store, &next.mentions)));
            clicked = clicked.or(link);
            if shown < next.proof.lines.len() {
                ui.add(Label::new(small(t(Key::ProofFollowCut), palette)).wrap());
            }
        });
    }
    let follows = sheet.follows.iter().filter(|_| *follow);
    let read = std::iter::once(proof).chain(follows.map(|next| &next.proof));
    for note in sheet::proof_notes(read) {
        ui.add(Label::new(small(note, palette).italics()).wrap());
    }
    clicked
}

/// Text at the top of the file: its title, or its start without one, then all of it on demand.
/// More would push the reading out of sight.
fn file(ui: &mut Ui, details: &Details, whole: &mut bool) {
    heading(ui, Section::File);
    let text = details.file_doc.as_deref().unwrap_or_default();
    let start = markup::title_alone(text).unwrap_or_else(|| markup::opening(text));
    let palette = colors(ui.visuals());
    ui.add(Label::new(small(t(Key::FileNote), palette).italics()).wrap());
    for (name, body) in markup::parts(if *whole { text } else { start }) {
        if let Some(name) = name {
            ui.add_space(4.0);
            ui.add(Label::new(title(&name, 14.0)).wrap());
        }
        widgets::prose(ui, &body);
    }
    if start.len() < text.trim_end().len() {
        let words = text.split_whitespace().count() as u64;
        let label = match *whole {
            true => t(Key::ShowLess).to_owned(),
            false => tn(Key::FileMore, words),
        };
        if ui.link(label).clicked() {
            *whole = !*whole;
        }
    }
}

fn axioms(ui: &mut Ui, details: &Details) {
    let palette = colors(ui.visuals());
    heading(ui, Section::Axioms);
    let axioms = details.axioms.as_deref();
    let note = t(sheet::axioms_note(axioms));
    if axioms.is_some_and(<[String]>::is_empty) {
        ui.label(note);
        return;
    }
    if let Some(axioms) = axioms {
        let list = axioms.iter().map(|a| format!("`{a}`"));
        let line = list.collect::<Vec<_>>().join(", ");
        widgets::prose(ui, &markup::parse(&line));
    }
    ui.add(Label::new(small(note, palette)).wrap());
}

fn twin(ui: &mut Ui, store: &Store, details: &Details) -> Option<DeclId> {
    let (body, name, advice) = sheet::twin_text(details.twin.as_ref()?);
    let palette = colors(ui.visuals());
    ui.add_space(6.0);
    callout(ui, palette.note_bg, |ui| {
        ui.label(title(t(Key::TwinTitle), 14.0));
        ui.add(Label::new(body).wrap());
        let brief = details.twin_id.and_then(|id| store.brief(id));
        let clicked = match brief {
            Some(brief) => decl_row(ui, &brief, RowStyle::default())
                .clicked()
                .then_some(brief.id),
            None => {
                ui.add(Label::new(RichText::new(name).monospace()).wrap());
                None
            }
        };
        ui.add(Label::new(advice).wrap());
        clicked
    })
}

/// Steps of the proof, then the library behind one line with its count.
fn links(
    ui: &mut Ui,
    store: &Store,
    section: Section,
    links: &sheet::Links,
    shown: &mut Shown,
) -> Option<DeclId> {
    let palette = colors(ui.visuals());
    let stated = section == Section::Uses;
    let mut clicked = None;
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.label(title(t(section.title()), 15.0));
        ui.label(small(
            tn(Key::CountSteps, links.steps.len() as u64),
            palette,
        ));
    });
    ui.push_id(section as usize, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        clicked = rows(ui, store, &links.steps, &mut shown.steps, stated);
        if links.library.is_empty() {
            return;
        }
        let text = tn(Key::ListLibrary, links.library.len() as u64);
        if widgets::fold_row(ui, &text, shown.library_open).clicked() {
            shown.library_open = !shown.library_open;
        }
        if shown.library_open {
            ui.push_id("library", |ui| {
                let list = &links.library;
                clicked = clicked.or(rows(ui, store, list, &mut shown.library, stated));
            });
        }
    });
    clicked
}

fn rows(
    ui: &mut Ui,
    store: &Store,
    links: &[Link],
    shown: &mut usize,
    stated: bool,
) -> Option<DeclId> {
    let mut clicked = None;
    for link in links.iter().take(*shown) {
        let Some(brief) = store.brief(link.id) else {
            continue;
        };
        let in_statement = sheet::is_in_statement(link, &brief, stated);
        let style = RowStyle {
            tag: in_statement.then(|| t(Key::ListInStatement)),
            tag_hint: in_statement.then(|| t(Key::ListInStatementHint)),
            ..RowStyle::default()
        };
        if decl_row(ui, &brief, style).clicked() {
            clicked = Some(link.id);
        }
    }
    let hidden = links.len().saturating_sub(*shown);
    if hidden > 0 {
        ui.add_space(3.0);
        // Grows with the list: a thousand users must not take a hundred clicks.
        let next = hidden.min((*shown).max(PAGE));
        if ui.link(tn(Key::ListMore, next as u64)).clicked() {
            *shown += next;
        }
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_link_gives_what_is_left_and_not_the_page() {
        let digits = |text: String| -> Vec<u64> {
            let numbers = text.split(|c: char| !c.is_ascii_digit());
            numbers.filter_map(|n| n.parse().ok()).collect()
        };
        assert_eq!(digits(more_terms(39, false)), [12, 39]);
        assert_eq!(digits(more_terms(12, false)), [12]);
        assert_eq!(digits(more_terms(5, false)), [5]);
        // The list is cut: 58 is not all that is left.
        let cut = more_terms(58, true);
        assert_eq!(digits(cut.clone()), [12, 58]);
        assert_ne!(cut, more_terms(58, false));
        assert_eq!(digits(more_terms(5, true)), [5, 5]);
    }
}
