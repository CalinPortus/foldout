//! Theorems alone, sorted and filtered.

use std::path::Path;

use eframe::egui::{self, ComboBox, Label, ScrollArea, Ui};

use super::theme::{colors, small};
use super::ways::{Load, loading};
use super::widgets::{RowStyle, decl_row, first_sentence};
use crate::i18n::{Key, num, t, tf, tn};
use crate::model::DeclId;
use crate::store::{Backbone, Brief, Entry, Limits, Order, Part, Store};

const PARTS: [Part; 3] = [Part::All, Part::Links, Part::Bricks];
const ORDERS: [Order; 3] = [Order::Own, Order::Serves, Order::Rests];
const LEAST: [u64; 8] = [0, 5, 10, 50, 100, 200, 500, 1000];
const MOST: [u64; 8] = [5, 10, 20, 50, 100, 200, 500, 1000];
/// Under this height, the list needs the room of the explanations.
const LOW: f32 = 520.0;

/// What to list. Each part keeps its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Choice {
    order: Order,
    limits: Limits,
}

#[derive(Default)]
pub struct BackboneList {
    load: Option<Load<Backbone>>,
    pub part: Part,
    choices: [Option<Choice>; PARTS.len()],
    /// Last list, and what it answers.
    shown: Option<((Part, Choice), Vec<Entry>)>,
}

impl BackboneList {
    pub fn is_loading(&self) -> bool {
        self.load.as_ref().is_some_and(Load::is_running)
    }

    fn choice(&mut self) -> &mut Choice {
        let part = self.part;
        self.choices[part as usize].get_or_insert(Choice {
            // Hardly any step serves a brick alone.
            order: match part {
                Part::Bricks => Order::Serves,
                _ => Order::Own,
            },
            limits: Limits::default(),
        })
    }

    pub fn set_most(&mut self, most: u64) {
        self.choice().limits.most = Some(most);
    }

    /// Returns the declaration clicked.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        store: &Store,
        path: &Path,
        selected: Option<DeclId>,
    ) -> Option<DeclId> {
        let palette = colors(ui.visuals());
        ui.add_space(2.0);
        let low = ui.available_height() < LOW;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
            // One line in the narrowest panel.
            ui.spacing_mut().button_padding.x = ui.spacing().button_padding.x.min(7.0);
            for part in PARTS {
                ui.selectable_value(&mut self.part, part, t(part_label(part)));
            }
        });
        ui.add_space(2.0);
        let help = t(part_help(self.part));
        if low {
            let label = Label::new(small(first_sentence(help), palette)).wrap();
            ui.add(label).on_hover_text(help);
        } else {
            ui.add(Label::new(small(help, palette)).wrap());
        }
        self.choose(ui);
        let load = self.load.get_or_insert_with(|| {
            let path = path.to_owned();
            Load::start(ui.ctx(), move || Backbone::read(&path))
        });
        let backbone = loading(ui, load)?;
        let choice = self.choices[self.part as usize].as_mut()?;
        if backbone.has_lemmas() {
            let text = small(t(Key::NoLemma), palette);
            ui.checkbox(&mut choice.limits.no_lemma, text)
                .on_hover_text(t(Key::NoLemmaHint));
        }
        let key = (self.part, *choice);
        if self.shown.as_ref().is_none_or(|(shown, _)| *shown != key) {
            let (part, Choice { order, limits }) = key;
            self.shown = Some((key, backbone.list(part, order, limits)));
        }
        let (_, entries) = self.shown.as_ref()?;
        if entries.is_empty() {
            let (part, Choice { order, limits }) = key;
            let limited = limits != Limits::default();
            let key = match part {
                Part::Links if !backbone.has_trees => Key::WayLinksUnknown,
                // Without the limits, there are some.
                _ if limited && !backbone.list(part, order, Limits::default()).is_empty() => {
                    Key::WayOutOfLimits
                }
                Part::Links => Key::WayLinksEmpty,
                _ => Key::WayEmpty,
            };
            ui.add(Label::new(t(key)).wrap());
            return None;
        }
        ui.label(small(tn(Key::CountTheorems, entries.len() as u64), palette));
        let choice = key.1;
        let mut clicked = None;
        ui.spacing_mut().item_spacing.y = 1.0;
        ScrollArea::vertical()
            // Another list starts at its top, the one of another file too.
            .id_salt(("backbone", path, key))
            .auto_shrink(false)
            .show_rows(ui, 42.0, entries.len(), |ui, range| {
                for entry in &entries[range] {
                    let Some(brief) = store.brief(entry.id) else {
                        continue;
                    };
                    let mut facts = facts(&brief, &choice);
                    if brief.kind_label() == Key::KindLemma {
                        facts.insert(0, t(Key::KindLemma).to_owned());
                    }
                    let style = RowStyle {
                        selected: selected == Some(entry.id),
                        facts,
                        alike: entry.alike,
                        ..RowStyle::default()
                    };
                    if decl_row(ui, &brief, style).clicked() {
                        clicked = Some(entry.id);
                    }
                }
            });
        clicked
    }

    fn choose(&mut self, ui: &mut Ui) {
        let palette = colors(ui.visuals());
        let part = self.part;
        let choice = self.choice();
        ui.add_space(4.0);
        ui.label(small(t(Key::OrderBy), palette));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
            ComboBox::from_id_salt(("order", part))
                .selected_text(t(order_label(choice.order)))
                .show_ui(ui, |ui| {
                    for order in ORDERS {
                        ui.selectable_value(&mut choice.order, order, t(order_label(order)));
                    }
                });
            ComboBox::from_id_salt(("least", part))
                .selected_text(least_label(choice.limits.least))
                .width(0.0)
                // Every choice in sight.
                .height(300.0)
                .show_ui(ui, |ui| {
                    for least in LEAST {
                        ui.selectable_value(&mut choice.limits.least, least, least_label(least));
                    }
                })
                .response
                .on_hover_text(t(Key::LeastHint));
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 4.0);
            ui.label(small(t(Key::MostTitle), palette));
            ComboBox::from_id_salt(("most", part))
                .selected_text(most_label(choice.limits.most))
                .width(0.0)
                .height(300.0)
                .show_ui(ui, |ui| {
                    for most in std::iter::once(None).chain(MOST.map(Some)) {
                        ui.selectable_value(&mut choice.limits.most, most, most_label(most));
                    }
                })
                .response
                .on_hover_text(t(Key::MostHint));
        });
        ui.add_space(2.0);
    }
}

fn part_label(part: Part) -> Key {
    match part {
        Part::All => Key::PartAll,
        Part::Links => Key::PartLinks,
        Part::Bricks => Key::PartBricks,
    }
}

fn part_help(part: Part) -> Key {
    match part {
        Part::All => Key::WayBackboneHelp,
        Part::Links => Key::WayLinksHelp,
        Part::Bricks => Key::WayBricksHelp,
    }
}

fn order_label(order: Order) -> Key {
    match order {
        Order::Own => Key::OrderOwn,
        Order::Serves => Key::OrderServes,
        Order::Rests => Key::OrderRests,
    }
}

fn least_label(least: u64) -> String {
    match least {
        0 => t(Key::LeastNone).to_owned(),
        _ => tn(Key::LeastSome, least),
    }
}

fn most_label(most: Option<u64>) -> String {
    match most {
        None => t(Key::MostNone).to_owned(),
        Some(most) => tn(Key::MostSome, most),
    }
}

/// The number that sorts the list comes first, then the one that is limited: a narrow row keeps
/// them.
fn facts(brief: &Brief, choice: &Choice) -> Vec<String> {
    let own = || tn(Key::NodeOwn, brief.dom_size);
    let serves = || tn(Key::RowServes, brief.downstream);
    let rests = || tf(Key::RowRests, &[("n", &num(brief.upstream))]);
    match choice.order {
        // Nothing rests on a main theorem.
        Order::Own if brief.downstream == 0 => vec![own(), rests()],
        Order::Own if choice.limits.most.is_some() => vec![own(), rests(), serves()],
        Order::Own => vec![own(), serves(), rests()],
        Order::Serves => vec![serves(), rests()],
        Order::Rests => vec![rests(), serves()],
    }
}
