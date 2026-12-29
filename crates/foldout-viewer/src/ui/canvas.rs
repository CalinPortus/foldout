//! The unfolding graph: pan, zoom, drawing, clicks.

use std::collections::HashMap;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Painter, Popup, PopupCloseBehavior,
    Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, Vec2,
    epaint::CubicBezierShape, pos2, vec2,
};

use super::minimap::{Branch, FADED, Minimap, Spot};
use super::theme::{Colors, Look, colors, small, strong_font};
use super::widgets::{self, kind_mark, one_row};
use crate::frame::{self, Camera, Request};
use crate::i18n::{Key, num, t, tf, tn};
use crate::layout::{self, Gaps, Item};
use crate::model::{DeclId, Group, Links, Node, NodeKey, Tone, View};
use crate::names;
use crate::store::{Brief, Store};

/// Three columns fit beside the two panels of the default window, names still readable.
const NODE_WIDTH: f32 = 220.0;
const COLUMN: f32 = NODE_WIDTH + 50.0;
const LIBRARY_WIDTH: f32 = 172.0;
const MORE_WIDTH: f32 = 132.0;
const NAME_SIZE: f32 = 12.5;
const NAME_ROW: f32 = 16.0;
/// Width of a JuliaMono character, relative to the font size.
const MONO_ADVANCE: f32 = 0.6;
const TEXT_LEFT: f32 = 30.0;
const TEXT_RIGHT: f32 = 16.0;
const MARKER: f32 = 9.0;
const GAPS: Gaps = Gaps {
    sibling: 11.0,
    group: 24.0,
};
const ZOOM_MIN: f32 = 0.08;
const ZOOM_MAX: f32 = 2.5;
/// Below: kind and size are hidden.
const ZOOM_NOTES: f32 = 0.62;
/// Below: names are hidden.
const ZOOM_NAMES: f32 = 0.36;
/// Smallest zoom chosen without asking: names and kinds stay readable.
const ZOOM_AUTO: f32 = 0.74;
/// Height of the band at the top of the canvas, which holds the buttons.
const TOOLBAR: f32 = 44.0;
/// Second row of the band, for the way back when the buttons leave no room for it.
const TRAIL_ROW: f32 = 36.0;
/// With more links than that, only two sorts are drawn: the one that places each node, and those
/// of the selected node and of the one under the pointer. 80,000 curves take 200 ms a frame.
const EDGES_MAX: usize = 4000;
/// Links of the selected step drawn at full strength.
const NEAR_FULL: f32 = 40.0;
const MOVE_SECONDS: f64 = 0.24;
/// Room kept around what is brought into view.
const MARGIN: f32 = 36.0;
/// Narrower, no map: two columns beside it would not be readable.
const MAP_CANVAS: f32 = 520.0;
/// Links drawn on the map: those that bring at least that many steps of their own.
const MAP_BRANCH: u64 = 30;

pub enum Event {
    Select(DeclId),
    /// The same, and comes close enough to read it.
    Approach(DeclId),
    Toggle(NodeKey),
    FoldAll,
    UnfoldAll,
}

/// Movement of the view to do once the size of the canvas is known.
#[derive(Clone, Debug)]
pub enum Goal {
    /// Roots on the left, normal size.
    Home,
    Fit,
    /// These nodes, and the steps that lead to the first one. See `frame`.
    Show(Vec<NodeKey>),
    /// The same for one node, only if it is not whole on screen.
    Reach(NodeKey),
}

#[derive(Clone, Copy)]
struct Slot {
    from: Pos2,
    to: Pos2,
    size: Vec2,
    /// Fades in.
    new: bool,
}

struct Flight {
    from: Camera,
    to: Camera,
    start: f64,
}

/// What makes a step stand out. In the order of the nodes.
#[derive(Clone, Copy, Default)]
struct Weight {
    /// From the number of steps that use it: size of its mark.
    fame: f32,
    /// From the number of steps of its own: width of the link that leads to it.
    load: f32,
}

impl Weight {
    /// On a scale of powers of ten: a few steps are used by hundreds, most by one or two.
    fn of(brief: &Brief) -> Self {
        let log = |n: u64| (n.max(1) as f32).log10();
        Self {
            fame: (log(brief.used_by) / 3.0).min(1.0).powi(2),
            load: (log(brief.dom_size) / 4.0).min(1.0),
        }
    }
}

/// Added to the radius of the mark of a step.
const FAME_RADIUS: f32 = 5.0;
/// Width of a link, relative to that of a link without weight.
const LOAD_WIDTH: f32 = 4.0;

pub struct Canvas {
    view: View,
    weights: Vec<Weight>,
    /// Steps with a mark larger than the others, the largest last.
    hubs: Vec<usize>,
    map: Minimap,
    links: Links,
    /// What stands out next to the selected step. Empty: all of it.
    tones: Vec<Tone>,
    /// Selection that `tones` stands for. `None`: to be computed again.
    toned: Option<Option<DeclId>>,
    /// The reader asked to see everything, until the next selection.
    whole: bool,
    /// A menu was open on the last frame: the next click closes it, and does nothing else.
    popup: bool,
    /// Steps that the theorems bring together.
    gathered: HashMap<DeclId, u64>,
    /// Width of the map, 0 when the whole graph fits on the canvas.
    map_width: f32,
    slots: HashMap<NodeKey, Slot>,
    camera: Camera,
    /// Zoom that the reader chose. A smaller one chosen to make room does not last.
    zoom: f32,
    flight: Option<Flight>,
    goal: Option<Goal>,
    /// Start of the current move of the nodes. `None`: to be set on the next frame.
    moving: Option<Option<f64>>,
    animate: bool,
    pub legend: bool,
    /// The band has its second row.
    tall_band: bool,
    /// The buttons leave no room for the way back: the second row may come.
    narrow: bool,
    /// Levels under the main theorem, whatever is unfolded.
    levels: u64,
    /// Height of the strip at the bottom, as last drawn.
    strip: f32,
}

fn node_text_columns() -> usize {
    ((NODE_WIDTH - TEXT_LEFT - TEXT_RIGHT) / (NAME_SIZE * MONO_ADVANCE)) as usize
}

fn name_rows(brief: &Brief) -> Vec<String> {
    let columns = node_text_columns();
    names::wrap(&names::fit(&brief.label, 3 * columns), columns, 3)
}

fn size_of(key: NodeKey, store: &Store) -> Vec2 {
    match key {
        NodeKey::Decl(id) => {
            let rows = store.brief(id).map_or(1, |b| name_rows(&b).len());
            vec2(NODE_WIDTH, 30.0 + NAME_ROW * rows as f32)
        }
        NodeKey::Library(_) => vec2(LIBRARY_WIDTH, 30.0),
        NodeKey::More(_) => vec2(MORE_WIDTH, 28.0),
    }
}

impl Canvas {
    pub fn new(
        animate: bool,
        links: Links,
        roots: &[DeclId],
        gathered: HashMap<DeclId, u64>,
    ) -> Self {
        Self {
            view: View::default(),
            weights: Vec::new(),
            hubs: Vec::new(),
            map: Minimap::default(),
            gathered,
            map_width: 0.0,
            slots: HashMap::new(),
            camera: Camera {
                center: Pos2::ZERO,
                zoom: 1.0,
            },
            zoom: 1.0,
            flight: None,
            goal: Some(Goal::Home),
            moving: None,
            animate,
            legend: false,
            tall_band: false,
            narrow: false,
            levels: links.levels(roots),
            links,
            tones: Vec::new(),
            toned: None,
            // The file opens with a step selected: the reader chose nothing yet.
            whole: true,
            popup: false,
            strip: 60.0,
        }
    }

    pub fn view(&self) -> &View {
        &self.view
    }

    pub fn aim(&mut self, goal: Goal) {
        self.goal = Some(goal);
    }

    /// A step was chosen: what is linked to it stands out.
    pub fn bring_out(&mut self) {
        self.whole = false;
    }

    /// Close enough to read it, however far the reader was.
    pub fn approach(&mut self, key: NodeKey) {
        self.zoom = self.zoom.max(ZOOM_AUTO);
        self.aim(Goal::Show(vec![key]));
    }

    pub fn is_still(&self) -> bool {
        self.goal.is_none() && self.flight.is_none() && self.moving.is_none()
    }

    /// Places a new set of nodes. `anchor` does not move.
    pub fn set_view(&mut self, view: View, anchor: Option<NodeKey>, store: &Store) {
        let sizes: Vec<Vec2> = view.nodes.iter().map(|n| size_of(n.key, store)).collect();
        let items: Vec<Item> = view
            .nodes
            .iter()
            .zip(&sizes)
            .map(|(n, size)| Item {
                parent: n.parent,
                height: size.y,
            })
            .collect();
        let tops = layout::place(&items, GAPS);
        let place = |i: usize| pos2(view.nodes[i].column as f32 * COLUMN, tops[i]);
        let shift = anchor
            .and_then(|key| Some(self.slots.get(&key)?.to.y - place(*view.index.get(&key)?).y))
            .unwrap_or(0.0);

        let mut slots = HashMap::with_capacity(view.nodes.len());
        for (i, node) in view.nodes.iter().enumerate() {
            let to = place(i) + vec2(0.0, shift);
            let old = self.slots.get(&node.key);
            // A new node slides out of its parent.
            let from = old.map_or_else(
                || {
                    let parent = node.parent.map(|p| view.nodes[p].key);
                    let slot: Option<&Slot> = parent.and_then(|key| slots.get(&key));
                    slot.map_or(to, |p| {
                        pos2(to.x - 40.0, p.to.y + (p.size.y - sizes[i].y) / 2.0)
                    })
                },
                |s| s.to,
            );
            slots.insert(
                node.key,
                Slot {
                    from,
                    to,
                    size: sizes[i],
                    new: old.is_none(),
                },
            );
        }
        self.slots = slots;
        self.view = view;
        self.weigh(store);
        self.toned = None;
        self.moving = self.animate.then_some(None);
    }

    /// Weight of each node, and the map.
    fn weigh(&mut self, store: &Store) {
        let rect = |node: &Node| {
            let slot = self.slots[&node.key];
            Rect::from_min_size(slot.to, slot.size)
        };
        let nodes = &self.view.nodes;
        let mut weights = Vec::with_capacity(nodes.len());
        let mut spots = Vec::with_capacity(nodes.len());
        let mut branches: Vec<Branch> = Vec::new();
        for node in nodes {
            let brief = match node.key {
                NodeKey::Decl(id) => store.brief(id),
                _ => None,
            };
            let weight = brief.as_deref().map(Weight::of).unwrap_or_default();
            spots.push(Spot {
                rect: rect(node),
                column: node.column,
                users: brief.as_ref().map_or(0, |b| b.used_by),
                gathers: match node.key {
                    NodeKey::Decl(id) => self.gathered.get(&id).copied().unwrap_or(0),
                    _ => 0,
                },
                look: brief.as_deref().map_or(Look::Library, Look::of),
            });
            if let (Some(parent), Some(brief)) = (node.parent, &brief)
                && brief.dom_size >= MAP_BRANCH
            {
                branches.push(Branch {
                    user: parent,
                    used: weights.len(),
                    width: 0.5 + 2.0 * weight.load,
                });
            }
            weights.push(weight);
        }
        self.hubs = (0..nodes.len())
            .filter(|&i| weights[i].fame > 0.1)
            .collect();
        self.hubs
            .sort_by(|&a, &b| weights[a].fame.total_cmp(&weights[b].fame));
        self.weights = weights;
        self.map = Minimap::new(spots, branches);
    }

    /// Brings out what is linked to the selected step.
    fn tone(&mut self, selected: Option<DeclId>, store: &Store) {
        let wanted =
            selected.filter(|&id| !self.whole && self.view.index.contains_key(&NodeKey::Decl(id)));
        if self.toned == Some(wanted) {
            return;
        }
        self.toned = Some(wanted);
        self.tones.clear();
        if let Some(id) = wanted {
            let cluster = self.links.cluster(id);
            for node in &self.view.nodes {
                let tone = match node.key {
                    NodeKey::Decl(id) => cluster.get(&id).copied(),
                    // The node of a list follows the step it belongs to.
                    _ => node.parent.map(|p| self.tones[p]),
                };
                self.tones.push(tone.unwrap_or(Tone::Apart));
            }
            // A main theorem alone in its file rests on everything: nothing to bring out.
            let root = store.brief(id).is_some_and(|brief| brief.is_root);
            if root && !self.tones.contains(&Tone::Apart) {
                self.tones.clear();
            }
        }
        self.map.set_tones(self.tones.clone());
    }

    /// Opacity of a node.
    fn shade(&self, i: usize) -> f32 {
        match self.tones.get(i) {
            Some(Tone::Apart) => FADED,
            _ => 1.0,
        }
    }

    /// The map comes when the canvas cannot hold the graph and the names of its steps.
    /// Whatever the camera shows: it must not come and go with the wheel.
    fn map_width(&self, size: Vec2) -> f32 {
        let free = vec2(size.x, size.y - TOOLBAR - self.strip);
        let graph = self.map.extent() * ZOOM_NOTES;
        let fits = graph.x <= free.x && graph.y <= free.y;
        if fits || size.x < MAP_CANVAS || free.y < 150.0 {
            0.0
        } else {
            (size.x * 0.16).clamp(76.0, 150.0)
        }
    }

    fn bounds(&self, keys: impl Iterator<Item = NodeKey>) -> Option<Rect> {
        keys.filter_map(|key| self.slots.get(&key))
            .map(|slot| Rect::from_min_size(slot.to, slot.size + vec2(MARKER, 0.0)))
            .reduce(Rect::union)
    }

    /// Camera that reaches a goal on a canvas of this size.
    /// The band at the top, the strip at the bottom and the map are not room for nodes.
    fn target(&self, goal: &Goal, size: Vec2) -> Option<Camera> {
        let band = match goal {
            // The second row must not hide what is brought into view.
            Goal::Show(_) | Goal::Reach(_) if self.narrow => TOOLBAR + TRAIL_ROW,
            _ => TOOLBAR,
        };
        let free = vec2(
            size.x - self.map_width,
            (size.y - band - self.strip).max(60.0),
        );
        let lift = |zoom: f32| vec2(-self.map_width, band - self.strip) / 2.0 / zoom;
        let from = self.camera.center + lift(self.camera.zoom);
        let camera = self.target_in(goal, free, from)?;
        Some(Camera {
            center: camera.center - lift(camera.zoom),
            ..camera
        })
    }

    /// `from`: point now at the centre of the free part.
    fn target_in(&self, goal: &Goal, size: Vec2, from: Pos2) -> Option<Camera> {
        let room = (size - Vec2::splat(2.0 * MARGIN)).max(Vec2::splat(50.0));
        let fit = |rect: Rect, max: f32| Camera {
            center: rect.center(),
            zoom: (room.x / rect.width())
                .min(room.y / rect.height())
                .clamp(ZOOM_MIN, max),
        };
        let all = || self.bounds(self.view.nodes.iter().map(|n| n.key));
        match goal {
            Goal::Home => {
                let roots = self.view.nodes.iter().filter(|n| n.parent.is_none());
                let rect = self.bounds(roots.map(|n| n.key))?;
                if self.view.nodes.iter().any(|n| n.column > 0) || rect.height() > room.y {
                    return Some(fit(all()?, 1.0));
                }
                // The root sits left of the centre: it unfolds to the right.
                let left = (size.x * 0.12).max(MARGIN).min(size.x - rect.width() - 8.0);
                let center = pos2(rect.left() - left + size.x / 2.0, rect.center().y);
                Some(Camera { center, zoom: 1.0 })
            }
            Goal::Fit => {
                let rect = all()?;
                let mut camera = fit(rect, 1.0);
                // Too tall even from afar: around the main theorem, not an empty middle.
                if rect.height() * camera.zoom > room.y {
                    let first = self.view.nodes.first().map(|n| n.key);
                    camera.center.y = self.bounds(first.into_iter())?.center().y;
                }
                Some(camera)
            }
            Goal::Show(keys) => {
                let node = self.bounds(keys.first().copied().into_iter())?;
                let before: Vec<Rect> = self
                    .steps_to(keys[0])
                    .filter_map(|key| self.bounds(std::iter::once(key)))
                    .collect();
                let nodes = self.view.nodes.iter().map(|n| n.key);
                let all: Vec<Rect> = nodes
                    .filter_map(|key| self.bounds(std::iter::once(key)))
                    .collect();
                Some(frame::frame(&Request {
                    size,
                    now: Camera {
                        center: from,
                        zoom: self.camera.zoom,
                    },
                    zoom: self.zoom,
                    readable: ZOOM_AUTO,
                    node,
                    group: self.bounds(keys.iter().copied())?,
                    before: &before,
                    all: &all,
                }))
            }
            Goal::Reach(key) => {
                let node = self.bounds(std::iter::once(*key))?;
                let view = Rect::from_center_size(from, size / self.camera.zoom);
                if view.contains_rect(node) {
                    return Some(Camera {
                        center: from,
                        zoom: self.camera.zoom,
                    });
                }
                self.target_in(&Goal::Show(vec![*key]), size, from)
            }
        }
    }

    /// Nodes that lead to this one, nearest first.
    fn steps_to(&self, key: NodeKey) -> impl Iterator<Item = NodeKey> {
        let parent = |i: usize| self.view.nodes[i].parent;
        let start = self.view.index.get(&key).and_then(|&i| parent(i));
        std::iter::successors(start, move |&i| parent(i)).map(|i| self.view.nodes[i].key)
    }

    /// Advances the moves. Returns the progress of the nodes, 1 when they are at rest.
    fn advance(&mut self, ui: &Ui, size: Vec2) -> f32 {
        let now = ui.input(|i| i.time);
        if let Some(goal) = self.goal.take()
            && let Some(to) = self.target(&goal, size)
        {
            if matches!(goal, Goal::Home | Goal::Fit) {
                // From too far to read names: the next step to show brings the view closer.
                self.zoom = if to.zoom < ZOOM_NAMES {
                    ZOOM_AUTO
                } else {
                    to.zoom
                };
            }
            let first = matches!(goal, Goal::Home) && self.flight.is_none();
            if self.animate && !(first && self.slots.len() <= 1) {
                self.flight = Some(Flight {
                    from: self.camera,
                    to,
                    start: now,
                });
            } else {
                self.camera = to;
            }
        }
        let ease = |start: f64| {
            let t = ((now - start) / MOVE_SECONDS).clamp(0.0, 1.0) as f32;
            1.0 - (1.0 - t).powi(3)
        };
        if let Some(flight) = &self.flight {
            let k = ease(flight.start);
            self.camera = Camera {
                center: flight.from.center.lerp(flight.to.center, k),
                zoom: egui::lerp(flight.from.zoom..=flight.to.zoom, k),
            };
            if k >= 1.0 {
                self.flight = None;
            }
        }
        let mut progress = 1.0;
        if let Some(start) = &mut self.moving {
            progress = ease(*start.get_or_insert(now));
            if progress >= 1.0 {
                self.moving = None;
            }
        }
        if !self.is_still() {
            ui.ctx().request_repaint();
        }
        progress
    }

    pub fn show(&mut self, ui: &mut Ui, store: &Store, selected: Option<DeclId>) -> Option<Event> {
        let rect = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(rect, Sense::click_and_drag());
        let palette = colors(ui.visuals());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, palette.canvas);
        self.map_width = self.map_width(rect.size());
        self.tone(selected, store);
        let progress = self.advance(ui, rect.size());
        self.pan_and_zoom(ui, &response, rect);
        let band = TOOLBAR + if self.tall_band { TRAIL_ROW } else { 0.0 };
        // The band at the top, the strip at the bottom and the map hide what is under them.
        let free = Rect::from_min_max(
            rect.min + vec2(0.0, band),
            rect.max - vec2(self.map_width, self.strip),
        );
        let map_area = Rect::from_min_max(free.right_top(), pos2(rect.right(), free.bottom()));
        let mut event = self.use_map(ui, map_area, rect, free, store);

        let camera = self.camera;
        let to_screen = |p: Pos2| rect.center() + (p - camera.center) * camera.zoom;
        let boxes: Vec<(Rect, f32)> = self
            .view
            .nodes
            .iter()
            .map(|node| {
                let slot = self.slots[&node.key];
                let at = slot.from.lerp(slot.to, progress);
                let alpha = if slot.new { progress } else { 1.0 };
                let min = to_screen(at);
                (Rect::from_min_size(min, slot.size * camera.zoom), alpha)
            })
            .collect();

        let pointer = response.hover_pos().filter(|p| free.contains(*p));
        let hovered = pointer.and_then(|p| self.hit(p, &boxes, store));
        let selected_key = selected.map(NodeKey::Decl);
        let hovered_key = hovered.map(|(i, _)| self.view.nodes[i].key);
        let crowded = self.view.edges.len() > EDGES_MAX;
        let is_near = |a: usize, b: usize| {
            [a, b].iter().any(|&i| {
                let key = Some(self.view.nodes[i].key);
                key == selected_key || key == hovered_key
            })
        };
        let near = self.view.edges.iter().filter(|(a, b)| is_near(*a, *b));
        // Hundreds of links to one step: pale, they show where they go and hide nothing.
        let strength = (NEAR_FULL / near.count().max(1) as f32).clamp(0.12, 1.0);
        for on_top in [false, true] {
            for &(a, b) in &self.view.edges {
                let near = is_near(a, b);
                let first = self.view.nodes[b].parent == Some(a);
                if near == on_top && (near || first || !crowded) {
                    // The link that places the step stays plain.
                    let near = near.then_some(if first { 1.0 } else { strength });
                    self.edge(&painter, palette, &boxes, a, b, near);
                }
            }
        }
        for (i, node) in self.view.nodes.iter().enumerate() {
            let (rect, alpha) = boxes[i];
            if !painter.clip_rect().expand(20.0).intersects(rect) {
                continue;
            }
            let mut painter = painter.clone();
            let on = hovered.is_some_and(|h| h.0 == i);
            painter.multiply_opacity(alpha * if on { 1.0 } else { self.shade(i) });
            let pen = Pen {
                painter: &painter,
                palette,
                zoom: camera.zoom,
                hovered: hovered.filter(|h| h.0 == i).map(|h| h.1),
            };
            match node.key {
                NodeKey::Decl(id) => {
                    if let Some(brief) = store.brief(id) {
                        let fame = self.weights[i].fame;
                        pen.decl(rect, node, &brief, fame, selected == Some(id));
                    }
                }
                NodeKey::Library(_) => pen.library(rect, node),
                NodeKey::More(_) => pen.more(rect, node),
            }
        }
        // From afar the largest marks spill over the steps around: painted last.
        if camera.zoom < ZOOM_NAMES {
            for &i in &self.hubs {
                let at = far_mark(boxes[i].0, camera.zoom);
                if painter.clip_rect().expand(20.0).contains(at)
                    && let NodeKey::Decl(id) = self.view.nodes[i].key
                    && let Some(brief) = store.brief(id)
                {
                    let r = far_radius(camera.zoom, self.weights[i].fame);
                    let mut painter = painter.clone();
                    painter.multiply_opacity(self.shade(i));
                    painter.circle_filled(at, r + 1.0, palette.canvas);
                    kind_mark(&painter, at, r, Look::of(&brief), palette);
                }
            }
        }
        if self.view.nodes.is_empty() {
            let galley = painter.layout(
                t(Key::CanvasNoRoot).to_owned(),
                FontId::proportional(15.0),
                palette.weak,
                (rect.width() - 80.0).max(100.0),
            );
            painter.galley(rect.center() - galley.size() / 2.0, galley, palette.weak);
        }
        self.start_hint(&painter, palette, &boxes, store);

        let band = Rect::from_min_max(rect.min, pos2(rect.right(), free.top()));
        painter.rect_filled(band, 0.0, palette.canvas);
        let line = Stroke::new(1.0, palette.line);
        painter.hline(band.x_range(), band.bottom(), line);
        if map_area.is_positive() {
            let to_graph = |p: Pos2| camera.center + (p - rect.center()) / camera.zoom;
            let seen = Rect::from_min_max(to_graph(free.min), to_graph(free.max));
            let at = selected_key.and_then(|key| self.view.index.get(&key).copied());
            self.map.paint(&painter, palette, map_area, seen, at);
        }
        let asked = self.toolbar(ui, rect, free, &boxes, selected_key, store);
        event = event.or(asked);
        self.strip = legend_strip(&painter, palette, rect);
        if let Some((i, on_marker)) = hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            let node = &self.view.nodes[i];
            // The second click of a pair is also a click: test the pair first.
            if response.double_clicked()
                && let NodeKey::Decl(id) = node.key
                && self.has_marker(node, store)
                && !on_marker
            {
                event = Some(Event::Toggle(NodeKey::Decl(id)));
            } else if response.clicked() {
                event = Some(match node.key {
                    NodeKey::Decl(id) if !on_marker => Event::Select(id),
                    key => Event::Toggle(key),
                });
            }
            let node = node.clone();
            response.on_hover_ui_at_pointer(|ui| node_tooltip(ui, &node, on_marker, store));
        } else if response.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        } else if response.clicked() && pointer.is_some() && !self.popup {
            self.whole = true;
        }
        // The legend keeps its own state, the other menus are known to the window.
        self.popup = self.legend || Popup::is_any_open(ui.ctx());
        event
    }

    /// Click or drag on the map: the canvas goes there. Click on a landmark: opens it.
    fn use_map(
        &mut self,
        ui: &Ui,
        area: Rect,
        rect: Rect,
        free: Rect,
        store: &Store,
    ) -> Option<Event> {
        if !area.is_positive() {
            return None;
        }
        let id = ui.scope_id().with("minimap");
        let response = ui
            .interact(area, id, Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::PointingHand);
        let pointer = response.interact_pointer_pos();
        let mark = |p: Pos2| match self.view.nodes[self.map.landmark(area, p)?].key {
            NodeKey::Decl(id) => Some(id),
            _ => None,
        };
        if response.clicked()
            && let Some(id) = pointer.and_then(mark)
        {
            return Some(Event::Approach(id));
        }
        let to = if response.clicked() {
            let spot = pointer.and_then(|p| self.map.nearest(area, p));
            spot.and_then(|i| self.bounds(std::iter::once(self.view.nodes[i].key)))
                .map(|rect| rect.center())
        } else if response.dragged() {
            pointer.and_then(|p| self.map.graph(area, p))
        } else {
            None
        };
        let over = response.hover_pos().and_then(mark);
        let middle = free.center() - rect.center();
        if let Some(to) = to {
            self.flight = None;
            self.camera.center = to - middle / self.camera.zoom;
        }
        // Under the pointer there is the map: the middle of the canvas stays still.
        if response.hovered() && self.wheel(ui, middle) {
            self.flight = None;
        }
        response.on_hover_ui_at_pointer(|ui| match over.and_then(|id| store.brief(id)) {
            Some(brief) => widgets::brief_tooltip(ui, &brief),
            None => {
                ui.set_max_width(260.0);
                ui.label(t(Key::MapHint));
            }
        });
        None
    }

    fn pan_and_zoom(&mut self, ui: &Ui, response: &Response, rect: Rect) {
        let mut touched = false;
        if response.dragged() {
            self.camera.center -= response.drag_delta() / self.camera.zoom;
            touched = response.drag_delta() != Vec2::ZERO;
        }
        // Over the canvas itself, not over the legend or an open window.
        if let Some(pointer) = response.hover_pos() {
            touched |= self.wheel(ui, pointer - rect.center());
        }
        if touched {
            // The reader takes over.
            self.flight = None;
        }
    }

    /// Zooms around a place that stays still, given from the centre of the canvas.
    fn wheel(&mut self, ui: &Ui, still: Vec2) -> bool {
        let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta(), i.zoom_delta()));
        let mut touched = false;
        let factor = pinch * (scroll.y * 0.0022).exp();
        if factor != 1.0 {
            let zoom = (self.camera.zoom * factor).clamp(ZOOM_MIN, ZOOM_MAX);
            self.camera.center += still / self.camera.zoom - still / zoom;
            self.camera.zoom = zoom;
            self.zoom = zoom;
            touched = true;
        }
        if scroll.x != 0.0 {
            self.camera.center.x -= scroll.x / self.camera.zoom;
            touched = true;
        }
        touched
    }

    fn has_marker(&self, node: &Node, store: &Store) -> bool {
        match node.key {
            NodeKey::Decl(id) => store.brief(id).is_some_and(|b| !b.external && b.deps > 0),
            NodeKey::Library(_) => true,
            NodeKey::More(_) => false,
        }
    }

    /// Node under the pointer, and whether the pointer is on its fold marker.
    fn hit(&self, p: Pos2, boxes: &[(Rect, f32)], store: &Store) -> Option<(usize, bool)> {
        let reach = (MARKER * self.camera.zoom + 5.0).max(9.0);
        let marker = (0..boxes.len()).rev().find(|&i| {
            boxes[i].0.right_center().distance(p) <= reach
                && self.has_marker(&self.view.nodes[i], store)
        });
        // From afar a large mark is the easiest target, and hides the steps around it.
        let zoom = self.camera.zoom;
        let mut hubs = self.hubs.iter().rev().copied();
        let hub = hubs.find(|&i| {
            let r = far_radius(zoom, self.weights[i].fame);
            zoom < ZOOM_NAMES && far_mark(boxes[i].0, zoom).distance(p) <= r
        });
        if let Some(i) = hub {
            return Some((i, false));
        }
        marker.map(|i| (i, true)).or_else(|| {
            let i = (0..boxes.len()).rev().find(|&i| boxes[i].0.contains(p))?;
            Some((i, false))
        })
    }

    fn edge(
        &self,
        painter: &Painter,
        palette: &Colors,
        boxes: &[(Rect, f32)],
        a: usize,
        b: usize,
        near: Option<f32>,
    ) {
        let ((from, _), (to, alpha)) = (boxes[a], boxes[b]);
        let zoom = self.camera.zoom;
        // The link that places a step carries its weight: the others would repeat it.
        let first = self.view.nodes[b].parent == Some(a);
        let load = if first { self.weights[b].load } else { 0.0 };
        let base = 1.3 * (1.0 + (LOAD_WIDTH - 1.0) * load);
        let width = near.map_or(base, |strength| base.max(1.0 + strength)) * zoom.clamp(0.45, 1.3);
        let shade = self.shade(a).min(self.shade(b));
        let color = near.map_or(palette.edge.gamma_multiply(shade), |strength| {
            palette.accent.gamma_multiply(strength)
        });
        let stroke = Stroke::new(width, color.gamma_multiply(alpha));
        let across = |x: f32| vec2(x * zoom, 0.0);
        let (column_a, column_b) = (self.view.nodes[a].column, self.view.nodes[b].column);
        // Points of the curve, and the side its end comes from.
        let (points, side) = if column_b > column_a {
            let start = from.right_center() + across(MARKER);
            let end = to.left_center();
            let bend = vec2(((end.x - start.x) * 0.5).max(18.0 * zoom), 0.0);
            ([start, start + bend, end - bend, end], -1.0)
        } else {
            // Below the point where the plain links arrive.
            let low = vec2(0.0, 8.0 * zoom);
            let start = from.left_center() + low;
            if column_b == column_a {
                // Around the left side: the nodes in between would hide a straight line.
                let end = to.left_center() + low;
                let bend =
                    across(26.0) + vec2(((end.y - start.y).abs() * 0.1).min(26.0 * zoom), 0.0);
                ([start, start - bend, end - bend, end], -1.0)
            } else {
                let end = to.right_center() + low * 2.0;
                let bend = vec2(((start.x - end.x) * 0.5).max(18.0 * zoom), 0.0);
                ([start, start - bend, end + bend, end], 1.0)
            }
        };
        let hull = Rect::from_points(&points).expand(4.0);
        if !painter.clip_rect().intersects(hull) {
            return;
        }
        let curve =
            CubicBezierShape::from_points_stroke(points, false, Color32::TRANSPARENT, stroke);
        if column_b > column_a {
            painter.add(curve);
            return;
        }
        let scale = zoom.max(0.5);
        let line = curve.flatten(Some(0.6));
        let (dash, gap) = (6.0 * scale, 4.0 * scale);
        for (before, run) in visible_runs(&line, painter.clip_rect().expand(20.0)) {
            // Same dashes as those of the whole line: they do not slide with the view.
            let start = (dash + gap) - before.rem_euclid(dash + gap);
            painter.extend(Shape::dashed_line_with_offset(
                &run,
                stroke,
                &[dash],
                &[gap],
                start,
            ));
        }
        let tip = points[3];
        let size = 7.0 * scale;
        painter.add(Shape::convex_polygon(
            vec![
                tip,
                tip + vec2(size * side, -size * 0.55),
                tip + vec2(size * side, size * 0.55),
            ],
            stroke.color,
            Stroke::NONE,
        ));
    }

    /// Shown until the reader unfolds something.
    fn start_hint(
        &self,
        painter: &Painter,
        palette: &Colors,
        boxes: &[(Rect, f32)],
        store: &Store,
    ) {
        let [node] = &self.view.nodes[..] else { return };
        if node.open || !self.has_marker(node, store) {
            return;
        }
        let rect = boxes[0].0;
        let start = rect.right_center() + vec2(MARKER * self.camera.zoom + 10.0, 0.0);
        let room = painter.clip_rect().right() - start.x - 16.0;
        let font = FontId::proportional(14.0);
        let text = t(Key::CanvasStart).to_owned();
        // Beside the marker if there is room, else under the node.
        let (pos, width) = if room > 210.0 {
            (start, room.min(230.0))
        } else {
            let left = rect.left() + 4.0;
            let width = painter.clip_rect().right() - left - 16.0;
            (pos2(left, rect.bottom() + 24.0), width)
        };
        let galley = painter.layout(text, font, palette.weak, width.max(80.0));
        let pos = if room > 210.0 {
            painter.text(
                pos,
                Align2::LEFT_CENTER,
                "←",
                FontId::proportional(15.0),
                palette.weak,
            );
            pos + vec2(22.0, -galley.size().y / 2.0)
        } else {
            pos
        };
        painter.galley(pos, galley, palette.weak);
    }

    fn toolbar(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        free: Rect,
        boxes: &[(Rect, f32)],
        selected: Option<NodeKey>,
        store: &Store,
    ) -> Option<Event> {
        let mut event = None;
        let area = Rect::from_min_max(rect.min + vec2(12.0, 8.0), rect.max - vec2(12.0, 8.0));
        let builder = UiBuilder::new()
            .id_salt("canvas toolbar")
            .max_rect(area)
            .layout(egui::Layout::right_to_left(egui::Align::Min));
        let buttons = ui.scope_builder(builder, |ui| {
            let enabled = !self.view.nodes.is_empty();
            let fit = ui.add_enabled(enabled, egui::Button::new(t(Key::BarFit)));
            if fit.on_hover_text(t(Key::BarFitHint)).clicked() {
                self.goal = Some(Goal::Fit);
            }
            let legend = ui.button(t(Key::LegendTitle));
            if legend.clicked() {
                self.legend = !self.legend;
            }
            let palette = colors(ui.visuals());
            Popup::from_response(&legend)
                .align(egui::RectAlign::BOTTOM_END)
                .open_bool(&mut self.legend)
                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                .show(|ui| {
                    ui.set_width(330.0);
                    ui.spacing_mut().item_spacing.y = 5.0;
                    legend_rows(ui, palette);
                });
            let unfolded = self.view.nodes.iter().any(|n| n.parent.is_some());
            let fold = ui.add_enabled(unfolded, egui::Button::new(t(Key::BarFoldAll)));
            if fold.on_hover_text(t(Key::BarFoldAllHint)).clicked() {
                event = Some(Event::FoldAll);
            }
            let text = tf(Key::BarUnfoldAll, &[("n", &num(self.levels))]);
            let unfold = ui.add_enabled(self.levels > 0, egui::Button::new(text));
            let hint = tn(Key::BarUnfoldAllHint, self.levels);
            if unfold.on_hover_text(hint).clicked() {
                event = Some(Event::UnfoldAll);
            }
            ui.min_rect().left()
        });
        let mut hidden: Vec<DeclId> = selected
            .into_iter()
            .flat_map(|key| std::iter::once(key).chain(self.steps_to(key)))
            .filter(|key| {
                let node = self.view.index.get(key).map(|&i| boxes[i].0);
                node.is_some_and(|node| !free.contains_rect(node))
            })
            .filter_map(|key| match key {
                NodeKey::Decl(id) => Some(id),
                _ => None,
            })
            .collect();
        hidden.reverse();
        if self.is_still() {
            let beside =
                Rect::from_min_max(area.min, pos2(buttons.inner - 10.0, area.min.y + 28.0));
            self.narrow = trail_room(beside) < 2;
            let tall = self.narrow && trail_room(beside) < hidden.len();
            if tall != self.tall_band {
                // The next frame draws the band at its new height.
                self.tall_band = tall;
                ui.ctx().request_repaint();
            } else if !hidden.is_empty() {
                let row = if tall {
                    let min = area.min + vec2(0.0, TRAIL_ROW);
                    Rect::from_min_size(min, vec2(area.width(), 28.0))
                } else {
                    beside
                };
                event = event.or(trail(ui, row, &hidden, store).map(Event::Select));
            }
        }
        event
    }
}

/// Narrower, a name is cut beyond recognition.
const TRAIL_LEAST: f32 = 150.0;
const TRAIL_ARROW: f32 = 16.0;

/// Number of steps that the way back can show there.
fn trail_room(area: Rect) -> usize {
    ((area.width() / (TRAIL_LEAST + TRAIL_ARROW)) as usize).min(3)
}

/// Way back to the steps that lead to the selected one and are out of sight.
/// The main theorem first, then the nearest ones, as many as fit.
fn trail(ui: &mut Ui, area: Rect, steps: &[DeclId], store: &Store) -> Option<DeclId> {
    const MOST: f32 = 230.0;
    let fit = trail_room(area);
    if fit == 0 {
        return None;
    }
    let cut = steps.len() > fit;
    let shown: Vec<DeclId> = match (cut, fit) {
        (false, _) => steps.to_vec(),
        (true, 1) => vec![steps[steps.len() - 1]],
        (true, _) => std::iter::once(steps[0])
            .chain(steps[steps.len() + 1 - fit..].iter().copied())
            .collect(),
    };
    let width = (area.width() / shown.len() as f32 - TRAIL_ARROW).min(MOST);
    let palette = colors(ui.visuals());
    let columns = ((width - 18.0) / widgets::mono_width(ui, NAME_SIZE)).max(1.0) as usize;
    let mut chosen = None;
    let builder = UiBuilder::new().id_salt("trail").max_rect(area);
    ui.scope_builder(builder, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            for (i, id) in shown.iter().enumerate() {
                let Some(brief) = store.brief(*id) else {
                    continue;
                };
                let name = egui::RichText::new(names::fit(&brief.label, columns))
                    .font(FontId::monospace(NAME_SIZE));
                let button = ui.button(name).on_hover_ui(|ui| {
                    ui.label(small(t(Key::TrailHint), palette));
                    widgets::brief_tooltip(ui, &brief);
                });
                if button.clicked() {
                    chosen = Some(*id);
                }
                let gap = cut && i == 0 && fit > 1;
                ui.label(small(if gap { "› … ›" } else { "›" }, palette));
            }
        });
    });
    chosen
}

/// Always visible at the bottom: marks with one word each, and how to move.
/// Returns its height.
fn legend_strip(painter: &Painter, palette: &Colors, rect: Rect) -> f32 {
    const ROW: f32 = 20.0;
    let font = FontId::proportional(12.5);
    let area = rect.shrink2(vec2(14.0, 8.0));
    let layout = |key: Key| painter.layout_no_wrap(t(key).to_owned(), font.clone(), palette.weak);
    let mut rows: Vec<Vec<_>> = vec![Vec::new()];
    let mut x = 0.0;
    for (key, look) in [
        (Key::KindTheorem, Look::Theorem),
        (Key::KindDefinition, Look::Definition),
        (Key::LegendTypeShort, Look::Notion),
        (Key::KindAxiom, Look::Axiom),
        (Key::LegendLibraryShort, Look::Library),
    ] {
        let galley = layout(key);
        let width = galley.size().x + 32.0;
        if x + width > area.width() && x > 0.0 {
            rows.push(Vec::new());
            x = 0.0;
        }
        if let Some(row) = rows.last_mut() {
            row.push((x, look, galley));
        }
        x += width;
    }
    let help = t(Key::CanvasHelp).to_owned();
    let help = painter.layout(help, font.clone(), palette.weak, area.width());
    let top = area.bottom() - ROW * rows.len() as f32 - help.size().y - 2.0;
    let back = Rect::from_min_max(pos2(rect.left(), top - 6.0), rect.max);
    painter.rect_filled(back, 0.0, palette.canvas);
    painter.hline(back.x_range(), back.top(), Stroke::new(1.0, palette.line));
    let middle = |row: usize, height: f32| top + ROW * (row as f32 + 0.5) - height / 2.0;
    for (i, row) in rows.into_iter().enumerate() {
        for (x, look, galley) in row {
            let y = middle(i, 0.0);
            kind_mark(painter, pos2(area.left() + x + 5.0, y), 5.0, look, palette);
            let pos = pos2(area.left() + x + 15.0, middle(i, galley.size().y));
            painter.galley(pos, galley, palette.weak);
        }
    }
    let pos = pos2(area.left(), area.bottom() - help.size().y);
    painter.galley(pos, help, palette.weak);
    back.height()
}

fn legend_rows(ui: &mut Ui, palette: &Colors) {
    let row = |ui: &mut Ui, key: Key, draw: &dyn Fn(&Painter, Rect)| {
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(24.0, 17.0), Sense::hover());
            draw(ui.painter(), rect);
            ui.add(egui::Label::new(small(t(key), palette)).wrap());
        });
    };
    for (key, look) in [
        (Key::LegendTheorem, Look::Theorem),
        (Key::LegendDefinition, Look::Definition),
        (Key::LegendType, Look::Notion),
        (Key::LegendAxiom, Look::Axiom),
        (Key::LegendLibrary, Look::Library),
    ] {
        row(ui, key, &|painter, rect| {
            kind_mark(painter, rect.center(), 5.0, look, palette);
        });
    }
    let sample = |rect: Rect| Rect::from_center_size(rect.center(), vec2(17.0, 11.0));
    row(ui, Key::LegendMain, &|painter, rect| {
        let rect = sample(rect);
        painter.rect(
            rect,
            CornerRadius::same(3),
            palette.node,
            Stroke::new(1.0, palette.theorem),
            StrokeKind::Middle,
        );
        widgets::outline_rect(
            painter,
            rect.expand(2.5),
            5,
            Stroke::new(1.0, palette.theorem),
        );
    });
    row(ui, Key::LegendSheets, &|painter, rect| {
        let rect = sample(rect).translate(vec2(-2.0, -1.0));
        for k in [2.0, 1.0, 0.0] {
            painter.rect(
                rect.translate(Vec2::splat(k * 2.5)),
                CornerRadius::same(3),
                palette.node,
                Stroke::new(1.0, palette.edge),
                StrokeKind::Middle,
            );
        }
    });
    row(ui, Key::LegendUsed, &|painter, rect| {
        let (left, right) = (rect.left_center(), rect.right_center());
        kind_mark(painter, left + vec2(4.0, 0.0), 3.5, Look::Theorem, palette);
        kind_mark(painter, right - vec2(8.0, 0.0), 8.0, Look::Theorem, palette);
    });
    row(ui, Key::LegendWide, &|painter, rect| {
        for (y, width) in [(-4.0, 1.3), (3.0, 4.5)] {
            let line = [rect.left_center(), rect.right_center() - vec2(3.0, 0.0)];
            let line = line.map(|p| p + vec2(0.0, y));
            painter.line_segment(line, Stroke::new(width, palette.edge));
        }
    });
    row(ui, Key::LegendPale, &|painter, rect| {
        for (x, strength) in [(-5.5, 1.0), (5.5, FADED)] {
            let rect = Rect::from_center_size(rect.center() + vec2(x, 0.0), vec2(9.0, 11.0));
            let stroke = Stroke::new(1.2, palette.weak.gamma_multiply(strength));
            painter.rect_stroke(rect, 2.0, stroke, StrokeKind::Middle);
        }
    });
    row(ui, Key::LegendMap, &|painter, rect| {
        let rect = Rect::from_center_size(rect.center(), vec2(9.0, 16.0));
        painter.rect_filled(rect, 1.0, palette.edge);
        let seen = Rect::from_center_size(rect.center(), vec2(13.0, 6.0));
        let stroke = Stroke::new(1.5, palette.accent);
        painter.rect_stroke(seen, 1.0, stroke, StrokeKind::Middle);
    });
    row(ui, Key::LegendBack, &|painter, rect| {
        let line = [rect.left_center(), rect.right_center() - vec2(3.0, 0.0)];
        painter.extend(Shape::dashed_line(
            &line,
            Stroke::new(1.5, palette.edge),
            4.0,
            3.0,
        ));
    });
}

fn node_tooltip(ui: &mut Ui, node: &Node, on_marker: bool, store: &Store) {
    match node.key {
        NodeKey::Decl(_) if on_marker => {
            let key = if node.open {
                Key::NodeFold
            } else {
                Key::NodeUnfold
            };
            ui.label(t(key));
        }
        NodeKey::Decl(id) => {
            if let Some(brief) = store.brief(id) {
                widgets::brief_tooltip(ui, &brief);
            }
        }
        NodeKey::Library(_) if node.open => {
            ui.label(t(Key::NodeFold));
        }
        NodeKey::Library(_) => {
            ui.set_max_width(320.0);
            ui.label(t(Key::NodeLibraryHint));
        }
        NodeKey::More(_) => {
            ui.label(t(Key::NodeMoreHint));
        }
    }
}

/// Number of sheets drawn behind a node.
fn sheets(dom_size: u64) -> u32 {
    match dom_size {
        0 => 0,
        1..10 => 1,
        10..100 => 2,
        _ => 3,
    }
}

/// Parts of a line inside a rectangle, each with the length of the line before it.
/// A link of a large graph is thousands of times longer than the screen:
/// all its dashes would take hundreds of megabytes.
fn visible_runs(line: &[Pos2], clip: Rect) -> Vec<(f32, Vec<Pos2>)> {
    let mut runs: Vec<(f32, Vec<Pos2>)> = Vec::new();
    let mut before = 0.0;
    let mut joined = false;
    for pair in line.windows(2) {
        let (a, step) = (pair[0], pair[1] - pair[0]);
        // Part of the segment within the four sides, from 0 to 1.
        let (mut from, mut to) = (0.0f32, 1.0f32);
        for (start, step, min, max) in [
            (a.x, step.x, clip.left(), clip.right()),
            (a.y, step.y, clip.top(), clip.bottom()),
        ] {
            if step == 0.0 {
                if start < min || start > max {
                    to = -1.0;
                }
                continue;
            }
            let (enter, leave) = ((min - start) / step, (max - start) / step);
            from = from.max(enter.min(leave));
            to = to.min(enter.max(leave));
        }
        if from < to {
            match runs.last_mut() {
                Some((_, run)) if joined && from == 0.0 => run.push(a + step * to),
                _ => {
                    let start = before + step.length() * from;
                    runs.push((start, vec![a + step * from, a + step * to]));
                }
            }
        }
        joined = from < to && to == 1.0;
        before += step.length();
    }
    runs
}

/// Centre of the mark of a step, too far to read its name.
fn far_mark(rect: Rect, zoom: f32) -> Pos2 {
    pos2(rect.left() + 16.0 * zoom, rect.center().y)
}

fn far_radius(zoom: f32, fame: f32) -> f32 {
    // Beside a name it stays in its place. Further away it stands out, whatever the zoom.
    let extra = if zoom < ZOOM_NAMES { 1.0 } else { zoom };
    (6.5 * zoom).max(2.5) + FAME_RADIUS * fame * extra
}

struct Pen<'a> {
    painter: &'a Painter,
    palette: &'static Colors,
    zoom: f32,
    /// `Some(true)`: the pointer is on the fold marker.
    hovered: Option<bool>,
}

impl Pen<'_> {
    fn radius(&self, r: f32) -> CornerRadius {
        CornerRadius::same((r * self.zoom).round().clamp(1.0, 40.0) as u8)
    }

    /// Steps of half a point: a continuous zoom must not rasterise a new font at each frame.
    fn font_size(&self, size: f32) -> f32 {
        ((size * self.zoom * 2.0).round() / 2.0).max(1.0)
    }

    fn marker(&self, rect: Rect, open: bool, color: Color32) {
        let center = rect.right_center();
        let hot = self.hovered == Some(true);
        let r = MARKER * self.zoom * if hot { 1.18 } else { 1.0 };
        let (fill, ink) = if hot {
            (color, self.palette.node)
        } else {
            (self.palette.node, color)
        };
        let stroke = Stroke::new((1.5 * self.zoom).max(0.8), color);
        self.painter.circle(center, r, fill, stroke);
        if self.zoom < 0.3 {
            return;
        }
        let ink = Stroke::new((1.7 * self.zoom).max(1.0), ink);
        let arm = r * 0.5;
        self.painter
            .line_segment([center - vec2(arm, 0.0), center + vec2(arm, 0.0)], ink);
        if !open {
            self.painter
                .line_segment([center - vec2(0.0, arm), center + vec2(0.0, arm)], ink);
        }
    }

    fn decl(&self, rect: Rect, node: &Node, brief: &Brief, fame: f32, selected: bool) {
        let (z, palette) = (self.zoom, self.palette);
        let look = Look::of(brief);
        let color = look.color(palette);
        let radius = self.radius(8.0);
        for k in (1..=sheets(brief.dom_size)).rev() {
            self.painter.rect(
                rect.translate(Vec2::splat(k as f32 * 3.5 * z)),
                radius,
                palette.node,
                Stroke::new(z.clamp(0.5, 1.0), palette.edge),
                StrokeKind::Inside,
            );
        }
        let border = if selected {
            Stroke::new((2.5 * z).max(1.5), palette.accent)
        } else if self.hovered == Some(false) {
            Stroke::new((1.5 * z).max(1.0), palette.accent)
        } else if brief.is_root {
            Stroke::new((1.3 * z).max(0.8), color)
        } else {
            Stroke::new(z.clamp(0.6, 1.0), palette.border)
        };
        let fill = if selected {
            palette.selected
        } else {
            palette.node
        };
        self.painter
            .rect(rect, radius, fill, border, StrokeKind::Inside);
        if brief.is_root {
            let ring = rect.expand((3.5 * z).max(2.0));
            let thin = Stroke::new((1.2 * z).max(0.8), border.color);
            self.painter
                .rect_stroke(ring, self.radius(11.0), thin, StrokeKind::Inside);
        }

        if z >= ZOOM_NOTES {
            let rows = name_rows(brief);
            let first = rect.top() + 14.0 * z;
            kind_mark(
                self.painter,
                pos2(rect.left() + 16.0 * z, first),
                (5.5 + FAME_RADIUS * fame) * z,
                look,
                palette,
            );
            let font = FontId::monospace(self.font_size(NAME_SIZE));
            let left = rect.left() + TEXT_LEFT * z;
            for (i, row) in rows.iter().enumerate() {
                self.painter.text(
                    pos2(left, first + i as f32 * NAME_ROW * z),
                    Align2::LEFT_CENTER,
                    row,
                    font.clone(),
                    palette.text,
                );
            }
            let mut facts = vec![t(brief.kind_label()).to_owned()];
            // The main theorem holds the whole proof: its size is on the top bar.
            if brief.dom_size > 0 && !brief.is_root {
                facts.push(tn(Key::NodeOwn, brief.dom_size));
            }
            let y = first + (rows.len() as f32 * NAME_ROW + 1.0) * z;
            let font = FontId::proportional(self.font_size(11.5));
            let room = rect.right() - MARKER * z - 2.0 - left;
            let fits = |text: &str| {
                let layout = |font| self.painter.layout_no_wrap(text.to_owned(), font, color);
                layout(font.clone()).size().x <= room
            };
            let module = brief.module.as_ref().map_or("", |module| &module.label);
            let (mut note, mut kept) = widgets::second_line(&facts, module, fits);
            // The file tells two nodes of the same name apart: it goes before the size.
            if !note.ends_with(module) {
                facts.truncate(1);
                (note, kept) = widgets::second_line(&facts, module, fits);
            }
            if kept == 0 {
                note = facts.swap_remove(0);
            }
            let galley = one_row(self.painter, &note, font, palette.weak, room);
            let pos = pos2(left, y - galley.size().y / 2.0);
            self.painter.galley(pos, galley, palette.weak);
        } else {
            kind_mark(
                self.painter,
                far_mark(rect, z),
                far_radius(z, fame),
                look,
                palette,
            );
            if z >= ZOOM_NAMES {
                // Larger than the zoom asks for: a name alone must stay legible.
                let size = self.font_size(17.0).min(rect.height() * 0.6);
                let room = rect.width() - (TEXT_LEFT + 14.0) * z;
                let columns = (room / (size * MONO_ADVANCE)).max(1.0) as usize;
                self.painter.text(
                    pos2(rect.left() + (TEXT_LEFT + 2.0) * z, rect.center().y),
                    Align2::LEFT_CENTER,
                    names::fit(&brief.label, columns),
                    FontId::monospace(size),
                    palette.text,
                );
            }
        }
        if !brief.external && brief.deps > 0 {
            self.marker(rect, node.open, color);
        }
    }

    /// Rounded label with an optional mark, for the nodes that stand for a list.
    fn pill(&self, rect: Rect, text: &str, left: f32, border: Color32) {
        let stroke = if self.hovered.is_some() {
            Stroke::new(1.5, self.palette.accent)
        } else {
            Stroke::new(1.0, border)
        };
        self.painter.rect(
            rect,
            self.radius(15.0),
            self.palette.canvas,
            stroke,
            StrokeKind::Inside,
        );
        if self.zoom >= ZOOM_NAMES {
            let size = self.font_size(if self.zoom < ZOOM_NOTES { 16.0 } else { 13.0 });
            let mut font = strong_font(size);
            font.family = egui::FontFamily::Proportional;
            self.painter.text(
                rect.left_center() + vec2(left * self.zoom, 0.0),
                Align2::LEFT_CENTER,
                text,
                font,
                self.palette.text,
            );
        }
    }

    fn library(&self, rect: Rect, node: &Node) {
        let text = tf(Key::NodeLibrary, &[("n", &num(node.count as u64))]);
        self.pill(rect, &text, 30.0, self.palette.border);
        kind_mark(
            self.painter,
            rect.left_center() + vec2(16.0 * self.zoom, 0.0),
            5.5 * self.zoom,
            Look::Library,
            self.palette,
        );
        self.marker(rect, node.open, self.palette.neutral);
    }

    fn more(&self, rect: Rect, node: &Node) {
        let text = tn(Key::NodeMore, node.count as u64);
        self.pill(rect, &text, 14.0, self.palette.accent.gamma_multiply(0.6));
    }
}

/// List that a click on this node opens or closes.
pub fn group_of(key: NodeKey) -> Group {
    match key {
        NodeKey::Decl(id) => Group::Project(id),
        NodeKey::Library(id) => Group::Library(id),
        NodeKey::More(group) => group,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_visible_part_of_a_line_is_kept() {
        let clip = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 100.0));
        let runs = |line: &[(f32, f32)]| {
            let line: Vec<Pos2> = line.iter().map(|(x, y)| pos2(*x, *y)).collect();
            visible_runs(&line, clip)
        };
        // Straight through, far longer than the screen.
        let through = runs(&[(50.0, -1000.0), (50.0, 90_000.0)]);
        assert_eq!(through.len(), 1);
        assert!((through[0].0 - 1000.0).abs() < 0.1);
        assert!(through[0].1.iter().all(|p| clip.expand(0.1).contains(*p)));
        // Inside, with a corner: one run, whole.
        let inside = [(10.0, 10.0), (50.0, 10.0), (50.0, 60.0)];
        let whole = inside.map(|(x, y)| pos2(x, y)).to_vec();
        assert_eq!(runs(&inside), [(0.0, whole)]);
        // Leaves and comes back: two runs.
        let back = runs(&[(50.0, 50.0), (150.0, 50.0), (150.0, 60.0), (50.0, 60.0)]);
        assert_eq!(
            back.iter().map(|run| run.0).collect::<Vec<_>>(),
            [0.0, 160.0]
        );
        // Beside.
        assert!(runs(&[(-10.0, 0.0), (-10.0, 100.0), (50.0, 200.0)]).is_empty());
    }
}
