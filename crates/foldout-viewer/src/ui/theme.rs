//! Fonts, colours and spacing of both themes.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, FontTweak,
    Margin, RichText, Stroke, TextStyle, Theme, Visuals,
};

use crate::store::{Brief, Kind};

pub struct Colors {
    pub canvas: Color32,
    pub panel: Color32,
    pub node: Color32,
    /// Lean fragments and statements.
    pub code: Color32,
    pub border: Color32,
    /// Separators and quiet outlines. Opaque: nothing is painted behind a panel border.
    pub line: Color32,
    pub edge: Color32,
    pub text: Color32,
    pub weak: Color32,
    pub accent: Color32,
    /// Behind the selected row.
    pub selected: Color32,
    pub hovered: Color32,
    pub theorem: Color32,
    pub definition: Color32,
    pub notion: Color32,
    pub axiom: Color32,
    pub neutral: Color32,
    pub warning_bg: Color32,
    pub warning: Color32,
    pub note_bg: Color32,
}

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

// Blue, orange, aqua: told apart in pairs by colour-blind readers, in both themes.
// Red is kept for axioms and warnings. Shapes repeat what colours say.
static LIGHT: Colors = Colors {
    canvas: hex(0xf3f4f7),
    panel: hex(0xffffff),
    node: hex(0xffffff),
    code: hex(0xf1f3f6),
    border: hex(0xc6ccd6),
    line: hex(0xd6dae1),
    edge: hex(0xa9b1be),
    text: hex(0x1b1f26),
    weak: hex(0x59616e),
    accent: hex(0x1f6fd0),
    selected: hex(0xdbe9fb),
    hovered: hex(0xeceff4),
    theorem: hex(0x257de0),
    definition: hex(0xf47230),
    notion: hex(0x00a888),
    axiom: hex(0xdc3c3d),
    neutral: hex(0x8b94a3),
    warning_bg: hex(0xfdeaea),
    warning: hex(0xb3261e),
    note_bg: hex(0xe6f5f1),
};

static DARK: Colors = Colors {
    canvas: hex(0x15171b),
    panel: hex(0x1d2025),
    node: hex(0x282c33),
    code: hex(0x15171b),
    border: hex(0x434a56),
    line: hex(0x353b45),
    edge: hex(0x5a6270),
    text: hex(0xe7e9ed),
    weak: hex(0xa3abb8),
    accent: hex(0x5aa5f5),
    selected: hex(0x25405f),
    hovered: hex(0x2c3139),
    theorem: hex(0x338ced),
    definition: hex(0xe76624),
    notion: hex(0x00a888),
    axiom: hex(0xeb6263),
    neutral: hex(0x8a93a1),
    warning_bg: hex(0x452325),
    warning: hex(0xffa3a0),
    note_bg: hex(0x1c3733),
};

pub fn colors(visuals: &Visuals) -> &'static Colors {
    if visuals.dark_mode { &DARK } else { &LIGHT }
}

/// What the shape and the colour of a declaration say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Theorem,
    Definition,
    Notion,
    Axiom,
    Library,
    Other,
}

impl Look {
    pub fn of(brief: &Brief) -> Self {
        if brief.kind == Kind::Axiom {
            return Self::Axiom;
        }
        if brief.external {
            return Self::Library;
        }
        match brief.kind {
            Kind::Theorem | Kind::Lemma => Self::Theorem,
            Kind::Instance if brief.proved => Self::Theorem,
            Kind::Definition | Kind::Abbreviation | Kind::Instance | Kind::Opaque => {
                Self::Definition
            }
            Kind::Structure
            | Kind::Class
            | Kind::Inductive
            | Kind::Constructor
            | Kind::Recursor
            | Kind::Quotient => Self::Notion,
            Kind::Axiom => Self::Axiom,
            Kind::Other => Self::Other,
        }
    }

    pub fn color(self, colors: &Colors) -> Color32 {
        match self {
            Self::Theorem => colors.theorem,
            Self::Definition => colors.definition,
            Self::Notion => colors.notion,
            Self::Axiom => colors.axiom,
            Self::Library | Self::Other => colors.neutral,
        }
    }
}

pub const BODY: f32 = 14.0;
pub const SMALL: f32 = 12.5;
pub const CODE: f32 = 13.0;

const STRONG: &str = "strong";
const INLINE: &str = "inline";

/// Monospace inside prose: same glyphs, lowered to the baseline of the text.
pub fn inline_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(INLINE.into()))
}

pub fn strong_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(STRONG.into()))
}

pub fn title(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(strong_font(size))
}

pub fn small(text: impl Into<String>, colors: &Colors) -> RichText {
    RichText::new(text).size(SMALL).color(colors.weak)
}

pub fn install(ctx: &Context) {
    ctx.set_fonts(fonts());
    for (theme, colors) in [(Theme::Light, &LIGHT), (Theme::Dark, &DARK)] {
        ctx.set_visuals_of(theme, visuals(theme, colors));
    }
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Small, FontId::proportional(SMALL)),
            (TextStyle::Body, FontId::proportional(BODY)),
            (TextStyle::Button, FontId::proportional(BODY)),
            (TextStyle::Heading, strong_font(17.0)),
            (TextStyle::Monospace, FontId::monospace(CODE)),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(9.0, 4.0);
        style.spacing.interact_size.y = 26.0;
        style.spacing.menu_margin = Margin::same(6);
        style.spacing.tooltip_width = 420.0;
        style.spacing.scroll = egui::style::ScrollStyle::thin();
        style.interaction.tooltip_delay = 0.35;
    });
}

/// Segoe UI on Windows, the font of egui elsewhere. JuliaMono behind both:
/// it has the Lean symbols that they lack.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, data: FontData| {
        fonts.font_data.insert(name.to_owned(), Arc::new(data));
        name.to_owned()
    };
    let data = FontData::from_static(include_bytes!("../../assets/JuliaMono-Regular.ttf"));
    let julia = add("julia", data.clone());
    // Rows centre each font on its own height. Difference between the two, in font sizes.
    let inline = add(
        "julia-inline",
        data.tweak(FontTweak {
            y_offset_factor: 0.1,
            ..FontTweak::default()
        }),
    );
    let mut system = |name: &str, file: &str| {
        let folder = std::env::var_os("SystemRoot")?;
        let path = std::path::Path::new(&folder).join("Fonts").join(file);
        // A font that is missing or cut short is skipped: egui stops on bad data.
        let data = std::fs::read(path).ok().filter(|d| d.len() > 100_000)?;
        data.starts_with(&[0, 1, 0, 0])
            .then(|| add(name, FontData::from_owned(data)))
    };
    let regular = system("ui", "segoeui.ttf");
    let bold = system("ui-strong", "seguisb.ttf");

    let default: Vec<String> = fonts.families[&FontFamily::Proportional].clone();
    let chain = |first: Option<String>| -> Vec<String> {
        let mut list: Vec<String> = first.into_iter().collect();
        list.push(default[0].clone());
        list.push(julia.clone());
        list.extend(default[1..].iter().cloned());
        list
    };
    let (text, strong) = (chain(regular), chain(bold));
    fonts.families.insert(FontFamily::Proportional, text);
    fonts
        .families
        .insert(FontFamily::Name(STRONG.into()), strong);
    if let Some(mono) = fonts.families.get_mut(&FontFamily::Monospace) {
        let mut list = mono.clone();
        mono.insert(0, julia);
        list.insert(0, inline);
        fonts.families.insert(FontFamily::Name(INLINE.into()), list);
    }
    fonts
}

fn visuals(theme: Theme, colors: &Colors) -> Visuals {
    let mut v = match theme {
        Theme::Dark => Visuals::dark(),
        Theme::Light => Visuals::light(),
    };
    v.panel_fill = colors.panel;
    v.window_fill = colors.panel;
    v.window_stroke = Stroke::new(1.0, colors.border);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    v.extreme_bg_color = colors.code;
    v.faint_bg_color = colors.hovered;
    v.weak_text_color = Some(colors.weak);
    v.hyperlink_color = colors.accent;
    v.warn_fg_color = colors.warning;
    v.error_fg_color = colors.warning;
    v.selection.bg_fill = colors.selected;
    v.selection.stroke = Stroke::new(1.0, colors.text);
    v.code.bg_color = colors.code;
    let w = &mut v.widgets;
    w.noninteractive.fg_stroke.color = colors.text;
    w.noninteractive.bg_stroke = Stroke::new(1.0, colors.line);
    w.noninteractive.bg_fill = colors.panel;
    w.noninteractive.weak_bg_fill = colors.panel;
    for (widget, border, fill) in [
        (&mut w.inactive, colors.line, colors.node),
        (&mut w.hovered, colors.accent, colors.hovered),
        (&mut w.active, colors.accent, colors.selected),
        (&mut w.open, colors.accent, colors.hovered),
    ] {
        widget.bg_stroke = Stroke::new(1.0, border);
        widget.weak_bg_fill = fill;
        widget.fg_stroke = Stroke::new(1.0, colors.text);
        widget.corner_radius = CornerRadius::same(6);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The legend says "a proved statement" for one mark, "a meaning" for the other.
    #[test]
    fn a_proved_instance_has_the_mark_of_a_theorem() {
        let look = |proved: bool, external: bool| {
            Look::of(&Brief {
                id: 1,
                display: "a".into(),
                label: "a".into(),
                module: None,
                kind: Kind::Instance,
                proved,
                external,
                is_root: false,
                library_doc: None,
                deps: 0,
                dom_size: 0,
                used_by: 0,
                downstream: 0,
                upstream: 0,
            })
        };
        assert_eq!(look(true, false), Look::Theorem);
        assert_eq!(look(false, false), Look::Definition);
        assert_eq!(look(true, true), Look::Library);
    }
}
