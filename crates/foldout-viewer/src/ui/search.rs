//! Search window: names, with results as the reader types.

use eframe::egui::{self, Align2, Area, Id, Key as KeyCode, Modal, Modifiers, ScrollArea, Ui};

use super::theme::{colors, small};
use super::widgets::{RowStyle, decl_row, dialog_frame};
use crate::i18n::{Key, current, t, tf, tn};
use crate::model::DeclId;
use crate::store::{Found, Store};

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

#[derive(Default)]
pub struct Search {
    open: bool,
    text: String,
    /// Text of the results shown.
    asked: String,
    found: Found,
    /// Row chosen with the arrow keys.
    row: usize,
}

impl Search {
    pub fn open(&mut self) {
        if !self.open {
            // Typing would add to the text of the last search.
            self.text.clear();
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
        let (up, down, enter) = ui.input_mut(|i| {
            (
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
            self.asked.clone_from(&self.text);
            self.row = 0;
        }
        let last = self.found.ids.len().saturating_sub(1);
        if down {
            self.row = (self.row + 1).min(last);
        }
        if up {
            self.row = self.row.saturating_sub(1);
        }
        let mut chosen = None;
        if enter {
            chosen = self.found.ids.get(self.row).copied();
        }

        let note = if self.text.trim().is_empty() {
            String::new()
        } else if self.found.ids.is_empty() {
            tf(Key::SearchNone, &[("text", &self.text.trim())])
        } else {
            self.found.count()
        };
        ui.horizontal(|ui| {
            ui.add(egui::Label::new(small(note, palette)).truncate());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(small(t(Key::SearchHelp), palette));
            });
        });
        let height = (ui.ctx().content_rect().height() - 220.0).max(120.0);
        ScrollArea::vertical()
            .id_salt(("results", &self.asked))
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
                for (i, id) in self.found.ids.iter().enumerate() {
                    let Some(brief) = store.brief(*id) else {
                        continue;
                    };
                    let label = brief.label.to_lowercase();
                    let style = RowStyle {
                        selected: i == self.row,
                        // The row must show why it is there.
                        whole: !words.iter().all(|word| label.contains(word)),
                        tag: Some(if brief.external {
                            t(Key::TagLibrary)
                        } else {
                            t(brief.kind_label())
                        }),
                        ..RowStyle::default()
                    };
                    let row = decl_row(ui, &brief, style);
                    if (up || down) && i == self.row {
                        row.scroll_to_me(None);
                    }
                    if row.clicked() {
                        chosen = Some(*id);
                    }
                }
            });
        chosen
    }
}
