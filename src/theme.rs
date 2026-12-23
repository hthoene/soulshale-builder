//! Colours, fonts and text styles of the window: the theme of the Soulshale website (flat fills,
//! thin lines, Mona Sans, gold as the one accent), dark and light. The window follows the
//! system's mode; where the system names none it is dark.

use eframe::egui::epaint::text::{LayoutJob, TextFormat, TextWrapping, VariationCoords};
use eframe::egui::{
    self, Align, Color32, FontData, FontDefinitions, FontFamily, FontId, Galley, Pos2, Rect,
    Stroke, Ui, pos2,
};
use std::sync::Arc;

/// The colours of one mode.
pub struct Palette {
    pub bg: Color32,
    /// Fill of the version field, skeleton rows and banners' base.
    pub raise: Color32,
    /// Fill of text fields.
    pub field: Color32,
    /// Fill under the pointer and of the chosen branch.
    pub hover: Color32,
    /// Fill of the log.
    pub well: Color32,
    pub line: Color32,
    /// Waiting steps and disabled marks.
    pub line2: Color32,
    /// Border of fields and buttons.
    pub control: Color32,
    pub fg: Color32,
    pub fg2: Color32,
    pub fg3: Color32,
    /// Fill of the main button, the progress and the running step.
    pub accent: Color32,
    pub accent_hover: Color32,
    /// The accent as text, icon or thin line, readable on `bg`.
    pub accent_fg: Color32,
    pub on_accent: Color32,
    pub track: Color32,
    /// The chosen item of a segmented choice.
    pub chosen: Color32,
    pub ok: Color32,
    pub danger: Color32,
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

const DARK: Palette = Palette {
    bg: rgb(0x0e0e0e),
    raise: rgb(0x171717),
    field: rgb(0x1c1c1c),
    hover: rgb(0x232323),
    well: rgb(0x0a0a0a),
    line: rgb(0x2b2b2b),
    line2: rgb(0x5c5c5c),
    control: rgb(0x858585),
    fg: rgb(0xffffff),
    fg2: rgb(0xc9c9c9),
    fg3: rgb(0xa3a3a3),
    accent: rgb(0xe6b04a),
    accent_hover: rgb(0xdaaf5d),
    accent_fg: rgb(0xe6b04a),
    on_accent: rgb(0x171203),
    track: rgb(0x333333),
    chosen: rgb(0x474747),
    ok: rgb(0x6ed5a5),
    danger: rgb(0xff9191),
};

const LIGHT: Palette = Palette {
    bg: rgb(0xfaf8f3),
    raise: rgb(0xf3f1eb),
    field: rgb(0xffffff),
    hover: rgb(0xe8e6e0),
    well: rgb(0xf3f1eb),
    line: rgb(0xd0ccc4),
    line2: rgb(0xafa9a1),
    control: rgb(0x716d66),
    fg: rgb(0x221c1d),
    fg2: rgb(0x484443),
    fg3: rgb(0x595553),
    accent: rgb(0xe6b04a),
    accent_hover: rgb(0xd9a238),
    accent_fg: rgb(0x7a4900),
    on_accent: rgb(0x171203),
    track: rgb(0xdcd8cf),
    chosen: rgb(0xffffff),
    ok: rgb(0x076745),
    danger: rgb(0xa51e2c),
};

/// The colours of the mode the window is in.
pub fn colors(ui: &Ui) -> &'static Palette {
    if ui.visuals().dark_mode {
        &DARK
    } else {
        &LIGHT
    }
}

/// Mona Sans, one variable font: (family name, weight, optical size).
const FACES: [(&str, f32, f32); 4] = [
    ("regular", 400.0, 16.0),
    ("medium", 500.0, 16.0),
    ("semibold", 600.0, 16.0),
    ("display", 600.0, 32.0),
];

fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    for (name, weight, size) in FACES {
        let mut data = FontData::from_static(include_bytes!("../assets/MonaSans.ttf"));
        data.tweak.coords = VariationCoords::new([(b"wght", weight), (b"opsz", size)]);
        fonts.font_data.insert(name.into(), Arc::new(data));
        let mut list = vec![name.to_owned()];
        list.extend(fallback.iter().cloned());
        if name == "regular" {
            fonts
                .families
                .insert(FontFamily::Proportional, list.clone());
        }
        fonts.families.insert(FontFamily::Name(name.into()), list);
    }
    fonts
}

pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    for (theme, c) in [(egui::Theme::Dark, &DARK), (egui::Theme::Light, &LIGHT)] {
        let mut v = theme.default_visuals();
        v.panel_fill = c.bg;
        v.window_fill = c.raise;
        v.window_stroke = Stroke::new(1.0, c.control);
        v.extreme_bg_color = c.field;
        v.selection.bg_fill = c.accent;
        v.selection.stroke = Stroke::new(1.0, c.on_accent);
        v.text_cursor.stroke = Stroke::new(1.5, c.accent_fg);
        v.override_text_color = Some(c.fg);
        ctx.set_visuals_of(theme, v);
    }
    ctx.all_styles_mut(|s| {
        s.text_styles.insert(egui::TextStyle::Body, NOTE.font());
        s.text_styles.insert(egui::TextStyle::Button, NOTE.font());
        s.text_styles.insert(egui::TextStyle::Monospace, LOG.font());
        s.spacing.scroll.bar_width = 6.0;
    });
}

/// A text style: size, face, line height and letter spacing, in points.
#[derive(Clone, Copy)]
pub struct Type {
    size: f32,
    face: &'static str,
    line: f32,
    spacing: f32,
}

const fn ty(size: f32, face: &'static str, line: f32, spacing: f32) -> Type {
    Type {
        size,
        face,
        line,
        spacing,
    }
}

pub const NUMBER: Type = ty(44.0, "display", 48.0, -1.98);
pub const TITLE: Type = ty(22.0, "display", 26.0, -0.55);
pub const BRAND: Type = ty(20.0, "display", 30.0, -0.4);
pub const BODY: Type = ty(16.0, "regular", 24.0, 0.0);
pub const MEDIUM: Type = ty(16.0, "medium", 24.0, 0.0);
pub const STRONG: Type = ty(16.0, "semibold", 24.0, 0.0);
pub const LABEL: Type = ty(15.0, "semibold", 22.0, 0.0);
pub const FOLD: Type = ty(15.0, "regular", 22.0, 0.0);
pub const NOTE: Type = ty(14.0, "regular", 21.0, 0.0);
pub const STEP: Type = ty(13.0, "regular", 20.0, 0.0);
pub const STEP_NOW: Type = ty(13.0, "semibold", 20.0, 0.0);
pub const CODE: Type = ty(14.0, MONO, 21.0, 0.0);
pub const LOG: Type = ty(12.5, MONO, 20.0, 0.0);
const MONO: &str = "mono";

impl Type {
    pub fn font(self) -> FontId {
        let family = if self.face == MONO {
            FontFamily::Monospace
        } else {
            FontFamily::Name(self.face.into())
        };
        FontId::new(self.size, family)
    }

    fn format(self, color: Color32) -> TextFormat {
        TextFormat {
            font_id: self.font(),
            line_height: Some(self.line),
            extra_letter_spacing: self.spacing,
            color,
            valign: Align::Center,
            ..TextFormat::default()
        }
    }
}

/// A piece of text in one style and colour.
pub type Span<'a> = (&'a str, Type, Color32);

fn job(spans: &[Span]) -> LayoutJob {
    let mut job = LayoutJob::default();
    for (s, t, color) in spans {
        job.append(s, 0.0, t.format(*color));
    }
    job
}

/// One line of text, cut with an ellipsis at `width`.
pub fn line(ui: &Ui, spans: &[Span], width: f32) -> Arc<Galley> {
    let mut job = job(spans);
    job.wrap = TextWrapping::truncate_at_width(width);
    ui.painter().layout_job(job)
}

/// Draws one line of text, cut with an ellipsis at `width`, at `pos` (`align` says which point of
/// it that is); returns its place.
pub fn text(ui: &Ui, pos: Pos2, align: egui::Align2, span: Span, width: f32) -> Rect {
    let galley = line(ui, &[span], width);
    let rect = align.anchor_size(pos, galley.size());
    ui.painter().galley(rect.min, galley, span.2);
    rect
}

/// Draws wrapped text into the column from `x` with `width` at `y`; returns its height. Nothing
/// is cut: a path or address longer than a line breaks inside.
pub fn wrapped(ui: &Ui, (x, y, width): (f32, f32, f32), align: Align, spans: &[Span]) -> f32 {
    let mut job = job(spans);
    job.wrap.max_width = width;
    job.halign = align;
    let galley = ui.painter().layout_job(job);
    let left = match align {
        Align::Min => x,
        Align::Center => x + width / 2.0,
        Align::Max => x + width,
    };
    let height = galley.size().y;
    ui.painter().galley(pos2(left, y), galley, colors(ui).fg);
    height
}

/// State of a step or tool.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum St {
    Wait,
    Run,
    Done,
    Skip,
    Fail,
}
