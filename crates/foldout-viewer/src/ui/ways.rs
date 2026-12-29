//! Left panel: five ways into the proof.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui::{self, CornerRadius, Label, Pos2, ScrollArea, Sense, Ui, vec2};

use super::backbone::BackboneList;
use super::theme::{BODY, colors, small, strong_font};
use super::widgets::{RowStyle, decl_row, fold_arrow};
use crate::i18n::{Key, num, t, tf, tn};
use crate::model::DeclId;
use crate::names::last_component;
use crate::store::{Kind, OpenError, Ranked, Ranking, Store};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Outline,
    Backbone,
    Ranking(Ranking),
}

impl Tab {
    pub const ALL: [Self; 5] = [
        Self::Outline,
        Self::Backbone,
        Self::Ranking(Ranking::Pivotal),
        Self::Ranking(Ranking::Definitions),
        Self::Ranking(Ranking::Twins),
    ];

    fn label(self) -> Key {
        match self {
            Self::Outline => Key::WayOutline,
            Self::Backbone => Key::WayBackbone,
            Self::Ranking(Ranking::Pivotal) => Key::WayPivotal,
            Self::Ranking(Ranking::Definitions) => Key::WayDefinitions,
            Self::Ranking(Ranking::Twins) => Key::WayTwins,
        }
    }
}

/// A list read in the background.
pub enum Load<T> {
    Running(Receiver<Result<T, OpenError>>),
    Done(Result<T, OpenError>),
}

impl<T: Send + 'static> Load<T> {
    pub fn start(
        ctx: &egui::Context,
        read: impl FnOnce() -> Result<T, OpenError> + Send + 'static,
    ) -> Self {
        let (sender, receiver) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            // The file may have been closed meanwhile.
            let _ = sender.send(read());
            ctx.request_repaint();
        });
        Self::Running(receiver)
    }

    pub fn is_running(&self) -> bool {
        matches!(self, Self::Running(_))
    }
}

/// What was read. Until then, or when it cannot be read, says so.
pub fn loading<'a, T>(ui: &mut Ui, load: &'a mut Load<T>) -> Option<&'a T> {
    let palette = colors(ui.visuals());
    if let Load::Running(receiver) = load {
        match receiver.try_recv() {
            Ok(read) => *load = Load::Done(read),
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                let detail = "no answer from the background thread".to_owned();
                *load = Load::Done(Err(OpenError::Query(detail)));
            }
        }
    }
    match load {
        Load::Running(_) => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(small(t(Key::WayLoading), palette));
            });
            None
        }
        Load::Done(Ok(read)) => Some(read),
        Load::Done(Err(error)) => {
            let text = egui::RichText::new(error.message()).color(palette.warning);
            ui.add(Label::new(text).wrap());
            None
        }
    }
}

struct Row {
    id: DeclId,
    depth: usize,
    open: bool,
    /// Another entry with the same parent has the same last component.
    alike: bool,
}

/// Space on the left of an entry of the outline. A proof may be more than twenty levels deep:
/// past the first levels, an entry stands just a little to the right of its parent,
/// and the room goes to the names.
fn indent(depth: usize) -> f32 {
    const WIDE: usize = 3;
    const MOST: usize = 25;
    let narrow = depth.clamp(WIDE, MOST) - WIDE;
    12.0 + 10.0 * depth.min(WIDE) as f32 + 4.0 * narrow as f32
}

pub struct Ways {
    pub tab: Tab,
    /// The rankings read on their own connection.
    path: PathBuf,
    rankings: HashMap<Ranking, Load<Ranked>>,
    pub backbone: BackboneList,
    open: HashSet<DeclId>,
    children: HashMap<Option<DeclId>, Rc<Vec<DeclId>>>,
    /// Open part of the outline, flattened. Rebuilt when an entry opens or closes.
    rows: Option<Vec<Row>>,
}

impl Ways {
    pub fn new(store: &Store, roots: &[DeclId]) -> Self {
        Self {
            tab: Tab::Outline,
            path: store.path().to_owned(),
            rankings: HashMap::new(),
            backbone: BackboneList::default(),
            open: roots.iter().copied().collect(),
            children: HashMap::new(),
            rows: None,
        }
    }

    pub fn is_loading(&self) -> bool {
        self.backbone.is_loading() || self.rankings.values().any(Load::is_running)
    }

    /// Returns the declaration clicked.
    pub fn show(&mut self, ui: &mut Ui, store: &Store, selected: Option<DeclId>) -> Option<DeclId> {
        egui::Frame::new()
            .inner_margin(egui::Margin {
                left: 10,
                right: 8,
                top: 12,
                bottom: 0,
            })
            .show(ui, |ui| {
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for tab in Tab::ALL {
                        self.tab_button(ui, tab);
                    }
                });
                ui.add_space(2.0);
                ui.separator();
                match self.tab {
                    Tab::Outline => self.outline(ui, store, selected),
                    Tab::Backbone => self.backbone.show(ui, store, &self.path, selected),
                    Tab::Ranking(ranking) => self.ranking(ui, store, ranking, selected),
                }
            })
            .inner
    }

    fn tab_button(&mut self, ui: &mut Ui, tab: Tab) {
        let palette = colors(ui.visuals());
        let active = self.tab == tab;
        let size = vec2(ui.available_width(), 28.0);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Button, true, active, t(tab.label()))
        });
        let fill = if active {
            palette.selected
        } else if response.hovered() || response.has_focus() {
            palette.hovered
        } else {
            egui::Color32::TRANSPARENT
        };
        ui.painter().rect_filled(rect, CornerRadius::same(6), fill);
        let font = if active {
            strong_font(BODY)
        } else {
            egui::FontId::proportional(BODY)
        };
        let width = rect.width() - 20.0;
        let galley =
            super::widgets::one_row(ui.painter(), t(tab.label()), font, palette.text, width);
        let pos = Pos2::new(rect.left() + 10.0, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(pos, galley, palette.text);
        if response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            self.tab = tab;
        }
    }

    fn outline(&mut self, ui: &mut Ui, store: &Store, selected: Option<DeclId>) -> Option<DeclId> {
        let palette = colors(ui.visuals());
        ui.add(Label::new(small(t(Key::WayOutlineHelp), palette)).wrap());
        ui.add_space(4.0);
        if self.rows.is_none() {
            self.rows = Some(self.flatten(store));
        }
        let rows = self.rows.as_ref()?;
        if rows.is_empty() {
            ui.label(small(t(Key::WayEmpty), palette));
        }
        let mut clicked = None;
        let mut toggled = None;
        ui.spacing_mut().item_spacing.y = 1.0;
        ScrollArea::vertical()
            .id_salt(("outline", &self.path))
            .auto_shrink(false)
            .show_rows(ui, 26.0, rows.len(), |ui, range| {
                for row in &rows[range] {
                    let Some(brief) = store.brief(row.id) else {
                        continue;
                    };
                    let indent = indent(row.depth);
                    let size = num(brief.dom_size);
                    let style = RowStyle {
                        selected: selected == Some(row.id),
                        tag: (brief.dom_size > 0).then_some(size.as_str()),
                        indent,
                        alike: row.alike,
                        ..RowStyle::default()
                    };
                    let response = decl_row(ui, &brief, style);
                    let mut on_arrow = false;
                    if brief.dom_size > 0 {
                        let center = Pos2::new(
                            response.rect.left() + indent - 4.0,
                            response.rect.center().y,
                        );
                        fold_arrow(ui.painter(), center, row.open, palette);
                        on_arrow = response
                            .interact_pointer_pos()
                            .is_some_and(|p| (p.x - center.x).abs() < 10.0);
                    }
                    if response.double_clicked() || (response.clicked() && on_arrow) {
                        toggled = Some(row.id);
                    } else if response.clicked() {
                        clicked = Some(row.id);
                    }
                }
            });
        if let Some(id) = toggled {
            if !self.open.remove(&id) {
                self.open.insert(id);
            }
            self.rows = None;
        }
        clicked
    }

    /// Check runs: opens an entry of the outline and those above it.
    pub fn open_down_to(&mut self, store: &Store, id: DeclId) {
        let mut seen = HashSet::new();
        let mut next = Some(id);
        while let Some(id) = next.filter(|id| seen.insert(*id)) {
            self.open.insert(id);
            next = store.dominator(id);
        }
        self.rows = None;
    }

    fn flatten(&mut self, store: &Store) -> Vec<Row> {
        let mut rows = Vec::new();
        let mut stack: Vec<(DeclId, usize, bool)> = Vec::new();
        let push = |stack: &mut Vec<_>, list: &[DeclId], depth| {
            let briefs: Vec<_> = list.iter().map(|id| store.brief(*id)).collect();
            let end = |i: usize| Some(last_component(&briefs[i].as_ref()?.display));
            let mut ends: HashMap<Option<&str>, usize> = HashMap::new();
            for i in 0..list.len() {
                *ends.entry(end(i)).or_default() += 1;
            }
            let entry = |(i, id): (usize, &DeclId)| (*id, depth, ends[&end(i)] > 1);
            stack.extend(list.iter().enumerate().rev().map(entry));
        };
        push(&mut stack, &self.dominated(store, None), 0);
        let mut seen = HashSet::new();
        while let Some((id, depth, alike)) = stack.pop() {
            // The tree comes from a file: a loop must not hang the window.
            if !seen.insert(id) {
                continue;
            }
            let open = self.open.contains(&id);
            rows.push(Row {
                id,
                depth,
                open,
                alike,
            });
            if open {
                push(&mut stack, &self.dominated(store, Some(id)), depth + 1);
            }
        }
        rows
    }

    fn dominated(&mut self, store: &Store, id: Option<DeclId>) -> Rc<Vec<DeclId>> {
        self.children
            .entry(id)
            .or_insert_with(|| Rc::new(store.dominated(id)))
            .clone()
    }

    fn ranking(
        &mut self,
        ui: &mut Ui,
        store: &Store,
        ranking: Ranking,
        selected: Option<DeclId>,
    ) -> Option<DeclId> {
        let palette = colors(ui.visuals());
        let path = self.path.clone();
        let load = self
            .rankings
            .entry(ranking)
            .or_insert_with(|| Load::start(ui.ctx(), move || Store::rank(&path, ranking)));
        let ranked = loading(ui, load)?;
        if ranked.ids.is_empty() {
            let key = match ranking {
                Ranking::Twins if !ranked.compared => Key::WayTwinsUnknown,
                // Says what the list is for.
                Ranking::Twins => Key::WayTwinsEmpty,
                _ => Key::WayEmpty,
            };
            ui.add(Label::new(t(key)).wrap());
            return None;
        }
        let help = match ranking {
            Ranking::Pivotal if ranked.fallback => Key::WayPivotalFallback,
            Ranking::Pivotal => Key::WayPivotalHelp,
            Ranking::Definitions => Key::WayDefinitionsHelp,
            Ranking::Twins => Key::WayTwinsHelp,
        };
        ui.add(Label::new(small(t(help), palette)).wrap());
        ui.add_space(4.0);
        if ranked.total > ranked.ids.len() {
            let total = num(ranked.total as u64);
            let text = crate::i18n::current().n(
                Key::WayTruncated,
                ranked.ids.len() as u64,
                &[("total", &total)],
            );
            ui.label(small(text, palette));
        }
        let mut clicked = None;
        ui.spacing_mut().item_spacing.y = 1.0;
        ScrollArea::vertical()
            .id_salt((ranking, &self.path))
            .auto_shrink(false)
            .show_rows(ui, 42.0, ranked.ids.len(), |ui, range| {
                for id in &ranked.ids[range] {
                    let Some(brief) = store.brief(*id) else {
                        continue;
                    };
                    let kind = || t(brief.kind.label()).to_owned();
                    let mut facts = match ranking {
                        // Every key step is proved: only the word of the author tells more.
                        Ranking::Pivotal => vec![
                            tn(Key::RowServes, brief.downstream),
                            tf(Key::RowRests, &[("n", &num(brief.upstream))]),
                        ],
                        Ranking::Definitions => vec![tn(Key::RowUsedBy, brief.used_by), kind()],
                        // What the reader skips with it.
                        Ranking::Twins if brief.dom_size > 0 => {
                            vec![tn(Key::NodeOwn, brief.dom_size), kind()]
                        }
                        Ranking::Twins => vec![kind()],
                    };
                    if ranking == Ranking::Pivotal && brief.kind == Kind::Lemma {
                        facts.insert(0, kind());
                    }
                    let style = RowStyle {
                        selected: selected == Some(*id),
                        facts,
                        ..RowStyle::default()
                    };
                    if decl_row(ui, &brief, style).clicked() {
                        clicked = Some(*id);
                    }
                }
            });
        clicked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deep_entries_keep_room_for_their_name() {
        for depth in 0..25 {
            assert!(indent(depth + 1) - indent(depth) >= 4.0, "{depth}");
        }
        // The outline of the default window is 267 points wide.
        assert!(indent(6) <= 54.0 && indent(12) <= 78.0);
        assert_eq!(indent(1000), indent(25));
    }
}
