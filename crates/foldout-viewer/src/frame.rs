//! Where to look: the part of the graph to show after a node opens or is chosen. Pure function.
//!
//! In this order:
//! 1. the node and what it just showed;
//! 2. as many of the steps that lead to it as a readable zoom allows, nearest first;
//! 3. no node cut by the left or right edge, when a move or a smaller zoom avoids it;
//! 4. the largest zoom, then the smallest move.

use eframe::egui::{Pos2, Rect, Vec2, pos2};

/// Room kept around the nodes, on screen.
pub const PAD: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// Point of the graph at the centre of the free part of the canvas.
    pub center: Pos2,
    pub zoom: f32,
}

pub struct Request<'a> {
    /// Free part of the canvas, on screen.
    pub size: Vec2,
    pub now: Camera,
    /// Zoom that the reader chose, never exceeded.
    pub zoom: f32,
    /// Below, names are hard to read: never chosen without asking.
    pub readable: f32,
    /// Shown whatever happens.
    pub node: Rect,
    /// `node` and what it just showed.
    pub group: Rect,
    /// Steps that lead to `node`, nearest first.
    pub before: &'a [Rect],
    /// Every node.
    pub all: &'a [Rect],
}

pub fn frame(request: &Request<'_>) -> Camera {
    let least = request.readable.min(request.zoom);
    let target = widen(request, least);

    // Edges of the columns, left to right.
    let mut lefts: Vec<f32> = request.all.iter().map(|r| r.left()).collect();
    let mut rights: Vec<f32> = request.all.iter().map(|r| r.right()).collect();
    for list in [&mut lefts, &mut rights] {
        list.sort_by(f32::total_cmp);
        list.dedup();
    }
    lefts.retain(|x| *x <= target.left());
    rights.retain(|x| *x >= target.right());

    let base = zoom_for(target, request, least);
    let nearest = |zoom: f32| {
        let half = request.size.x / 2.0 / zoom;
        let pad = PAD / zoom;
        let (low, high) = (target.right() + pad - half, target.left() - pad + half);
        if low <= high {
            request.now.center.x.clamp(low, high)
        } else {
            target.center().x
        }
    };
    let mut choices = vec![(base, nearest(base))];
    for &left in &lefts {
        for &right in &rights {
            // Exactly these columns.
            let zoom = ((request.size.x - 2.0 * PAD) / (right - left)).min(base);
            if zoom < least {
                break;
            }
            let half = request.size.x / 2.0 / zoom;
            choices.push((zoom, left - PAD / zoom + half));
            choices.push((zoom, right + PAD / zoom - half));
        }
    }

    let mut best: Option<((usize, f32, f32), Camera)> = None;
    for (zoom, x) in choices {
        let y = vertical(request, target, zoom);
        let camera = Camera {
            center: pos2(x, y),
            zoom,
        };
        let view = Rect::from_center_size(camera.center, request.size / zoom);
        // Half a point of rounding is allowed.
        let whole = view.left() <= target.left() - PAD / zoom + 0.5
            && view.right() >= target.right() + PAD / zoom - 0.5;
        if !whole && best.is_some() {
            continue;
        }
        let cut = request.all.iter().filter(|r| is_cut(**r, view)).count();
        let cost = (cut, -zoom, (x - request.now.center.x).abs());
        if best.is_none_or(|(least, _)| cost < least) {
            best = Some((cost, camera));
        }
    }
    best.map_or(request.now, |(_, camera)| camera)
}

/// Crosses the left or the right edge of the view, at a height that is on screen.
pub fn is_cut(node: Rect, view: Rect) -> bool {
    let level = node.top() < view.bottom() && node.bottom() > view.top();
    let crosses = |x: f32| node.left() < x - 0.5 && node.right() > x + 0.5;
    level && (crosses(view.left()) || crosses(view.right()))
}

/// The group, with the longest line of steps before it that fits.
fn widen(request: &Request<'_>, least: f32) -> Rect {
    let room = (request.size - Vec2::splat(2.0 * PAD)).max(Vec2::splat(1.0));
    let tall = request.group.height() * least > room.y;
    (0..=request.before.len())
        .rev()
        .map(|n| {
            request.before[..n]
                .iter()
                .fold(request.group, |a, b| a.union(*b))
        })
        .find(|rect| rect.width() * least <= room.x && (tall || rect.height() * least <= room.y))
        .unwrap_or(request.group)
}

/// Largest zoom that shows all of it. A side that would need an unreadable zoom does not count.
fn zoom_for(rect: Rect, request: &Request<'_>, least: f32) -> f32 {
    let room = (request.size - Vec2::splat(2.0 * PAD)).max(Vec2::splat(1.0));
    [room.x / rect.width(), room.y / rect.height()]
        .into_iter()
        .filter(|zoom| *zoom >= least)
        .fold(request.zoom, f32::min)
}

/// The smallest move that shows the target. When it is too tall, its top: most important first.
fn vertical(request: &Request<'_>, target: Rect, zoom: f32) -> f32 {
    let half = request.size.y / 2.0 / zoom;
    let pad = PAD / zoom;
    let within = |y: f32, top: f32, bottom: f32| {
        let (low, high) = (bottom + pad - half, top - pad + half);
        if low <= high {
            y.clamp(low, high)
        } else {
            high
        }
    };
    let y = within(request.now.center.y, target.top(), target.bottom());
    let y = within(y, request.group.top(), request.group.bottom());
    within(y, request.node.top(), request.node.bottom())
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::vec2;

    const WIDTH: f32 = 229.0;
    const PITCH: f32 = 270.0;

    fn node(column: usize, top: f32) -> Rect {
        Rect::from_min_size(pos2(column as f32 * PITCH, top), vec2(WIDTH, 46.0))
    }

    /// A chain: each column holds ten nodes, the middle one opens the next column.
    fn columns(n: usize) -> Vec<Vec<Rect>> {
        (0..n)
            .map(|c| {
                let rows = if c == 0 { 1 } else { 10 };
                let top = -28.5 * rows as f32;
                (0..rows).map(|r| node(c, top + 57.0 * r as f32)).collect()
            })
            .collect()
    }

    struct Case {
        columns: Vec<Vec<Rect>>,
        size: Vec2,
        zoom: f32,
    }

    impl Case {
        fn middle(&self, c: usize) -> Rect {
            self.columns[c][self.columns[c].len() / 2]
        }

        /// Opens the middle node of column `c`, whose children are the next column.
        fn open(&self, c: usize, now: Camera) -> (Camera, Rect) {
            let all: Vec<Rect> = self.columns[..=c + 1].iter().flatten().copied().collect();
            let node = self.middle(c);
            let group = self.columns[c + 1].iter().fold(node, |a, b| a.union(*b));
            let before: Vec<Rect> = (0..c).rev().map(|c| self.middle(c)).collect();
            let camera = frame(&Request {
                size: self.size,
                now,
                zoom: self.zoom,
                readable: 0.74,
                node,
                group,
                before: &before,
                all: &all,
            });
            let view = Rect::from_center_size(camera.center, self.size / camera.zoom);
            for rect in &all {
                assert!(
                    !is_cut(*rect, view),
                    "{:?}: {rect:?} is cut by {view:?}",
                    self.size
                );
            }
            assert!(view.contains_rect(node), "{:?}", self.size);
            assert!(view.left() <= group.left() && view.right() >= group.right());
            assert!(camera.zoom >= 0.74 && camera.zoom <= self.zoom.max(0.74));
            (camera, view)
        }
    }

    #[test]
    fn no_node_is_cut_while_a_reader_goes_deeper() {
        for size in [
            vec2(480.0, 540.0),
            vec2(640.0, 700.0),
            vec2(720.0, 700.0),
            vec2(1130.0, 900.0),
            vec2(2300.0, 1200.0),
        ] {
            let case = Case {
                columns: columns(9),
                size,
                zoom: 1.0,
            };
            let mut now = Camera {
                center: pos2(size.x * 0.38, 0.0),
                zoom: 1.0,
            };
            for c in 0..8 {
                now = case.open(c, now).0;
            }
        }
    }

    #[test]
    fn two_levels_keep_the_start_whole() {
        for size in [vec2(640.0, 700.0), vec2(720.0, 700.0), vec2(1130.0, 900.0)] {
            let case = Case {
                columns: columns(3),
                size,
                zoom: 1.0,
            };
            let start = Camera {
                center: pos2(size.x * 0.38, 0.0),
                zoom: 1.0,
            };
            let (first, _) = case.open(0, start);
            let (_, view) = case.open(1, first);
            assert!(view.contains_rect(case.middle(0)), "{size:?}");
        }
    }

    #[test]
    fn nothing_moves_when_all_is_in_view() {
        let case = Case {
            columns: columns(2),
            size: vec2(900.0, 900.0),
            zoom: 1.0,
        };
        let now = Camera {
            center: pos2(300.0, 10.0),
            zoom: 1.0,
        };
        assert_eq!(case.open(0, now).0, now);
    }

    /// Too tall for a readable zoom: the first entries and the node stay in view.
    #[test]
    fn a_long_list_shows_its_top() {
        let node = node(0, 0.0);
        let list: Vec<Rect> = (0..14)
            .map(|r| self::node(1, -400.0 + 60.0 * r as f32))
            .collect();
        let group = list.iter().fold(node, |a, b| a.union(*b));
        let mut all = list.clone();
        all.push(node);
        let size = vec2(640.0, 500.0);
        let camera = frame(&Request {
            size,
            now: Camera {
                center: pos2(200.0, 0.0),
                zoom: 1.0,
            },
            zoom: 1.0,
            readable: 0.74,
            node,
            group,
            before: &[],
            all: &all,
        });
        let view = Rect::from_center_size(camera.center, size / camera.zoom);
        assert!(
            view.contains_rect(node) && view.contains_rect(list[0]),
            "{view:?}"
        );
    }

    /// The reader zoomed out: the zoom stays, unless a larger one was never asked for.
    #[test]
    fn a_smaller_zoom_is_kept() {
        let case = Case {
            columns: columns(4),
            size: vec2(640.0, 700.0),
            zoom: 0.5,
        };
        let all: Vec<Rect> = case.columns.iter().flatten().copied().collect();
        let node = case.middle(2);
        let camera = frame(&Request {
            size: case.size,
            now: Camera {
                center: pos2(300.0, 0.0),
                zoom: 0.5,
            },
            zoom: 0.5,
            readable: 0.74,
            node,
            group: node,
            before: &[],
            all: &all,
        });
        assert!((camera.zoom - 0.5).abs() < 0.01);
    }
}
