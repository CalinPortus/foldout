//! Map of the whole unfolded graph, beside the canvas.
//!
//! - An unfolded proof is far taller than wide: each direction has its own scale, to fill the map.
//! - Steps are smaller than a pixel there: they are counted by cell, a full cell is darker.
//! - Landmarks are drawn over the rest: the steps used the most, and the theorems that gather
//!   the most steps. The first are mostly definitions, a theorem serves few steps.

use std::sync::Arc;

use eframe::egui::{
    Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, pos2, vec2,
};

use super::theme::{Colors, Look};
use super::widgets::kind_mark;
use crate::model::Tone;

/// Number of landmarks of each sort: more would hide the shape.
const MOST_USED: usize = 12;
const THEOREMS: usize = 6;
/// Used by fewer steps, a step is no landmark.
const LEAST_USERS: u64 = 5;
/// A theorem that gathers fewer steps is no landmark.
pub const LEAST_GATHERED: u64 = 5;
/// Height of a cell, in points.
const CELL: f32 = 2.0;
/// Largest scale: a small graph is not blown up.
const SCALE_MAX: f32 = 0.2;
/// Opacity of what has no link with the selected step.
pub const FADED: f32 = 0.25;
const PADDING: f32 = 9.0;
/// The view stays visible, however small it is on the map.
const VIEW_MIN: f32 = 16.0;

/// A step on the graph, before any camera.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub rect: Rect,
    pub column: usize,
    pub users: u64,
    /// Steps that a theorem gathers, see `Store::gathered`. 0 for the rest.
    pub gathers: u64,
    pub look: Look,
}

/// Link wide enough to be drawn.
#[derive(Clone, Copy, Debug)]
pub struct Branch {
    /// Indices of the steps.
    pub user: usize,
    pub used: usize,
    pub width: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Landmark {
    /// Index in `spots`.
    spot: usize,
    radius: f32,
}

struct Drawn {
    area: Rect,
    ink: Color32,
    shapes: Vec<Shape>,
}

#[derive(Default)]
pub struct Minimap {
    spots: Vec<Spot>,
    branches: Vec<Branch>,
    bounds: Option<Rect>,
    /// The last one is painted over the others.
    landmarks: Vec<Landmark>,
    /// In the order of `spots`. Empty: nothing stands out.
    tones: Vec<Tone>,
    drawn: Option<Drawn>,
}

/// From the graph to the map.
#[derive(Clone, Copy, Debug)]
struct Frame {
    from: Pos2,
    to: Pos2,
    scale: Vec2,
}

impl Frame {
    fn new(bounds: Rect, area: Rect) -> Self {
        let room = area.shrink(PADDING).size().max(Vec2::splat(1.0));
        let size = bounds.size().max(Vec2::splat(1.0));
        Self {
            from: bounds.center(),
            to: area.center(),
            scale: (room / size).min(Vec2::splat(SCALE_MAX)),
        }
    }

    fn map(&self, p: Pos2) -> Pos2 {
        self.to + (p - self.from) * self.scale
    }

    fn graph(&self, p: Pos2) -> Pos2 {
        self.from + (p - self.to) / self.scale
    }

    fn rect(&self, rect: Rect) -> Rect {
        Rect::from_min_max(self.map(rect.min), self.map(rect.max))
    }
}

/// On a scale of powers of ten, `full` or more for the largest mark.
fn radius(count: u64, full: f32) -> f32 {
    3.0 + 3.0 * ((count.max(1) as f32).log10() / full).min(1.0)
}

/// The largest ones, the smallest first.
fn largest(spots: &[Spot], count: fn(&Spot) -> u64, least: u64, most: usize) -> Vec<usize> {
    let mut found: Vec<usize> = (0..spots.len())
        .filter(|&i| count(&spots[i]) >= least)
        .collect();
    found.sort_by_key(|&i| std::cmp::Reverse(count(&spots[i])));
    found.truncate(most);
    found.reverse();
    found
}

impl Minimap {
    pub fn new(spots: Vec<Spot>, branches: Vec<Branch>) -> Self {
        let theorems = largest(&spots, |s| s.gathers, LEAST_GATHERED, THEOREMS);
        let used = largest(&spots, |s| s.users, LEAST_USERS, MOST_USED);
        let used = used.into_iter().filter(|i| !theorems.contains(i));
        let mut landmarks: Vec<Landmark> = used
            .map(|spot| Landmark {
                spot,
                radius: radius(spots[spot].users, 3.0),
            })
            .collect();
        // Fewer, and in the thick of the most used steps: over them.
        landmarks.extend(theorems.iter().map(|&spot| Landmark {
            spot,
            radius: radius(spots[spot].gathers, 4.0),
        }));
        Self {
            bounds: spots.iter().map(|s| s.rect).reduce(Rect::union),
            spots,
            branches,
            landmarks,
            tones: Vec::new(),
            drawn: None,
        }
    }

    /// Steps to bring out. In the order of the spots, or empty.
    pub fn set_tones(&mut self, tones: Vec<Tone>) {
        self.tones = tones;
        self.drawn = None;
    }

    /// Without a selection every step has its usual colour.
    fn tone(&self, i: usize) -> Tone {
        self.tones.get(i).copied().unwrap_or(Tone::Linked)
    }

    /// Size of the graph.
    pub fn extent(&self) -> Vec2 {
        self.bounds.map_or(Vec2::ZERO, |b| b.size())
    }

    /// Point of the graph under a point of the map, within the graph.
    pub fn graph(&self, area: Rect, p: Pos2) -> Option<Pos2> {
        let bounds = self.bounds?;
        Some(bounds.clamp(Frame::new(bounds, area).graph(p)))
    }

    /// Landmark under the pointer, the one on top first.
    pub fn landmark(&self, area: Rect, p: Pos2) -> Option<usize> {
        let frame = Frame::new(self.bounds?, area);
        let mark = self.landmarks.iter().rev().find(|mark| {
            let at = frame.map(self.spots[mark.spot].rect.center());
            at.distance(p) <= mark.radius + 2.0
        })?;
        Some(mark.spot)
    }

    /// Step nearest to a point of the map: a click between two steps must not show an empty place.
    pub fn nearest(&self, area: Rect, p: Pos2) -> Option<usize> {
        let frame = Frame::new(self.bounds?, area);
        let far = |i: usize| frame.rect(self.spots[i].rect).distance_sq_to_pos(p);
        (0..self.spots.len()).min_by(|&a, &b| far(a).total_cmp(&far(b)))
    }

    /// `view`: part of the graph now on the canvas. `selected`: index of a step.
    pub fn paint(
        &mut self,
        painter: &Painter,
        palette: &Colors,
        area: Rect,
        view: Rect,
        selected: Option<usize>,
    ) {
        painter.rect_filled(area, 0.0, palette.canvas);
        painter.vline(area.left(), area.y_range(), Stroke::new(1.0, palette.line));
        let Some(bounds) = self.bounds else { return };
        let frame = Frame::new(bounds, area);
        let ink = palette.weak;
        let fresh = |d: &Drawn| d.area == area && d.ink == ink;
        if !self.drawn.as_ref().is_some_and(fresh) {
            let shapes = self.shapes(frame, area, palette);
            self.drawn = Some(Drawn { area, ink, shapes });
        }
        let painter = painter.with_clip_rect(area);
        if let Some(drawn) = &self.drawn {
            painter.extend(drawn.shapes.iter().cloned());
        }
        for &Landmark { spot, radius: r } in &self.landmarks {
            let mut painter = painter.clone();
            if self.tone(spot) == Tone::Apart {
                painter.multiply_opacity(FADED);
            }
            let spot = &self.spots[spot];
            let at = frame.map(spot.rect.center());
            painter.circle_filled(at, r + 1.5, palette.canvas);
            kind_mark(&painter, at, r, spot.look, palette);
        }
        let seen = frame.rect(view);
        let seen = Rect::from_center_size(seen.center(), seen.size().max(Vec2::splat(VIEW_MIN)));
        let seen = seen.intersect(area.shrink(1.5));
        if seen.is_positive() {
            painter.rect(
                seen,
                2.0,
                palette.accent.gamma_multiply(0.14),
                Stroke::new(1.5, palette.accent),
                StrokeKind::Inside,
            );
        }
        if let Some(spot) = selected.and_then(|i| self.spots.get(i)) {
            let at = frame.map(spot.rect.center());
            painter.circle(at, 2.5, palette.text, Stroke::new(1.0, palette.canvas));
        }
    }

    /// What does not depend on the camera. Kept from one frame to the next.
    fn shapes(&self, frame: Frame, area: Rect, palette: &Colors) -> Vec<Shape> {
        let mut out = Vec::new();
        for branch in &self.branches {
            let (user, used) = (self.spots[branch.user].rect, self.spots[branch.used].rect);
            let a = frame.map(user.right_center());
            let b = frame.map(used.left_center());
            let tone = self.tone(branch.user).min(self.tone(branch.used));
            let faded = if tone == Tone::Apart { FADED } else { 1.0 };
            let color = palette.edge.gamma_multiply(faded);
            let middle = (a.x + b.x) / 2.0;
            let line = vec![a, pos2(middle, a.y), pos2(middle, b.y), b];
            out.push(Shape::line(line, Stroke::new(branch.width, color)));
        }
        let rows = (area.height() / CELL).ceil() as usize + 1;
        let columns = self.spots.iter().map(|s| s.column + 1).max().unwrap_or(0);
        // Part of each cell that steps cover, and the left and right of the column.
        let mut cover = vec![0.0f32; rows * columns];
        let mut tones = vec![Tone::Apart; rows * columns];
        let mut sides = vec![(f32::MAX, f32::MIN); columns];
        for (i, spot) in self.spots.iter().enumerate() {
            let rect = frame.rect(spot.rect);
            let side = &mut sides[spot.column];
            *side = (side.0.min(rect.left()), side.1.max(rect.right()));
            let (top, bottom) = (rect.top() - area.top(), rect.bottom() - area.top());
            let first = (top / CELL).max(0.0) as usize;
            let last = ((bottom / CELL).max(0.0) as usize).min(rows - 1);
            for row in first..=last {
                let start = row as f32 * CELL;
                let part = bottom.min(start + CELL) - top.max(start);
                cover[spot.column * rows + row] += part.max(0.0) / CELL;
                // One step to bring out is enough for the cell.
                let tone = &mut tones[spot.column * rows + row];
                *tone = self.tone(i).max(*tone);
            }
        }
        let mut mesh = Mesh::default();
        for (column, (left, right)) in sides.into_iter().enumerate() {
            for row in 0..rows {
                let part = cover[column * rows + row];
                if part > 0.0 {
                    let min = pos2(left, area.top() + row as f32 * CELL);
                    let size = vec2((right - left).max(1.5), CELL);
                    // A lone step stays visible.
                    let full = 0.35 + 0.5 * part.min(1.0);
                    let color = match tones[column * rows + row] {
                        Tone::Apart => palette.weak.gamma_multiply(full * FADED),
                        Tone::Linked => palette.weak.gamma_multiply(full),
                        Tone::Direct => palette.text,
                    };
                    mesh.add_colored_rect(Rect::from_min_size(min, size), color);
                }
            }
        }
        out.push(Shape::Mesh(Arc::new(mesh)));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect::from_min_max(pos2(900.0, 80.0), pos2(1010.0, 700.0));

    fn spot(column: usize, y: f32, users: u64) -> Spot {
        Spot {
            rect: Rect::from_min_size(pos2(column as f32 * 270.0, y), vec2(220.0, 46.0)),
            column,
            users,
            gathers: 0,
            look: Look::Theorem,
        }
    }

    fn tall() -> Minimap {
        let spots = (0..5000).map(|i| spot(i % 23, i as f32 * 60.0, (i % 700) as u64));
        Minimap::new(spots.collect(), Vec::new())
    }

    #[test]
    fn the_whole_graph_is_on_the_map() {
        let map = tall();
        let frame = Frame::new(map.bounds.unwrap(), AREA);
        for spot in &map.spots {
            assert!(AREA.contains_rect(frame.rect(spot.rect)));
        }
        let drawn = frame.rect(map.bounds.unwrap());
        assert!(drawn.width() > 80.0 && drawn.height() > 580.0, "{drawn:?}");
    }

    #[test]
    fn a_point_of_the_map_leads_to_its_step() {
        let map = tall();
        let frame = Frame::new(map.bounds.unwrap(), AREA);
        for i in [0, 1234, 4999] {
            let center = map.spots[i].rect.center();
            let back = map.graph(AREA, frame.map(center)).unwrap();
            assert!((back - center).length() < 1.0, "{back} {center}");
            let near = map.nearest(AREA, frame.map(center)).unwrap();
            assert_eq!(map.spots[near].column, map.spots[i].column);
        }
        let outside = map.graph(AREA, pos2(0.0, 0.0)).unwrap();
        assert!(map.bounds.unwrap().contains(outside));
    }

    #[test]
    fn landmarks_are_the_most_used() {
        let map = Minimap::new(
            vec![
                spot(0, 0.0, 0),
                spot(1, 0.0, 4),
                spot(1, 900.0, 80),
                spot(2, 0.0, 9),
            ],
            Vec::new(),
        );
        let marks = |map: &Minimap| map.landmarks.iter().map(|m| m.spot).collect::<Vec<_>>();
        assert_eq!(marks(&map), [3, 2]);
        let frame = Frame::new(map.bounds.unwrap(), AREA);
        let at = frame.map(map.spots[2].rect.center());
        assert_eq!(map.landmark(AREA, at), Some(2));
        assert_eq!(map.landmark(AREA, AREA.min), None);
        assert_eq!(tall().landmarks.len(), MOST_USED);

        // Theorems have their own places, and are painted last. One mark for each step.
        let mut spots: Vec<Spot> = (0..40).map(|i| spot(i, 0.0, 10 + i as u64)).collect();
        for (i, spot) in spots.iter_mut().enumerate().skip(30) {
            spot.gathers = 100 - i as u64;
        }
        let map = Minimap::new(spots, Vec::new());
        assert_eq!(
            marks(&map)[marks(&map).len() - THEOREMS..],
            [35, 34, 33, 32, 31, 30]
        );
        assert_eq!(marks(&map).len(), MOST_USED);
    }

    #[test]
    fn nothing_to_show() {
        let map = Minimap::default();
        assert_eq!(map.extent(), Vec2::ZERO);
        assert!(map.graph(AREA, AREA.center()).is_none());
        assert!(map.nearest(AREA, AREA.center()).is_none());
    }
}
