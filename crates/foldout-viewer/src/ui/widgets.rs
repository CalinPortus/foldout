//! Pieces shared by the panels: kind marks, declaration rows, Lean text, readings.

use std::ops::Range;
use std::sync::Arc;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Galley, Label, Margin, Painter, Pos2, Rect,
    Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
    text::{LayoutJob, TextFormat, TextWrapping},
    text_selection::LabelSelectionState,
    vec2,
};

use super::theme::{BODY, CODE, Colors, Look, SMALL, colors, inline_font, small, title};
use crate::i18n::{Key, t, tf, tn};
use crate::markup::{self, Line, Span};
use crate::mentions::{Meaning, Mention, Mentions};
use crate::model::DeclId;
use crate::names;
use crate::signs;
use crate::store::{Brief, Store};

/// Shape and colour of a kind. `r` is the outer radius.
pub fn kind_mark(painter: &Painter, center: Pos2, r: f32, look: Look, colors: &Colors) {
    let color = look.color(colors);
    let shape = |points: &[(f32, f32)]| {
        let points = points.iter().map(|(x, y)| center + vec2(*x, *y) * r);
        Shape::convex_polygon(points.collect(), color, Stroke::NONE)
    };
    match look {
        Look::Theorem => {
            painter.circle_filled(center, r * 0.92, color);
        }
        Look::Definition => {
            let rect = Rect::from_center_size(center, Vec2::splat(r * 1.65));
            painter.rect_filled(rect, CornerRadius::same(1), color);
        }
        Look::Notion => {
            painter.add(shape(&[
                (0.0, -1.15),
                (1.15, 0.0),
                (0.0, 1.15),
                (-1.15, 0.0),
            ]));
        }
        Look::Axiom => {
            painter.add(shape(&[(0.0, -1.05), (1.1, 0.85), (-1.1, 0.85)]));
        }
        Look::Library => {
            painter.circle_stroke(center, r * 0.78, Stroke::new((r * 0.36).max(1.0), color));
        }
        Look::Other => {
            painter.circle_filled(center, r * 0.5, color);
        }
    }
}

pub fn mono_width(ui: &Ui, size: f32) -> f32 {
    ui.fonts_mut(|f| f.glyph_width(&FontId::monospace(size), '0'))
        .max(1.0)
}

/// One row, cut at the end when it is too wide.
pub fn one_row(
    painter: &Painter,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> Arc<Galley> {
    let mut job = LayoutJob::single_section(text.to_owned(), TextFormat::simple(font, color));
    job.wrap = TextWrapping::truncate_at_width(width.max(0.0));
    painter.layout_job(job)
}

#[derive(Default)]
pub struct RowStyle<'a> {
    pub selected: bool,
    /// Second line, small. The most useful first: what does not fit goes from the end.
    pub facts: Vec<String>,
    /// Short text on the right.
    pub tag: Option<&'a str>,
    pub tag_hint: Option<&'a str>,
    /// Space kept on the left.
    pub indent: f32,
    /// Shows the name with the namespace of the roots.
    pub whole: bool,
    /// A neighbour has the same last component.
    pub alike: bool,
}

/// Clickable row naming a declaration. Full width, full name on hover.
pub fn decl_row(ui: &mut Ui, brief: &Brief, style: RowStyle<'_>) -> Response {
    let two_lines = !style.facts.is_empty();
    let height = if two_lines { 42.0 } else { 26.0 };
    // Number of facts on the row.
    let mut kept = 0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    response.widget_info(|| {
        let module = brief.module.as_ref().map(|m| format!(" ({})", m.name));
        let name = brief.display.clone() + &module.unwrap_or_default();
        WidgetInfo::selected(egui::Role::Button, true, style.selected, name)
    });
    if ui.is_rect_visible(rect) {
        let colors = colors(ui.visuals());
        let painter = ui.painter_at(rect);
        let fill = if style.selected {
            colors.selected
        } else if response.hovered() || response.has_focus() {
            colors.hovered
        } else {
            Color32::TRANSPARENT
        };
        painter.rect_filled(rect, CornerRadius::same(5), fill);
        let row_y = if two_lines {
            rect.top() + 13.0
        } else {
            rect.center().y
        };
        let mark_x = rect.left() + style.indent + 12.0;
        kind_mark(
            &painter,
            Pos2::new(mark_x, row_y),
            5.0,
            Look::of(brief),
            colors,
        );
        let left = mark_x + 13.0;
        let mut right = rect.right() - 8.0;
        if let Some(tag) = style.tag {
            let font = FontId::proportional(SMALL - 1.0);
            let galley = one_row(&painter, tag, font, colors.weak, rect.width() * 0.5);
            right -= galley.size().x;
            painter.galley(
                Pos2::new(right, row_y - galley.size().y / 2.0),
                galley,
                colors.weak,
            );
            right -= 6.0;
        }
        let full = if style.whole {
            &brief.display
        } else {
            &brief.label
        };
        let font = FontId::proportional(SMALL);
        let wide = |text: &str| {
            let galley = painter.layout_no_wrap(text.to_owned(), font.clone(), colors.weak);
            galley.size().x
        };
        let width = rect.right() - 8.0 - left;
        let fits = |text: &str| wide(text) <= width;
        // Beside the name, on at most half of the row.
        let module = brief.module.as_ref().and_then(|module| {
            let most = (right - left) * 0.5;
            names::fit_end(&module.label, |end| wide(end) <= most)
        });
        if let Some(module) = &module {
            right -= wide(module) + 8.0;
        }
        let room = ((right - left) / mono_width(ui, CODE)).floor().max(1.0) as usize;
        let name = match style.alike {
            true => names::fit_apart(full, room),
            false => names::fit(full, room),
        };
        // What tells two names apart goes on the second line when the first one cuts it.
        let mut namespace = names::namespace(full);
        let near = [
            names::last_component(namespace),
            names::last_component(full),
        ]
        .join(".");
        if !two_lines || name == *full || name.ends_with(&near) {
            namespace = "";
        }
        // A first line cut in the namespace shows its start already.
        let shows_start = name.contains("….");
        let adds = |text: &str| fits(text) && !(shows_start && text.ends_with('…'));
        let note;
        (note, kept) = second_line(&style.facts, namespace, adds);
        let name = painter.text(
            Pos2::new(left, row_y),
            Align2::LEFT_CENTER,
            name,
            FontId::monospace(CODE),
            colors.text,
        );
        if let Some(module) = module {
            painter.text(
                Pos2::new(name.right() + 8.0, row_y),
                Align2::LEFT_CENTER,
                module,
                font.clone(),
                colors.weak,
            );
        }
        if two_lines {
            let galley = one_row(&painter, &note, font, colors.weak, width);
            painter.galley(Pos2::new(left, rect.top() + 22.0), galley, colors.weak);
        }
    }
    let hint = style.tag_hint;
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_ui(|ui| {
            brief_tooltip(ui, brief);
            if kept < style.facts.len() {
                let colors = colors(ui.visuals());
                ui.label(small(style.facts[kept..].join(FACTS), colors));
            }
            if let Some(hint) = hint {
                ui.label(hint);
            }
        })
}

/// Up to a full stop and a space.
pub fn first_sentence(text: &str) -> &str {
    let end = text.find(". ").map_or(text.len(), |at| at + 1);
    &text[..end]
}

/// Between two facts.
const FACTS: &str = " · ";

/// The first facts that fit on one line, and how many they are, then the namespace.
/// A fact is whole or left out: "rests on 1…" would be a false number.
/// The namespace loses its start, which most of the names of a list share.
pub fn second_line(
    facts: &[String],
    namespace: &str,
    fits: impl Fn(&str) -> bool,
) -> (String, usize) {
    let (mut line, kept) = (0..=facts.len())
        .rev()
        .map(|n| (facts[..n].join(FACTS), n))
        .find(|(text, _)| text.is_empty() || fits(text))
        .unwrap_or_default();
    if kept == facts.len() {
        let gap = if line.is_empty() { "" } else { FACTS };
        let end = names::fit_end(namespace, |end| fits(&[&line, gap, end].concat()));
        if let Some(end) = end {
            line = [&line, gap, &end].concat();
        }
    }
    (line, kept)
}

/// Line that opens and closes a list. Full width.
pub fn fold_row(ui: &mut Ui, text: &str, open: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
    response.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, open, text));
    let colors = colors(ui.visuals());
    if response.hovered() || response.has_focus() {
        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::same(5), colors.hovered);
    }
    fold_arrow(
        ui.painter(),
        rect.left_center() + vec2(12.0, 0.0),
        open,
        colors,
    );
    let font = FontId::proportional(BODY);
    let galley = one_row(ui.painter(), text, font, colors.weak, rect.width() - 33.0);
    let pos = rect.left_center() + vec2(25.0, -galley.size().y / 2.0);
    ui.painter().galley(pos, galley, colors.weak);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn fold_arrow(painter: &Painter, center: Pos2, open: bool, colors: &Colors) {
    let points = if open {
        [vec2(-4.0, -2.5), vec2(4.0, -2.5), vec2(0.0, 3.0)]
    } else {
        [vec2(-2.5, -4.0), vec2(3.0, 0.0), vec2(-2.5, 4.0)]
    };
    let points = points.iter().map(|p| center + *p).collect();
    painter.add(Shape::convex_polygon(points, colors.weak, Stroke::NONE));
}

/// Full name, file when the name is not enough, kind, size, then what the library says of it.
pub fn brief_tooltip(ui: &mut Ui, brief: &Brief) {
    let colors = colors(ui.visuals());
    ui.set_max_width(420.0);
    ui.add(Label::new(egui::RichText::new(&brief.display).monospace()).wrap());
    if let Some(module) = &brief.module {
        let place = tf(Key::DetailsPlaceNoLine, &[("module", &module.name)]);
        ui.add(Label::new(small(place, colors)).wrap());
    }
    ui.label(small(t(brief.kind_label()), colors));
    if brief.dom_size > 0 && !brief.is_root {
        ui.label(small(tn(Key::NodeOwnHint, brief.dom_size), colors));
    }
    if brief.used_by > 0 {
        ui.label(small(tn(Key::RowUsedBy, brief.used_by), colors));
    }
    let doc = brief.library_doc.as_deref();
    let doc = doc.map_or_else(Vec::new, markup::first_paragraph);
    if !doc.is_empty() {
        ui.add_space(2.0);
        prose(ui, &doc);
        ui.label(small(t(Key::LibraryDocNote), colors).italics());
    }
}

/// `name`: name of the condition, as the text shows it.
fn text_tooltip(ui: &mut Ui, piece: &str, text: Key) {
    ui.set_max_width(420.0);
    ui.add(Label::new(egui::RichText::new(piece).monospace()).wrap());
    ui.add(Label::new(t(text)).wrap());
}

fn condition_hint(name: &str) -> Key {
    let is_number = |c: char| c.is_ascii_digit() || ('₀'..='₉').contains(&c) || c == '\'';
    // Lean makes up these names, and adds a number to a name already taken: no proof has to use them.
    let (stem, number) = name.rsplit_once('_').unwrap_or((name, "0"));
    if number.bytes().all(|b| b.is_ascii_digit())
        && (stem != name || matches!(stem, "self" | "inst" | "a" | "eq"))
    {
        return Key::ConditionName;
    }
    // `h`, `h₁`, `h_left`, `hu`, `hu'`. The `h` of `half` stands for nothing.
    let short = |rest: &str| {
        let mut rest = rest.chars();
        rest.next();
        rest.all(is_number)
    };
    match name.strip_prefix('h') {
        Some(rest) if rest.starts_with('_') || short(rest) => Key::ConditionHintH,
        _ => Key::ConditionHint,
    }
}

/// `sign`: as the text shows it. `brief`: what it stands for.
fn sign_tooltip(ui: &mut Ui, sign: &str, text: Key, brief: &Brief) {
    ui.set_max_width(420.0);
    ui.add(Label::new(egui::RichText::new(sign).monospace()).wrap());
    ui.add(Label::new(t(text)).wrap());
    let name = tf(Key::SignName, &[("name", &brief.display)]);
    let colors = colors(ui.visuals());
    ui.add(Label::new(small(name, colors)).wrap());
}

pub fn section(ui: &mut Ui, key: Key) {
    ui.add_space(12.0);
    ui.label(title(t(key), 15.0));
}

/// Coloured box holding a remark.
pub fn callout<R>(ui: &mut Ui, fill: Color32, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(fill)
        .corner_radius(8)
        .inner_margin(Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            add(ui)
        })
        .inner
}

/// Longest Lean text shown at once: a galley of 10,000 characters is slow to read, not to draw.
const LONG_CHARS: usize = 900;
const LONG_ROWS: usize = 22;

/// Part of a long text to show first, or `None` when all of it fits.
pub fn head_of_long(text: &str) -> Option<&str> {
    let rows = text.match_indices('\n').nth(LONG_ROWS).map(|(i, _)| i);
    let chars = text.char_indices().nth(LONG_CHARS).map(|(i, _)| i);
    let mut end = rows.into_iter().chain(chars).min()?;
    if !text[end..].starts_with(char::is_whitespace) {
        // The start of a name can be another name.
        end = text[..end].rfind(char::is_whitespace).unwrap_or(end);
    }
    // A cut that hides little is not worth a click.
    (text.len() - end > 200).then(|| text[..end].trim_end())
}

/// Lean text in its box. Long texts are cut until the reader asks for all.
/// `mentions`: explains the piece of the text under the pointer. No link: a click selects text.
pub fn lean_block(
    ui: &mut Ui,
    text: &str,
    show_all: &mut bool,
    mentions: Option<(&Store, &Mentions)>,
) {
    let colors = colors(ui.visuals());
    let head = head_of_long(text);
    let shown = match head {
        Some(head) if !*show_all => head,
        _ => text,
    };
    egui::Frame::new()
        .fill(colors.code)
        .corner_radius(8)
        .inner_margin(Margin::symmetric(11, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut job = LayoutJob::simple(
                shown.to_owned(),
                FontId::monospace(CODE),
                colors.text,
                ui.available_width(),
            );
            job.sections[0].format.line_height = Some(19.0);
            if head.is_some() && !*show_all {
                job.append(
                    " …",
                    0.0,
                    TextFormat::simple(FontId::monospace(CODE), colors.weak),
                );
            }
            match mentions {
                Some(mentions) => {
                    let whole = 0..shown.chars().count();
                    linked_label(ui, job, &[whole], &[], mentions);
                }
                None => {
                    ui.add(Label::new(job).wrap());
                }
            }
        });
    if head.is_some() {
        let label = if *show_all {
            t(Key::ShowLess).to_owned()
        } else {
            tn(Key::ShowAll, text.chars().count() as u64)
        };
        if ui.link(label).clicked() {
            *show_all = !*show_all;
        }
    }
}

/// Markup of docs/format.md: prose in the interface font, Lean fragments in monospace.
pub fn prose(ui: &mut Ui, lines: &[Line]) {
    linked_prose(ui, lines, None);
}

/// Same, with the names that `mentions` knows. Returns the declaration clicked.
/// The names of the proof have a colour. Those of the library look like the text around them until
/// the pointer is there: there are many, and foldout stops at them. A sign or the name of a condition
/// only has a tooltip.
pub fn linked_prose(
    ui: &mut Ui,
    lines: &[Line],
    mentions: Option<(&Store, &Mentions)>,
) -> Option<DeclId> {
    let colors = colors(ui.visuals());
    let mut clicked = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 5.0);
        for line in lines {
            let mut job = LayoutJob::default();
            // In characters.
            let mut links: Vec<(Range<usize>, Mention)> = Vec::new();
            let mut fragments: Vec<Range<usize>> = Vec::new();
            for span in &line.spans {
                let format = TextFormat {
                    font_id: FontId::proportional(BODY + 0.5),
                    color: colors.text,
                    line_height: Some(21.0),
                    valign: Align::Center,
                    ..TextFormat::default()
                };
                let text = match span {
                    Span::Text(text) => {
                        job.append(text, 0.0, format);
                        continue;
                    }
                    Span::Lean(text) => text,
                };
                let found = mentions.map_or_else(Vec::new, |(_, known)| known.find(text));
                let last = pieces(text, &found).count() - 1;
                let start = job.text.chars().count();
                fragments.push(start..start + text.chars().count());
                for (i, (piece, mention)) in pieces(text, &found).enumerate() {
                    let start = job.text.chars().count();
                    // One box: a margin inside it would look like a space.
                    let side = |outer: bool, size: u8| if outer { size } else { 0 };
                    let [left, right] = [i == 0, i == last];
                    let format = TextFormat {
                        font_id: inline_font(CODE),
                        color: match mention {
                            Some(mention) if !mention.external => colors.accent,
                            _ => colors.text,
                        },
                        background: colors.code,
                        background_margin: Margin {
                            left: side(left, 3) as i8,
                            right: side(right, 3) as i8,
                            top: 1,
                            bottom: 1,
                        },
                        background_corner_radius: CornerRadius {
                            nw: side(left, 4),
                            sw: side(left, 4),
                            ne: side(right, 4),
                            se: side(right, 4),
                        },
                        ..format.clone()
                    };
                    job.append(piece, 0.0, format);
                    links.extend(mention.map(|m| (start..job.text.chars().count(), m)));
                }
            }
            ui.horizontal_top(|ui| {
                if line.bullet || line.level > 0 {
                    // Deep nesting must leave room for the text.
                    ui.add_space(6.0 + 16.0 * line.level.min(6) as f32);
                }
                if line.bullet {
                    let (rect, _) = ui.allocate_exact_size(vec2(6.0, 21.0), Sense::hover());
                    ui.painter()
                        .circle_filled(rect.center() + vec2(0.0, 1.0), 2.4, colors.weak);
                }
                match mentions {
                    Some(mentions) if !fragments.is_empty() => {
                        let label = linked_label(ui, job, &fragments, &links, mentions);
                        clicked = clicked.or(label);
                    }
                    _ => {
                        ui.add(Label::new(job).wrap());
                    }
                }
            });
        }
    });
    clicked
}

/// `text` cut around the names found in it. At least one piece.
fn pieces<'a>(
    text: &'a str,
    found: &'a [(Range<usize>, Mention)],
) -> impl Iterator<Item = (&'a str, Option<Mention>)> {
    let starts = std::iter::once(0).chain(found.iter().map(|(range, _)| range.end));
    let ends = found.iter().map(|(range, _)| range.start);
    let between = starts.zip(ends.chain([text.len()]));
    let names = found
        .iter()
        .map(|(range, mention)| (&text[range.clone()], Some(*mention)));
    let mut names = names.map(Some).chain([None]);
    let all = between
        .flat_map(move |(start, end)| [Some((&text[start..end], None)), names.next().flatten()]);
    let whole = found.is_empty();
    all.flatten()
        .filter(move |(piece, _)| whole || !piece.is_empty())
}

/// Label that holds links. The text around them can be selected, as in any label.
/// `fragments`: places of the Lean text. Its other pieces have a tooltip.
fn linked_label(
    ui: &mut Ui,
    job: LayoutJob,
    fragments: &[Range<usize>],
    links: &[(Range<usize>, Mention)],
    (store, mentions): (&Store, &Mentions),
) -> Option<DeclId> {
    let (pos, galley, response) = Label::new(job).wrap().layout_in_ui(ui);
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, galley.text()));
    if ui.is_rect_visible(response.rect) {
        let color = ui.visuals().text_color();
        let text = galley.clone();
        LabelSelectionState::label_text_selection(ui, &response, pos, text, color, Stroke::NONE);
    }
    let mut clicked = None;
    for (range, mention) in links {
        for (i, rect) in rects_of(&galley, range).into_iter().enumerate() {
            let rect = rect.translate(pos.to_vec2());
            let id = response.id.with((range.start, i));
            // Out of sight too: the keyboard goes from link to link.
            let link = ui.interact(rect, id, Sense::click());
            if link.gained_focus() {
                link.scroll_to_me(None);
            }
            if !ui.is_rect_visible(rect) {
                continue;
            }
            let Some(brief) = store.brief(mention.id) else {
                continue;
            };
            link.widget_info(|| WidgetInfo::labeled(egui::Role::Link, true, &brief.display));
            if link.hovered() || link.has_focus() {
                let colors = colors(ui.visuals());
                let color = if mention.external {
                    colors.text
                } else {
                    colors.accent
                };
                let y = rect.bottom() - 2.0;
                ui.painter()
                    .hline(rect.x_range(), y, Stroke::new(1.0, color));
            }
            let link = link
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_ui(|ui| brief_tooltip(ui, &brief));
            if link.clicked() {
                clicked = Some(mention.id);
            }
        }
    }
    let pointed = |range: &Range<usize>| {
        let mut rects = rects_of(&galley, range).into_iter();
        let mut rects = rects.by_ref().map(|rect| rect.translate(pos.to_vec2()));
        rects.find(|rect| ui.rect_contains_pointer(*rect))
    };
    let fragment = fragments.iter().find(|range| pointed(range).is_some());
    let piece = fragment.and_then(|fragment| {
        let chars = galley.text().chars();
        let lean: String = chars.skip(fragment.start).take(fragment.len()).collect();
        let mut meanings = mentions.meanings(&lean).into_iter();
        meanings.find_map(|(range, meaning)| {
            let start = fragment.start + lean[..range.start].chars().count();
            let place = start..start + lean[range.clone()].chars().count();
            let is_link = |(link, _): &(Range<usize>, Mention)| {
                link.start < place.end && place.start < link.end
            };
            if links.iter().any(is_link) {
                return None;
            }
            Some((
                place.start,
                pointed(&place)?,
                lean[range].to_owned(),
                meaning,
            ))
        })
    });
    if let Some((start, rect, text, meaning)) = piece {
        explained(
            ui,
            response.id.with(("piece", start)),
            rect,
            |ui| match meaning {
                Meaning::Condition => text_tooltip(ui, &text, condition_hint(&text)),
                Meaning::Language(key) => text_tooltip(ui, &text, key),
                Meaning::Declaration(mention) => {
                    let Some(brief) = store.brief(mention.id) else {
                        return;
                    };
                    match signs::own_text(&text, &brief.display) {
                        Some(key) if brief.external => sign_tooltip(ui, &text, key, &brief),
                        _ => brief_tooltip(ui, &brief),
                    }
                }
            },
        );
    }
    clicked
}

/// Piece of text under the pointer: a line shows what the tooltip is about. The text can still be
/// selected from there.
fn explained(ui: &Ui, id: egui::Id, rect: Rect, tooltip: impl FnOnce(&mut Ui)) {
    let color = colors(ui.visuals()).weak;
    let y = rect.bottom() - 2.0;
    ui.painter()
        .hline(rect.x_range(), y, Stroke::new(1.0, color));
    ui.interact(rect, id, Sense::hover())
        .on_hover_cursor(egui::CursorIcon::Help)
        .on_hover_ui(tooltip);
}

/// Place of some characters, one rectangle for each row that holds a part of them.
fn rects_of(galley: &Galley, chars: &Range<usize>) -> Vec<Rect> {
    let mut out = Vec::new();
    let mut start = 0;
    for row in &galley.rows {
        let end = start + row.char_count_excluding_newline().0;
        let (from, to) = (chars.start.max(start), chars.end.min(end));
        if from < to {
            let x = |i: usize| row.pos.x + row.x_offset((i - start).into());
            let rect = row.rect();
            let (left, right) = (
                Pos2::new(x(from), rect.top()),
                Pos2::new(x(to), rect.bottom()),
            );
            out.push(Rect::from_min_max(left, right));
        }
        start += row.char_count_including_newline().0;
    }
    out
}

pub fn dialog_frame(ctx: &egui::Context) -> egui::Frame {
    egui::Frame::popup(&ctx.global_style()).inner_margin(16)
}

pub fn outline_rect(painter: &Painter, rect: Rect, radius: u8, stroke: Stroke) {
    painter.rect_stroke(rect, CornerRadius::same(radius), stroke, StrokeKind::Middle);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_cut_around_its_names() {
        let mention = |id| Mention {
            id,
            external: false,
        };
        let cut = |text: &str, found: &[(Range<usize>, Mention)]| {
            let show = |(piece, m): (&str, Option<Mention>)| match m {
                Some(m) => format!("{piece}>{}", m.id),
                None => piece.to_owned(),
            };
            pieces(text, found).map(show).collect::<Vec<_>>().join("|")
        };
        let found = [(0..1, mention(1)), (4..6, mention(2)), (6..7, mention(3))];
        assert_eq!(cut("A b CCD e", &found), "A>1| b |CC>2|D>3| e");
        assert_eq!(cut("A", &found[..1]), "A>1");
        assert_eq!(cut("x + y", &[]), "x + y");
        assert_eq!(cut("", &[]), "");
    }

    #[test]
    fn the_first_sentence_keeps_its_full_stop() {
        assert_eq!(first_sentence("One 2.5 two. Three. Four."), "One 2.5 two.");
        assert_eq!(first_sentence("One: two."), "One: two.");
    }

    #[test]
    fn facts_are_whole_or_left_out() {
        let facts = ["serves 32 steps", "rests on 170"].map(str::to_owned);
        let line = |namespace: &str, max: usize| {
            second_line(&facts, namespace, |text| text.chars().count() <= max)
        };
        let both = "serves 32 steps · rests on 170";
        assert_eq!(line("", 40), (both.into(), 2));
        assert_eq!(line("", 29), ("serves 32 steps".into(), 1));
        assert_eq!(line("", 9), (String::new(), 0));
        assert_eq!(line("Planar", 39), (format!("{both} · Planar"), 2));
        assert_eq!(line("Flat.Planar", 40), (format!("{both} · …Planar"), 2));
        // Below 38, nothing worth showing is left of the namespace.
        assert_eq!(line("Planar", 38), (format!("{both} · Plan…"), 2));
        for max in 30..38 {
            assert_eq!(line("Planar", max), (both.into(), 2), "{max}");
        }
        assert_eq!(line("Planar", 29), ("serves 32 steps".into(), 1));
        assert_eq!(second_line(&[], "", |_| true), (String::new(), 0));
    }

    #[test]
    fn a_hint_says_what_is_sure_about_the_name_of_a_condition() {
        for (names, key) in [
            ("h hu h₁ h' h_left hx₂ hε'", Key::ConditionHintH),
            ("half height heat hom hxy pos H", Key::ConditionHint),
            ("self inst inst_1 a a_1 eq_2 h_1", Key::ConditionName),
        ] {
            for name in names.split(' ') {
                assert_eq!(condition_hint(name), key, "{name}");
            }
        }
    }

    #[test]
    fn long_texts_are_cut_between_words() {
        assert_eq!(head_of_long("short"), None);
        assert_eq!(head_of_long(&"ℝ".repeat(LONG_CHARS + 10)), None);
        let long = "ℝ".repeat(5000);
        assert_eq!(head_of_long(&long).unwrap().chars().count(), LONG_CHARS);
        let words = "Finite ".repeat(400);
        assert!(head_of_long(&words).unwrap().ends_with("Finite"));
        let rows = "a\n".repeat(400);
        assert_eq!(head_of_long(&rows).unwrap().lines().count(), LONG_ROWS + 1);
    }
}
