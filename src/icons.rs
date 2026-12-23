//! The icons of the window: the website's line icons (24 × 24, round ends), drawn by resvg at the
//! exact pixel size and tinted when painted.

use eframe::egui::{self, Color32, Pos2, Rect, TextureHandle, Ui, pos2, vec2};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Icon {
    Back,
    Branch,
    Check,
    Close,
    Down,
    Gear,
    Play,
    Right,
    Search,
    Warn,
}

impl Icon {
    fn shape(self) -> &'static str {
        match self {
            Icon::Back => r#"<path d="M14 7l-5 5 5 5"/>"#,
            Icon::Branch => {
                r#"<circle cx="7" cy="5.5" r="2.2"/><circle cx="7" cy="18.5" r="2.2"/><circle cx="17" cy="8" r="2.2"/><path d="M7 7.7v8.6M17 10.2c0 3-3 3.6-7 4.3"/>"#
            }
            Icon::Check => r#"<path d="M5 12.5l4.5 4.5L19 7.5"/>"#,
            Icon::Close => r#"<path d="M6 6l12 12M18 6L6 18"/>"#,
            Icon::Down => r#"<path d="M7 10l5 5 5-5"/>"#,
            Icon::Gear => {
                r#"<circle cx="12" cy="12" r="3"/><path d="M9.7 5.4L10 2.4L14 2.4L14.3 5.4L16.6 6.7L19.3 5.4L21.3 9L18.9 10.7L18.9 13.3L21.3 15L19.3 18.6L16.6 17.3L14.3 18.6L14 21.6L10 21.6L9.7 18.6L7.4 17.3L4.7 18.6L2.7 15L5.1 13.3L5.1 10.7L2.7 9L4.7 5.4L7.4 6.7z"/>"#
            }
            Icon::Play => r#"<path d="M7 5v14l12-7z"/>"#,
            Icon::Right => r#"<path d="M10 7l5 5-5 5"/>"#,
            Icon::Search => r#"<circle cx="11" cy="11" r="6.5"/><path d="M16 16l4.5 4.5"/>"#,
            Icon::Warn => r#"<path d="M12 4L2.8 20h18.4zM12 10v4.5M12 17.4v.1"/>"#,
        }
    }
}

/// Draws `icon` around `center`, `size` points wide.
pub fn draw(ui: &Ui, icon: Icon, center: Pos2, size: f32, color: Color32) {
    let scale = ui.ctx().pixels_per_point();
    let px = (size * scale).round().max(1.0) as u32;
    let side = px as f32 / scale;
    let snap = |v: f32| ((v - side / 2.0) * scale).round() / scale;
    let rect = Rect::from_min_size(pos2(snap(center.x), snap(center.y)), vec2(side, side));
    ui.painter().image(
        texture(ui, icon, px).id(),
        rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        color,
    );
}

/// The white icon at `px` × `px`, made once per size.
fn texture(ui: &Ui, icon: Icon, px: u32) -> TextureHandle {
    let id = egui::Id::unique(("icon", icon, px));
    if let Some(t) = ui.data(|d| d.get_temp::<TextureHandle>(id)) {
        return t;
    }
    // The large icons of the messages have a thinner line, as on the website.
    let width = if px as f32 / ui.ctx().pixels_per_point() > 30.0 {
        1.5
    } else {
        1.7
    };
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round">{}</svg>"##,
        icon.shape()
    );
    let image = crate::svg_image(svg.as_bytes(), px);
    let tex = ui
        .ctx()
        .load_texture(format!("{icon:?}"), image, egui::TextureOptions::LINEAR);
    ui.data_mut(|d| d.insert_temp(id, tex.clone()));
    tex
}
