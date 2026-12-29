//! The program: start screen or open file, top bar, messages, check runs.

mod atlas;
mod backbone;
mod canvas;
mod copy;
mod details;
mod minimap;
mod search;
mod start;
mod theme;
mod ways;
mod widgets;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, Area, Button, CentralPanel, ComboBox, Context, Frame, Id, Key as KeyCode,
    Label, Layout, Margin, Modal, Modifiers, Panel, PointerButton, RichText, Ui, Vec2,
    ViewportCommand,
};

use crate::i18n::{self, Key, Lang, t, tf, tn};
use crate::markdown::Export;
use crate::options::{Options, Step};
use crate::settings::Settings;
use crate::store::OpenError;
use atlas::Atlas;
use start::{Choice, Start};
use theme::{colors, small, title};
pub use ways::Tab;
use widgets::dialog_frame;

enum Screen {
    Start(Start),
    Atlas(Box<Atlas>),
}

pub struct App {
    screen: Screen,
    settings: Settings,
    /// Kept as a value: the message follows the language.
    error: Option<(PathBuf, OpenError)>,
    title: String,
    browse: bool,
    options: Options,
    /// Frames drawn since everything came to rest. Check runs only.
    still: u32,
    /// Check runs: place of the pointer, and when egui was told.
    point: Option<(egui::Pos2, Option<Instant>)>,
    /// The size of the display was compared with the one of the window.
    fitted: bool,
}

impl App {
    pub fn new(ctx: &Context, settings: Settings, options: Options) -> Self {
        theme::install(ctx);
        if options.screenshot.is_some() {
            // Windows fade in: a picture must not catch them halfway.
            ctx.all_styles_mut(|style| style.animation_time = 0.0);
        }
        if let Some(dark) = options.dark {
            ctx.set_theme(if dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            });
        }
        let mut app = Self {
            screen: Screen::Start(Start::new(ctx, options.samples.clone())),
            settings,
            error: None,
            title: String::new(),
            browse: false,
            options,
            still: 0,
            point: None,
            fitted: false,
        };
        if let Some(file) = app.options.file.clone() {
            app.open(&file);
        }
        app
    }

    fn open(&mut self, path: &Path) {
        match Atlas::open(path, self.options.screenshot.is_none()) {
            Ok(atlas) => {
                self.screen = Screen::Atlas(Box::new(atlas));
                self.error = None;
            }
            Err(error) => self.error = Some((path.to_owned(), error)),
        }
    }

    /// The whole interface. Does not need a window: the tests call it too.
    pub fn show(&mut self, ui: &mut Ui) {
        assert!(!self.options.panic, "asked by --panic");
        let ctx = ui.ctx().clone();
        self.shortcuts(&ctx);
        self.top_bar(ui);
        let mut choice = None;
        match &mut self.screen {
            Screen::Atlas(atlas) => atlas.show(ui),
            Screen::Start(start) => {
                choice = CentralPanel::default()
                    .frame(Frame::NONE)
                    .show(ui, |ui| start.show(ui))
                    .inner;
            }
        }
        match choice {
            Some(Choice::File(path)) => self.open(&path),
            Some(Choice::Browse) => self.browse = true,
            None => {}
        }
        self.messages(&ctx);
        self.dropped_files(&ctx);
        self.window_title(&ctx);
    }

    fn shortcuts(&mut self, ctx: &Context) {
        let Screen::Atlas(atlas) = &mut self.screen else {
            return;
        };
        let (find, back, forward) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::COMMAND, KeyCode::F),
                i.consume_key(Modifiers::ALT, KeyCode::ArrowLeft)
                    || i.pointer.button_pressed(PointerButton::Extra1),
                i.consume_key(Modifiers::ALT, KeyCode::ArrowRight)
                    || i.pointer.button_pressed(PointerButton::Extra2),
            )
        });
        if find {
            atlas.search.open();
        }
        if back && let Some(id) = atlas.history.back() {
            atlas.go_to(id);
        }
        if forward && let Some(id) = atlas.history.forward() {
            atlas.go_to(id);
        }
    }

    fn top_bar(&mut self, ui: &mut Ui) {
        let frame = Frame::new()
            .fill(ui.visuals().panel_fill)
            .inner_margin(Margin::symmetric(10, 7));
        Panel::top("bar").frame(frame).show(ui, |ui| {
            ui.horizontal(|ui| {
                let mut home = false;
                if let Screen::Atlas(atlas) = &mut self.screen {
                    let lists = ui.selectable_label(atlas.show_lists, "☰");
                    if lists.on_hover_text(t(Key::BarPanelHint)).clicked() {
                        atlas.show_lists = !atlas.show_lists;
                    }
                    let button = ui.button(t(Key::BarHome));
                    home = button.on_hover_text(t(Key::BarHomeHint)).clicked();
                    if ui
                        .button(t(Key::BarOpen))
                        .on_hover_text(t(Key::BarOpenHint))
                        .clicked()
                    {
                        self.browse = true;
                    }
                    ui.separator();
                    let back = ui.add_enabled(atlas.history.can_go_back(), Button::new("←"));
                    if back.on_hover_text(t(Key::BarBackHint)).clicked()
                        && let Some(id) = atlas.history.back()
                    {
                        atlas.go_to(id);
                    }
                    let forward = ui.add_enabled(atlas.history.can_go_forward(), Button::new("→"));
                    if forward.on_hover_text(t(Key::BarForwardHint)).clicked()
                        && let Some(id) = atlas.history.forward()
                    {
                        atlas.go_to(id);
                    }
                    ui.separator();
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    self.language_switch(ui);
                    if let Screen::Atlas(atlas) = &mut self.screen {
                        let button =
                            Button::new(t(Key::BarSearch)).shortcut_text(t(Key::BarSearchKeys));
                        if ui
                            .add(button)
                            .on_hover_text(t(Key::BarSearchHint))
                            .clicked()
                        {
                            atlas.search.open();
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            let palette = colors(ui.visuals());
                            let count = tn(Key::CountSteps, atlas.meta.project);
                            let response = ui
                                .horizontal(|ui| {
                                    // The count goes first when room is short.
                                    let room = ui.available_width();
                                    let show_count = room > 340.0;
                                    let max = room - if show_count { 160.0 } else { 0.0 };
                                    ui.scope(|ui| {
                                        ui.set_max_width(max.max(40.0));
                                        ui.add(
                                            Label::new(title(atlas.meta.title(), 14.0)).truncate(),
                                        );
                                    });
                                    if show_count {
                                        ui.label(small(count, palette));
                                    }
                                })
                                .response;
                            response.on_hover_ui(|ui| atlas::info(ui, atlas));
                        });
                    }
                });
                if home {
                    let samples = self.options.samples.clone();
                    self.screen = Screen::Start(Start::new(ui.ctx(), samples));
                }
            });
        });
    }

    fn language_switch(&self, ui: &mut Ui) {
        let mut chosen = i18n::current();
        let combo = ComboBox::from_id_salt("language")
            .width(96.0)
            .selected_text(chosen.name())
            .show_ui(ui, |ui| {
                for lang in Lang::all() {
                    ui.selectable_value(&mut chosen, lang, lang.name());
                }
            });
        combo.response.on_hover_text(t(Key::BarLanguageHint));
        self.pick_lang(ui.ctx(), chosen);
    }

    fn pick_lang(&self, ctx: &Context, lang: Lang) {
        if lang != i18n::current() {
            i18n::set_current(lang);
            self.settings.save_lang(lang);
            ctx.request_repaint();
        }
    }

    fn messages(&mut self, ctx: &Context) {
        if let Some((path, error)) = &self.error {
            let modal = Modal::new(Id::unique("error"))
                .frame(dialog_frame(ctx))
                .show(ctx, |ui| {
                    ui.set_width(440.0f32.min(ctx.content_rect().width() - 80.0));
                    ui.label(title(error.title(), 17.0));
                    let palette = colors(ui.visuals());
                    ui.add(Label::new(small(path.display().to_string(), palette)).wrap());
                    ui.add_space(4.0);
                    ui.add(Label::new(error.message()).wrap());
                    ui.add_space(8.0);
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        ui.button(t(Key::Close)).clicked()
                    })
                    .inner
                });
            if modal.inner || modal.should_close() {
                self.error = None;
            }
        }
        if let Screen::Atlas(atlas) = &mut self.screen
            && let Some(fault) = &atlas.fault
        {
            let mut close = false;
            Area::new(Id::unique("fault"))
                .anchor(Align2::CENTER_BOTTOM, [0.0, -16.0])
                .show(ctx, |ui| {
                    let palette = colors(ui.visuals());
                    Frame::popup(ui.style())
                        .fill(palette.warning_bg)
                        .show(ui, |ui| {
                            ui.set_max_width(560.0);
                            ui.label(RichText::new(fault.message()).color(palette.warning));
                            close = ui.small_button(t(Key::Close)).clicked();
                        });
                });
            if close {
                atlas.fault = None;
            }
        }
    }

    fn dropped_files(&mut self, ctx: &Context) {
        let (hovering, dropped) = ctx.input(|i| {
            let file = i.raw.dropped_files.first();
            (
                !i.raw.hovered_files.is_empty(),
                file.map(|f| f.path().to_owned()),
            )
        });
        if hovering {
            let rect = ctx.content_rect();
            let layer = egui::LayerId::new(egui::Order::Foreground, Id::unique("drop"));
            let painter = ctx.layer_painter(layer);
            let palette = colors(&ctx.global_style().visuals);
            painter.rect_filled(rect, 0.0, palette.canvas.gamma_multiply(0.92));
            widgets::outline_rect(
                &painter,
                rect.shrink(18.0),
                14,
                egui::Stroke::new(2.0, palette.accent),
            );
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                t(Key::StartDropNow),
                theme::strong_font(22.0),
                palette.text,
            );
        }
        if let Some(path) = dropped {
            self.open(&path);
        }
    }

    fn window_title(&mut self, ctx: &Context) {
        let title = match &self.screen {
            Screen::Start(_) => t(Key::AppName).to_owned(),
            Screen::Atlas(atlas) => tf(Key::WindowTitle, &[("title", &atlas.meta.title())]),
        };
        if title != self.title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }

    /// A display smaller than the window, or enlarged by the system: the window takes all of it,
    /// or its bottom would sit under the task bar.
    fn fit_display(&mut self, ctx: &Context) {
        if self.fitted || self.options.screenshot.is_some() {
            return;
        }
        let (window, display) = ctx.input(|i| {
            let view = i.viewport();
            (view.inner_rect.map(|r| r.size()), view.monitor_size)
        });
        if let (Some(window), Some(display)) = (window, display) {
            self.fitted = true;
            if !fits(window, display) {
                ctx.send_viewport_cmd(ViewportCommand::Maximized(true));
            }
        }
    }

    /// File dialog of the system. Needs the window.
    fn browse(&mut self, frame: &eframe::Frame) {
        if !std::mem::take(&mut self.browse) {
            return;
        }
        let folder = match &self.screen {
            Screen::Atlas(atlas) => atlas.store.path().parent().map(Path::to_owned),
            Screen::Start(_) => start::sample_folder(),
        };
        let mut dialog = rfd::FileDialog::new()
            .set_title(t(Key::DialogTitle))
            .add_filter(t(Key::DialogFilter), &["db"])
            .add_filter(t(Key::DialogAll), &["*"])
            .set_parent(frame);
        if let Some(folder) = folder {
            dialog = dialog.set_directory(folder);
        }
        if let Some(path) = dialog.pick_file() {
            self.open(&path);
        }
    }

    /// Text that the reader asked to save.
    pub fn take_export(&mut self) -> Option<Export> {
        match &mut self.screen {
            Screen::Atlas(atlas) => atlas.take_export(),
            Screen::Start(_) => None,
        }
    }

    /// File dialog of the system. Needs the window.
    fn save(&mut self, frame: &eframe::Frame) {
        let Some(export) = self.take_export() else {
            return;
        };
        let dialog = rfd::FileDialog::new()
            .set_title(t(Key::DialogSaveTitle))
            .add_filter("Markdown", &["md"])
            .set_file_name(export.name)
            .set_parent(frame);
        if let Some(path) = dialog.save_file()
            && let Err(error) = std::fs::write(&path, export.text)
        {
            self.error = Some((path, OpenError::Save(error.to_string())));
        }
    }

    fn is_settled(&self) -> bool {
        let tooltip = Duration::from_secs(1);
        if let Some((_, sent)) = self.point
            && sent.is_none_or(|sent| sent.elapsed() < tooltip)
        {
            return false;
        }
        match &self.screen {
            Screen::Start(start) => !start.is_loading() || self.error.is_some(),
            Screen::Atlas(atlas) => atlas.is_settled(),
        }
    }

    /// Check runs: takes the picture once nothing moves or loads, then exits.
    fn picture(&mut self, ctx: &Context) {
        let Some(path) = self.options.screenshot.clone() else {
            return;
        };
        ctx.request_repaint();
        self.still = if self.is_settled() { self.still + 1 } else { 0 };
        // One step at a time, as a reader would do.
        if self.still == 2 && !self.options.steps.is_empty() {
            let step = self.options.steps.remove(0);
            self.still = 0;
            match (step, &mut self.screen) {
                (Step::Lang(tag), _) => {
                    if let Some(lang) = Lang::from_tag(&tag) {
                        self.pick_lang(ctx, lang);
                    }
                }
                (Step::Point(place), _) => self.point = Some((place.into(), None)),
                (step, Screen::Atlas(atlas)) => atlas.apply(step),
                (_, Screen::Start(_)) => {}
            }
        }
        // Panels and windows need a few frames to find their size.
        if self.still == 6 {
            ctx.request_screenshot(move |image| {
                let code = match save_png(&path, &image) {
                    Ok(()) => 0,
                    Err(e) => {
                        eprintln!("{}: {e}", path.display());
                        1
                    }
                };
                std::process::exit(code);
            });
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        self.show(ui);
        self.fit_display(ui.ctx());
        self.browse(frame);
        self.save(frame);
        self.picture(&ui.ctx().clone());
    }

    fn raw_input_hook(&mut self, _ctx: &Context, input: &mut egui::RawInput) {
        use egui::Event::{MouseMoved, PointerGone, PointerMoved};
        let Some((place, sent)) = &mut self.point else {
            return;
        };
        // The pointer of the user can cross the window too. A tooltip waits for one that stays.
        let of_user = |event: &_| matches!(event, PointerMoved(_) | MouseMoved(_) | PointerGone);
        input.events.retain(|event| !of_user(event));
        if sent.is_none() {
            input.events.push(PointerMoved(*place));
            *sent = Some(Instant::now());
        }
    }
}

/// The window, its title bar and the task bar fit on the display.
fn fits(window: Vec2, display: Vec2) -> bool {
    window.x <= display.x && window.y + 90.0 <= display.y
}

fn save_png(path: &Path, image: &Arc<egui::ColorImage>) -> Result<(), Box<dyn std::error::Error>> {
    let [width, height] = image.resolution();
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    let mut encoder = png::Encoder::new(file, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let bytes: Vec<u8> = image.pixels().iter().flat_map(|p| p.to_array()).collect();
    encoder.write_header()?.write_image_data(&bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::vec2;

    #[test]
    fn the_window_fills_a_small_display() {
        let window = vec2(1360.0, 860.0);
        assert!(fits(window, vec2(1920.0, 1080.0)));
        // 1920x1080 at 125 % and 150 %.
        assert!(!fits(window, vec2(1536.0, 864.0)));
        assert!(!fits(window, vec2(1280.0, 720.0)));
    }
}
