//! An open file: lists on the left, graph in the centre, details on the right.

use std::path::Path;

use eframe::egui::{self, CentralPanel, Frame, Panel, Ui};

use super::canvas::{Canvas, Event, Goal, group_of};
use super::details::DetailsPanel;
use super::minimap::LEAST_GATHERED;
use super::search::Search;
use super::ways::Ways;
use crate::markdown::Export;
use crate::model::{DeclId, Group, History, NodeKey, Source as _, Unfolding};
use crate::options::Step;
use crate::store::{Meta, OpenError, Store};

pub struct Atlas {
    pub store: Store,
    pub meta: Meta,
    unfolding: Unfolding,
    pub history: History,
    selected: Option<DeclId>,
    canvas: Canvas,
    details: DetailsPanel,
    ways: Ways,
    pub search: Search,
    pub show_lists: bool,
    /// First reading error of the file, until the reader closes it.
    pub fault: Option<OpenError>,
}

impl Atlas {
    pub fn open(path: &Path, animate: bool) -> Result<Self, OpenError> {
        let store = Store::open(path)?;
        let meta = store.meta();
        let mut atlas = Self {
            unfolding: Unfolding::new(&meta.roots),
            history: History::default(),
            selected: None,
            canvas: Canvas::new(
                animate,
                store.network(),
                &meta.roots,
                store.gathered(LEAST_GATHERED),
            ),
            details: DetailsPanel::default(),
            ways: Ways::new(&store, &meta.roots),
            search: Search::default(),
            show_lists: true,
            fault: None,
            store,
            meta,
        };
        atlas.refresh(None);
        if let Some(&root) = atlas.meta.roots.first() {
            atlas.selected = Some(root);
            atlas.history.push(root);
        }
        Ok(atlas)
    }

    pub fn take_export(&mut self) -> Option<Export> {
        self.details.export.take()
    }

    pub fn is_settled(&self) -> bool {
        self.canvas.is_still() && !self.ways.is_loading()
    }

    fn refresh(&mut self, anchor: Option<NodeKey>) {
        let view = self.unfolding.view(&self.store);
        self.canvas.set_view(view, anchor, &self.store);
    }

    fn is_visible(&self, key: NodeKey) -> bool {
        self.canvas.view().index.contains_key(&key)
    }

    /// Selects a declaration, and unfolds the shortest path to it when it is hidden.
    pub fn select(&mut self, id: DeclId) {
        self.history.push(id);
        self.go_to(id);
    }

    pub fn go_to(&mut self, id: DeclId) {
        let key = NodeKey::Decl(id);
        if self.is_visible(key) {
            self.canvas.aim(Goal::Reach(key));
        } else {
            let path = self
                .store
                .path_from_root(id, &self.meta.roots)
                .unwrap_or_else(|| vec![id]);
            self.unfolding.reveal(&path, &self.store);
            let anchor = self.selected.map(NodeKey::Decl);
            self.refresh(anchor.filter(|key| self.is_visible(*key)));
            self.canvas.aim(Goal::Show(vec![key]));
        }
        self.choose(id);
    }

    fn choose(&mut self, id: DeclId) {
        let key = NodeKey::Decl(id);
        self.details.apart = !self.meta.roots.is_empty()
            && !self.meta.roots.contains(&id)
            && self
                .canvas
                .view()
                .get(key)
                .is_some_and(|n| n.parent.is_none());
        self.selected = Some(id);
        self.canvas.bring_out();
    }

    fn toggle(&mut self, key: NodeKey) {
        let group = group_of(key);
        let children = self.store.children(match group {
            Group::Project(id) | Group::Library(id) => id,
        });
        if children.project.is_empty() && children.library.is_empty() {
            return;
        }
        let before = self.canvas.view().clone();
        let anchor = if let NodeKey::More(_) = key {
            self.unfolding.more(group);
            // What is above the button stays still: the new entries take its place.
            let at = before.index.get(&key).copied();
            at.and_then(|i| {
                let parent = before.nodes[i].parent;
                let above = before.nodes[..i].iter().rev();
                let sibling = above.into_iter().find(|n| n.parent == parent);
                sibling
                    .map(|n| n.key)
                    .or(parent.map(|p| before.nodes[p].key))
            })
        } else {
            self.unfolding.toggle(group);
            Some(key)
        };
        self.refresh(anchor);
        let view = self.canvas.view();
        let mut shown: Vec<NodeKey> = Vec::new();
        if !matches!(key, NodeKey::More(_)) {
            shown.push(key);
        }
        let new = view.nodes.iter().map(|n| n.key);
        shown.extend(new.filter(|k| !before.index.contains_key(k)));
        let opened = view.get(key).is_some_and(|n| n.open);
        if !shown.is_empty() {
            self.canvas.aim(Goal::Show(shown));
        }
        // What the reader opens is what the reader wants to understand.
        // On folding, the selected node may go: its details stay readable.
        if let NodeKey::Decl(id) = key
            && opened
        {
            self.history.push(id);
            self.choose(id);
        }
    }

    fn fold_all(&mut self) {
        self.restart(Unfolding::new(&self.meta.roots), Goal::Home);
    }

    fn unfold_all(&mut self) {
        let whole = Unfolding::whole(&self.meta.roots, &self.store);
        self.restart(whole, Goal::Fit);
    }

    fn restart(&mut self, unfolding: Unfolding, goal: Goal) {
        self.unfolding = unfolding;
        self.refresh(None);
        self.canvas.aim(goal);
        let hidden = self
            .selected
            .is_none_or(|id| !self.is_visible(NodeKey::Decl(id)));
        if hidden {
            self.selected = self.meta.roots.first().copied();
            self.details.apart = false;
            if let Some(id) = self.selected {
                self.history.push(id);
            }
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let width = ui.ctx().content_rect().width();
        let mut target = None;
        let panel = Frame::new().fill(ui.visuals().panel_fill);
        if self.show_lists {
            let clicked = Panel::left("lists")
                .frame(panel)
                .default_size((width * 0.21).clamp(226.0, 330.0))
                .size_range(200.0..=(width * 0.35).max(210.0))
                .show(ui, |ui| self.ways.show(ui, &self.store, self.selected));
            target = clicked.inner;
        }
        let clicked = Panel::right("details")
            .frame(panel)
            .default_size((width * 0.29).clamp(300.0, 460.0))
            .size_range(270.0..=(width * 0.5).max(280.0))
            .show(ui, |ui| {
                self.details
                    .show(ui, &self.store, &self.meta, self.selected)
            });
        target = target.or(clicked.inner);
        let event = CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| self.canvas.show(ui, &self.store, self.selected))
            .inner;
        match event {
            Some(Event::Select(id)) => self.select(id),
            Some(Event::Approach(id)) => {
                self.select(id);
                self.canvas.approach(NodeKey::Decl(id));
            }
            Some(Event::Toggle(key)) => self.toggle(key),
            Some(Event::FoldAll) => self.fold_all(),
            Some(Event::UnfoldAll) => self.unfold_all(),
            None => {}
        }
        target = target.or(self.search.show(ui.ctx(), &self.store));
        if let Some(id) = target {
            self.select(id);
        }
        if self.fault.is_none() {
            self.fault = self.store.take_fault();
        }
        // A goal set after the canvas was drawn waits for the next frame.
        if !self.canvas.is_still() {
            ui.ctx().request_repaint();
        }
    }

    /// Check runs: same calls as the clicks they stand for.
    pub fn apply(&mut self, step: Step) {
        let find = |name: &str| {
            let id = self.store.find(name);
            if id.is_none() {
                eprintln!("unknown name: {name}");
            }
            id
        };
        match step {
            Step::Unfold(name) => match name.strip_prefix("lib:") {
                Some(name) => {
                    if let Some(id) = find(name) {
                        self.toggle(NodeKey::Library(id));
                    }
                }
                None => {
                    if let Some(id) = find(&name) {
                        self.toggle(NodeKey::Decl(id));
                    }
                }
            },
            Step::More(name) => {
                if let Some(id) = find(&name) {
                    self.toggle(NodeKey::More(Group::Project(id)));
                }
            }
            Step::Select(name) => {
                if let Some(id) = find(&name) {
                    self.select(id);
                }
            }
            Step::Tab(tab) => self.ways.tab = tab,
            Step::Part(part) => self.ways.backbone.part = part,
            Step::Most(most) => self.ways.backbone.set_most(most),
            Step::Outline(name) => {
                if let Some(id) = find(&name) {
                    self.ways.open_down_to(&self.store, id);
                }
            }
            Step::Search(text) => self.search.open_with(text),
            Step::Scroll(offset) => self.details.scroll = Some(offset),
            Step::Copy => self.details.open_copy = true,
            Step::Follow => self.details.follow = true,
            Step::Legend => self.canvas.legend = true,
            Step::UnfoldAll => self.unfold_all(),
            Step::Fit => self.canvas.aim(Goal::Fit),
            // The program handles them, whatever is on screen.
            Step::Lang(_) | Step::Point(_) => {}
        }
    }
}

pub fn info(ui: &mut Ui, atlas: &Atlas) {
    use crate::i18n::{Key, tf, tn};
    let meta = &atlas.meta;
    ui.set_max_width(460.0);
    let mut line = |text: String| ui.add(egui::Label::new(text).wrap());
    let path = atlas.store.path().display().to_string();
    line(tf(Key::InfoFile, &[("path", &path)]));
    line(tn(Key::CountSteps, meta.project));
    line(tn(Key::InfoLibrary, meta.library));
    for (key, name, value) in [
        (Key::InfoLean, "version", &meta.lean),
        (Key::InfoSource, "url", &meta.source_url),
        (Key::InfoLicense, "name", &meta.source_license),
    ] {
        if let Some(value) = value {
            line(tf(key, &[(name, value)]));
        }
    }
}
