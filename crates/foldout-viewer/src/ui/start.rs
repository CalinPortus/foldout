//! Start screen: proofs found next to the program, open button, drop hint.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui::{
    self, CornerRadius, FontId, Label, ScrollArea, Sense, Stroke, StrokeKind, Ui, vec2,
};

use super::theme::{BODY, colors, small, strong_font, title};
use super::widgets::one_row;
use crate::i18n::{Key, current, t, tn};
use crate::store::{Meta, OpenError, Store};

struct Sample {
    path: PathBuf,
    meta: Result<Meta, OpenError>,
}

pub struct Start {
    samples: Option<Vec<Sample>>,
    loading: Option<Receiver<Vec<Sample>>>,
}

pub enum Choice {
    File(PathBuf),
    Browse,
}

/// `*.db` files next to the program and in its `samples` folder, smallest proof first.
fn find_samples(folder: Option<PathBuf>) -> Vec<Sample> {
    let Some(folder) = folder.or_else(sample_folder) else {
        return Vec::new();
    };
    let mut samples: Vec<Sample> = [folder.clone(), folder.join("samples")]
        .iter()
        .filter_map(|dir| std::fs::read_dir(dir).ok())
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.is_file() && path.extension().is_some_and(|e| e == "db"))
        .map(|path| Sample {
            meta: Store::open(&path).map(|store| store.meta()),
            path,
        })
        .collect();
    samples.sort_by_key(|s| {
        let size = s.meta.as_ref().ok().map(|meta| meta.project);
        (size.is_none(), size, s.path.clone())
    });
    samples
}

pub fn sample_folder() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.to_owned())
}

impl Start {
    pub fn new(ctx: &egui::Context, folder: Option<PathBuf>) -> Self {
        let (sender, receiver) = channel();
        let ctx = ctx.clone();
        // The program may sit on a slow share.
        std::thread::spawn(move || {
            let _ = sender.send(find_samples(folder));
            ctx.request_repaint();
        });
        Self {
            samples: None,
            loading: Some(receiver),
        }
    }

    pub fn is_loading(&self) -> bool {
        self.loading.is_some()
    }

    pub fn show(&mut self, ui: &mut Ui) -> Option<Choice> {
        if let Some(receiver) = &self.loading {
            match receiver.try_recv() {
                Ok(samples) => self.samples = Some(samples),
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => self.samples = Some(Vec::new()),
            }
            if self.samples.is_some() {
                self.loading = None;
            }
        }
        let palette = colors(ui.visuals());
        ui.painter().rect_filled(ui.max_rect(), 0.0, palette.canvas);
        let mut choice = None;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let width = (ui.available_width() - 48.0).min(600.0);
            let margin = (ui.available_width() - width) / 2.0;
            ui.add_space((ui.available_height() * 0.07).max(20.0));
            ui.horizontal_top(|ui| {
                ui.add_space(margin);
                ui.vertical(|ui| {
                    ui.set_width(width);
                    choice = self.content(ui);
                    ui.add_space(40.0);
                });
            });
        });
        choice
    }

    fn content(&self, ui: &mut Ui) -> Option<Choice> {
        let palette = colors(ui.visuals());
        let mut choice = None;
        ui.label(title(t(Key::AppName), 36.0));
        ui.add(Label::new(title(t(Key::StartTagline), 18.0).color(palette.weak)).wrap());
        ui.add_space(8.0);
        ui.add(Label::new(egui::RichText::new(t(Key::StartIntro)).line_height(Some(21.0))).wrap());
        ui.add_space(18.0);

        match &self.samples {
            None => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(t(Key::StartLooking));
                });
            }
            Some(samples) if samples.is_empty() => {
                ui.label(small(t(Key::StartNone), palette));
            }
            Some(samples) => {
                ui.label(title(t(Key::StartSamples), 15.0));
                ui.add_space(2.0);
                for sample in samples {
                    if sample_card(ui, sample) {
                        choice = Some(Choice::File(sample.path.clone()));
                    }
                }
            }
        }
        ui.add_space(14.0);
        ui.horizontal_wrapped(|ui| {
            if ui.button(t(Key::StartOpen)).clicked() {
                choice = Some(Choice::Browse);
            }
            ui.label(small(t(Key::StartDrop), palette));
        });
        choice
    }
}

/// Title, what the proof shows, size.
fn sample_card(ui: &mut Ui, sample: &Sample) -> bool {
    const SIDE: f32 = 16.0;
    let palette = colors(ui.visuals());
    let usable = sample.meta.is_ok();
    let file = file_name(&sample.path);
    let (name, about, note) = match &sample.meta {
        Ok(meta) => (
            meta.title().to_owned(),
            meta.about().map(|about| current().typography(about)),
            tn(Key::CountSteps, meta.project),
        ),
        Err(error) => {
            let key = match error {
                OpenError::Version(_) => Key::StartVersion,
                _ => Key::StartBroken,
            };
            (file.clone(), None, t(key).to_owned())
        }
    };
    let width = ui.available_width() - 2.0 * SIDE;
    let color = if usable { palette.text } else { palette.weak };
    let painter = ui.painter();
    let small = FontId::proportional(BODY - 1.0);
    let note = one_row(painter, &note, small, palette.weak, width);
    let room = width - note.size().x - 12.0;
    let name_row = one_row(painter, &name, strong_font(15.0), color, room);
    let body = FontId::proportional(BODY);
    let about = about.map(|text| painter.layout(text, body, palette.text, width));

    let below = about.as_ref().map_or(0.0, |about| about.size().y + 4.0);
    let size = vec2(ui.available_width(), 22.0 + name_row.size().y + below);
    let sense = if usable {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, usable, &name));
    let hot = usable && (response.hovered() || response.has_focus());
    let border = if hot { palette.accent } else { palette.border };
    let fill = if usable {
        palette.panel
    } else {
        palette.canvas
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(9),
        fill,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    let start = rect.min + vec2(SIDE, 11.0);
    let base = start.y + name_row.size().y;
    let right = rect.right() - SIDE - note.size().x;
    painter.galley(start, name_row, color);
    let pos = egui::pos2(right, base - note.size().y - 1.0);
    painter.galley(pos, note, palette.weak);
    if let Some(about) = about {
        painter.galley(egui::pos2(start.x, base + 4.0), about, palette.text);
    }
    // A card that does not open says why.
    let hint = match &sample.meta {
        Ok(_) => file,
        Err(error) => format!("{file}\n{}", error.message()),
    };
    let mut response = response.on_hover_text(hint);
    if usable {
        response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

pub fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}
