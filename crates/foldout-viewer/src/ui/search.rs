//! Search window: names and comments of the steps, with results as the reader types.

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{self, Align2, Area, Id, Key as KeyCode, Modal, Modifiers, ScrollArea, Ui};

use super::theme::{SMALL, colors, small};
use super::widgets::{RowStyle, decl_row, dialog_frame};
use crate::i18n::{Key, current, t, tf, tn};
use crate::model::DeclId;
use crate::store::{COMMENT_WORD, Found, Hit, Store, Told};

impl Found {
    /// Number of names found, and how many of them the list shows.
    fn count(&self) -> String {
        let key = if self.cut {
            Key::SearchCountMany
        } else {
            Key::SearchCount
        };
        let count = tn(key, self.total as u64);
        let shown = self.ids.len();
        if shown == self.total && !self.cut {
            return count;
        }
        current().n(Key::SearchShown, shown as u64, &[("count", &count)])
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum List {
    Names,
    Comments,
}

#[derive(Default)]
pub struct Search {
    open: bool,
    text: String,
    /// Text of the results shown.
    asked: String,
    found: Found,
    told: Told,
    /// Chosen by the reader. Otherwise the names, or the comments when no name fits.
    list: Option<List>,
    /// Row chosen with the arrow keys.
    row: usize,
}

impl Search {
    pub fn open(&mut self) {
        if !self.open {
            // Typing would add to the text of the last search.
            self.text.clear();
            self.list = None;
        }
        self.open = true;
    }

    pub fn open_with(&mut self, text: String) {
        self.text = text;
        self.open = true;
    }

    /// Returns the declaration chosen.
    pub fn show(&mut self, ctx: &egui::Context, store: &Store) -> Option<DeclId> {
        if !self.open {
            return None;
        }
        let width = (ctx.content_rect().width() - 60.0).min(620.0);
        let id = Id::unique("search");
        let area = Area::new(id)
            .kind(egui::UiKind::Modal)
            .sense(egui::Sense::hover())
            .anchor(Align2::CENTER_TOP, [0.0, 64.0])
            .default_height(ctx.content_rect().height())
            .order(egui::Order::Foreground);
        let modal = Modal::new(id)
            .area(area)
            .frame(dialog_frame(ctx))
            .show(ctx, |ui| {
                ui.set_width(width);
                self.content(ui, store)
            });
        if modal.should_close() || modal.inner.is_some() {
            self.open = false;
        }
        modal.inner
    }

    fn content(&mut self, ui: &mut Ui, store: &Store) -> Option<DeclId> {
        let palette = colors(ui.visuals());
        // Before the text field: it would take the arrows for itself.
        let (tab, up, down, enter) = ui.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, KeyCode::Tab),
                i.consume_key(Modifiers::NONE, KeyCode::ArrowUp),
                i.consume_key(Modifiers::NONE, KeyCode::ArrowDown),
                i.consume_key(Modifiers::NONE, KeyCode::Enter),
            )
        });
        let field = ui.add(
            egui::TextEdit::singleline(&mut self.text)
                .id(Id::unique("search field"))
                .hint_text(t(Key::SearchHint))
                .font(egui::FontId::proportional(16.0))
                .margin(egui::vec2(10.0, 8.0))
                .desired_width(f32::INFINITY),
        );
        field.request_focus();
        if self.asked != self.text {
            self.found = store.search(&self.text);
            self.told = store.search_comments(&self.text);
            self.asked.clone_from(&self.text);
            self.row = 0;
        }
        let empty = self.found.ids.is_empty() && !self.told.hits.is_empty();
        let mut list = self.list.unwrap_or(match empty {
            true => List::Comments,
            false => List::Names,
        });
        let asked = !self.text.trim().is_empty();
        let mut wanted = tab.then_some(match list {
            List::Names => List::Comments,
            List::Comments => List::Names,
        });
        if asked {
            ui.horizontal(|ui| {
                let names = (Key::SearchNames, self.found.total, self.found.cut);
                let comments = (Key::SearchComments, self.told.total, false);
                for (at, (key, total, cut)) in [(List::Names, names), (List::Comments, comments)] {
                    let more = if cut { "+" } else { "" };
                    let count = current().number(total as u64);
                    let text = format!("{} ({count}{more})", t(key));
                    let label = ui.selectable_label(list == at, text);
                    let label = match at {
                        List::Names => label,
                        List::Comments => label.on_hover_text(t(Key::SearchCommentsHint)),
                    };
                    if label.clicked() {
                        wanted = Some(at);
                    }
                }
            });
        }
        if let Some(wanted) = wanted.filter(|wanted| asked && *wanted != list) {
            self.list = Some(wanted);
            self.row = 0;
            list = wanted;
        }
        let ids: Vec<DeclId> = match list {
            List::Names => self.found.ids.clone(),
            List::Comments => self.told.hits.iter().map(|hit| hit.id).collect(),
        };
        let last = ids.len().saturating_sub(1);
        if down {
            self.row = (self.row + 1).min(last);
        }
        if up {
            self.row = self.row.saturating_sub(1);
        }
        let mut chosen = None;
        if enter {
            chosen = ids.get(self.row).copied();
        }

        let note = match list {
            _ if !asked => String::new(),
            List::Names if ids.is_empty() => tf(Key::SearchNone, &[("text", &self.text.trim())]),
            List::Names => self.found.count(),
            List::Comments if ids.is_empty() => self.no_comment(),
            List::Comments => self.told.count(),
        };
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(small(t(Key::SearchHelp), palette));
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(small(note, palette)).truncate());
                });
            });
        });
        let height = (ui.ctx().content_rect().height() - 250.0).max(120.0);
        ScrollArea::vertical()
            .id_salt(("results", &self.asked, list == List::Names))
            .max_height(height)
            // The window keeps the size of its first frame, which had no result.
            .min_scrolled_height(height)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                let words: Vec<String> = self
                    .asked
                    .split_whitespace()
                    .map(str::to_lowercase)
                    .collect();
                for (i, id) in ids.iter().enumerate() {
                    let Some(brief) = store.brief(*id) else {
                        continue;
                    };
                    let label = brief.label.to_lowercase();
                    let style = RowStyle {
                        selected: i == self.row,
                        // The row must show why it is there.
                        whole: list == List::Names
                            && !words.iter().all(|word| label.contains(word)),
                        tag: Some(if brief.external {
                            t(Key::TagLibrary)
                        } else {
                            t(brief.kind_label())
                        }),
                        ..RowStyle::default()
                    };
                    let row = decl_row(ui, &brief, style);
                    let hit = self.told.hits.get(i).filter(|_| list == List::Comments);
                    let told = hit.map(|hit| comment(ui, hit));
                    if (up || down) && i == self.row {
                        let rect = told
                            .as_ref()
                            .map_or(row.rect, |told| row.rect.union(told.rect));
                        ui.scroll_to_rect(rect, None);
                    }
                    if row.clicked() || told.is_some_and(|told| told.clicked()) {
                        chosen = Some(*id);
                    }
                }
            });
        chosen
    }
}

impl Search {
    fn no_comment(&self) -> String {
        let long = |word: &str| word.chars().count() >= COMMENT_WORD;
        match self.text.split_whitespace().any(long) {
            true => tf(Key::SearchCommentsNone, &[("text", &self.text.trim())]),
            false => tf(Key::SearchCommentsShort, &[("n", &COMMENT_WORD)]),
        }
    }
}

impl Told {
    fn count(&self) -> String {
        let count = tn(Key::SearchCommentsCount, self.total as u64);
        match self.hits.len() {
            shown if shown == self.total => count,
            shown => current().n(Key::SearchShown, shown as u64, &[("count", &count)]),
        }
    }
}

/// Part of a comment, with the words found brought out.
fn comment(ui: &mut Ui, hit: &Hit) -> egui::Response {
    let palette = colors(ui.visuals());
    let mut job = LayoutJob::default();
    let format = |color| TextFormat::simple(egui::FontId::proportional(SMALL), color);
    let chars: Vec<char> = hit.text.chars().collect();
    let mut at = 0;
    for word in &hit.words {
        let before: String = chars[at..word.start].iter().collect();
        job.append(&before, 0.0, format(palette.weak));
        let found: String = chars[word.clone()].iter().collect();
        job.append(&found, 0.0, format(palette.accent));
        at = word.end;
    }
    let rest: String = chars[at..].iter().collect();
    job.append(&rest, 0.0, format(palette.weak));
    egui::Frame::new()
        .inner_margin(egui::Margin {
            left: 24,
            right: 8,
            top: 0,
            bottom: 6,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let label = egui::Label::new(job).wrap().sense(egui::Sense::click());
            ui.add(label.selectable(false))
        })
        .inner
}
