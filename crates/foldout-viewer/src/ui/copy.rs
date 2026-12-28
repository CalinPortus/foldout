//! Copy buttons: a text at once, or the whole sheet with a menu to choose what goes in it.

use eframe::egui::{
    self, Align, Button, Frame, Id, Label, Layout, Margin, Popup, PopupCloseBehavior, ScrollArea,
    TextStyle, Ui, WidgetText,
};

use super::theme::{colors, small};
use crate::i18n::{Key, t, tf};
use crate::markdown::Choice;
use crate::model::DeclId;
use crate::sheet::Section;
use crate::store::TERMS_MAX;

/// How long a button says that the copy is done.
const TOLD: f64 = 1.6;
/// Height of the menu without the boxes, and of the bar above it.
const BELOW: f32 = 300.0;

/// When the last copy was done.
#[derive(Default)]
pub struct Done(Option<f64>);

impl Done {
    /// Small button. Tells whether to copy now.
    pub fn button(&mut self, ui: &mut Ui, label: Key, hint: Key) -> egui::Response {
        let now = ui.input(|i| i.time);
        let done = self.0.is_some_and(|at| now - at < TOLD);
        if done {
            ui.ctx().request_repaint_after_secs(0.4);
        }
        // The same width for both labels: the text beside the button must not move.
        let width = [label, Key::Copied].map(|key| {
            let text = WidgetText::from(t(key));
            let galley = text.into_galley(ui, None, f32::INFINITY, TextStyle::Button);
            galley.size().x + 2.0 * ui.spacing().button_padding.x
        });
        let size = egui::vec2(width[0].max(width[1]), 0.0);
        let label = if done { Key::Copied } else { label };
        let button = Button::new(t(label)).small().min_size(size);
        ui.add(button).on_hover_text(t(hint))
    }

    pub fn copy(&mut self, ui: &Ui, text: String) {
        ui.ctx().copy_text(text);
        self.0 = Some(ui.input(|i| i.time));
    }
}

/// The choice of the reader. Kept by the window: it serves every declaration of every file, until
/// the program stops.
fn choice_id() -> Id {
    Id::unique("copy choice")
}

/// `of`: the declaration, with its sections. The menu closes when another one takes its place.
/// `open`: check runs open the menu without a click.
/// Returns what to copy.
pub fn menu(
    ui: &mut Ui,
    done: &mut Done,
    of: DeclId,
    sections: &[Section],
    open: bool,
) -> Option<Choice> {
    let button = done.button(ui, Key::CopySheet, Key::CopySheetHint);
    let popup = Id::unique("copy menu").with(of);
    if open {
        Popup::open_id(ui.ctx(), popup);
    } else if !ui.is_rect_visible(button.rect) {
        // Scrolled away: a menu without its button would float over the text.
        Popup::close_id(ui.ctx(), popup);
    }
    let id = choice_id();
    let popup = Popup::from_toggle_button_response(&button)
        .id(popup)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .frame(Frame::popup(ui.style()).inner_margin(Margin::symmetric(12, 10)))
        .width(280.0);
    let shown = popup.show(|ui| {
        let palette = colors(ui.visuals());
        let mut choice: Choice = ui.data(|d| d.get_temp(id)).unwrap_or_default();
        ui.horizontal(|ui| {
            ui.label(small(t(Key::CopySections), palette));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // From the right.
                for (key, ticked) in [(Key::CopyTickNone, false), (Key::CopyTickAll, true)] {
                    if ui
                        .link(small(t(key), palette).color(palette.accent))
                        .clicked()
                    {
                        choice.tick_all(ticked);
                    }
                }
            });
        });
        ui.scope(|ui| {
            // An empty box must look like a box.
            let boxes = &mut ui.visuals_mut().widgets.inactive;
            boxes.bg_fill = palette.panel;
            boxes.bg_stroke.color = palette.weak;
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.spacing_mut().interact_size.y = 23.0;
            // What is under the boxes stays in sight in a low window.
            let room = ui.ctx().content_rect().height() - BELOW;
            ScrollArea::vertical()
                .max_height(room.max(70.0))
                .show(ui, |ui| {
                    for section in sections {
                        ui.checkbox(choice.tick(*section), t(section.title()));
                    }
                });
            ui.add_space(8.0);
            ui.label(small(t(Key::CopyDetail), palette));
            ui.horizontal(|ui| {
                for (key, full) in [(Key::CopyShort, false), (Key::CopyFull, true)] {
                    ui.radio_value(&mut choice.full, full, t(key));
                }
            });
        });
        let hint = match choice.full {
            true => tf(Key::CopyFullHint, &[("n", &TERMS_MAX)]),
            false => t(Key::CopyShortHint).to_owned(),
        };
        ui.add(Label::new(small(hint, palette)).wrap());
        ui.add_space(6.0);
        let copy = ui.button(t(Key::CopyNow));
        let copy = copy.on_hover_text(t(Key::CopyNowHint)).clicked();
        ui.data_mut(|d| d.insert_temp(id, choice));
        if copy {
            ui.close();
        }
        copy.then_some(choice)
    });
    shown?.inner
}
