//! The drawn parts of the window: buttons, fields, choices, banners and the column they stand in.

use crate::icons::{self, Icon};
use crate::theme::{self, *};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    pos2, vec2,
};

/// Height of buttons, fields and list rows.
pub const CONTROL: f32 = 46.0;
/// Space between two buttons side by side.
const BETWEEN: f32 = 10.0;
const ICON: f32 = 20.0;
const BIG_ICON: f32 = 48.0;
/// Radii: buttons and fields, segmented choices, pickers and boxes, the progress bar.
const R_CONTROL: f32 = 5.0;
const R_TRACK: f32 = 8.0;
pub const R_BOX: f32 = 10.0;
const PILL: CornerRadius = CornerRadius::same(255);

/// A column of the window: `y` is where the next part goes.
#[derive(Clone, Copy)]
pub struct Col {
    pub x: f32,
    pub y: f32,
    pub w: f32,
}

impl Col {
    /// The next `height` points over the whole width.
    pub fn row(&mut self, height: f32) -> Rect {
        let rect = Rect::from_min_size(pos2(self.x, self.y), vec2(self.w, height));
        self.y += height;
        rect
    }

    pub fn gap(&mut self, height: f32) {
        self.y += height;
    }

    /// Wrapped text; nothing of it is cut.
    pub fn text(&mut self, ui: &Ui, align: Align, spans: &[Span]) {
        self.y += theme::wrapped(ui, (self.x, self.y, self.w), align, spans);
    }

    pub fn note(&mut self, ui: &Ui, align: Align, s: &str) {
        self.text(ui, align, &[(s, NOTE, colors(ui).fg3)]);
    }

    pub fn big_icon(&mut self, ui: &Ui, icon: Icon, color: Color32) {
        let r = self.row(BIG_ICON);
        icons::draw(ui, icon, r.center(), BIG_ICON, color);
    }
}

fn sense(enabled: bool) -> Sense {
    if enabled {
        Sense::click()
    } else {
        Sense::hover()
    }
}

/// A clickable place with the hand cursor and a ring when it has the keyboard focus.
pub fn hit(ui: &mut Ui, rect: Rect, enabled: bool, radius: f32) -> Response {
    let resp = ui.allocate_rect(rect, sense(enabled));
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            radius + 2.0,
            Stroke::new(2.0, colors(ui).accent_fg),
            StrokeKind::Outside,
        );
    }
    resp
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Btn {
    Primary,
    Secondary,
}

/// A button; returns whether it was clicked.
pub fn button(ui: &mut Ui, rect: Rect, label: &str, kind: Btn, icon: Option<Icon>) -> bool {
    let c = colors(ui);
    let resp = hit(ui, rect, true, R_CONTROL);
    let hover = resp.hovered();
    let (fill, border, style, color) = match kind {
        Btn::Primary => {
            let fill = if hover { c.accent_hover } else { c.accent };
            (fill, fill, STRONG, c.on_accent)
        }
        Btn::Secondary if hover => (c.hover, c.fg2, MEDIUM, c.fg),
        Btn::Secondary => (c.bg, c.control, MEDIUM, c.fg),
    };
    ui.painter().rect(
        rect,
        R_CONTROL,
        fill,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    let galley = theme::line(ui, &[(label, style, color)], rect.width() - 16.0);
    let lead = if icon.is_some() { ICON + 6.0 } else { 0.0 };
    let left = rect.center().x - (lead + galley.size().x) / 2.0;
    if let Some(icon) = icon {
        let at = pos2(left + ICON / 2.0, rect.center().y);
        icons::draw(ui, icon, at, ICON, color);
    }
    let top = rect.center().y - galley.size().y / 2.0;
    ui.painter().galley(pos2(left + lead, top), galley, color);
    resp.clicked()
}

/// A button over the whole width.
pub fn wide_button(ui: &mut Ui, col: &mut Col, label: &str, kind: Btn) -> bool {
    let rect = col.row(CONTROL);
    button(ui, rect, label, kind, None)
}

/// Two buttons side by side; returns which was clicked.
pub fn two_buttons(
    ui: &mut Ui,
    col: &mut Col,
    left: (&str, Btn),
    right: (&str, Btn),
) -> (bool, bool) {
    let row = col.row(CONTROL);
    let size = vec2((row.width() - BETWEEN) / 2.0, row.height());
    let l = Rect::from_min_size(row.min, size);
    let r = Rect::from_min_size(pos2(row.right() - size.x, row.top()), size);
    (
        button(ui, l, left.0, left.1, None),
        button(ui, r, right.0, right.1, None),
    )
}

/// A round-cornered button that is only an icon (Settings, Back, Clear).
pub fn icon_button(ui: &mut Ui, rect: Rect, icon: Icon, enabled: bool) -> bool {
    let c = colors(ui);
    let resp = hit(ui, rect, enabled, R_BOX);
    let color = if !enabled {
        c.line2
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, R_BOX, c.hover);
        c.fg
    } else {
        c.fg2
    };
    icons::draw(ui, icon, rect.center(), ICON, color);
    resp.clicked()
}

/// The head of a page over the form: the way back and the title. Returns whether back was
/// clicked.
pub fn page_head(ui: &mut Ui, col: &mut Col, title: &str) -> bool {
    col.gap(-6.0);
    let row = col.row(40.0);
    let back = Rect::from_min_size(pos2(row.left() - 8.0, row.top()), vec2(40.0, 40.0));
    let clicked = icon_button(ui, back, Icon::Back, true);
    let c = colors(ui);
    theme::text(
        ui,
        pos2(row.left() + 40.0, row.center().y),
        Align2::LEFT_CENTER,
        (title, TITLE, c.fg),
        row.width() - 40.0,
    );
    col.gap(18.0);
    clicked
}

/// "More options", "Details": a line that opens and closes what is below it. Returns whether it
/// was clicked.
pub fn fold(ui: &mut Ui, col: &mut Col, label: &str, open: bool) -> bool {
    col.gap(-6.0);
    let row = col.row(40.0);
    let color = colors(ui).fg2;
    let galley = theme::line(ui, &[(label, FOLD, color)], row.width() - 40.0);
    let rect = Rect::from_min_size(
        pos2(row.left() - 4.0, row.top()),
        vec2(26.0 + galley.size().x + 8.0, row.height()),
    );
    let resp = hit(ui, rect, true, R_TRACK);
    let color = if resp.hovered() { colors(ui).fg } else { color };
    let icon = if open { Icon::Down } else { Icon::Right };
    let mid = rect.center().y;
    icons::draw(ui, icon, pos2(rect.left() + 10.0, mid), ICON, color);
    theme::text(
        ui,
        pos2(rect.left() + 26.0, mid),
        Align2::LEFT_CENTER,
        (label, FOLD, color),
        row.width() - 40.0,
    );
    col.gap(10.0);
    resp.clicked()
}

/// A quiet text link at `pos`; returns whether it was clicked.
pub fn link(ui: &mut Ui, pos: egui::Pos2, align: Align2, s: &str, style: Type, on: bool) -> bool {
    let c = colors(ui);
    let galley = theme::line(ui, &[(s, style, Color32::PLACEHOLDER)], f32::INFINITY);
    let rect = align.anchor_size(pos, galley.size());
    let resp = hit(ui, rect.expand(4.0), on, R_CONTROL);
    let color = match (on, resp.hovered()) {
        (false, _) => c.line2,
        (true, true) => c.fg,
        (true, false) => c.fg2,
    };
    ui.painter().galley(rect.min, galley, color);
    resp.clicked()
}

/// The frame of a text field.
fn field_frame(ui: &Ui, rect: Rect, active: bool) {
    let c = colors(ui);
    let border = if active {
        c.accent_fg
    } else if ui.rect_contains_pointer(rect) {
        c.fg2
    } else {
        c.control
    };
    ui.painter().rect(
        rect,
        R_CONTROL,
        c.field,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
}

/// A text field in `rect`; its text leaves `left` and `right` points free for what stands there.
pub fn text_field(
    ui: &mut Ui,
    rect: Rect,
    id: egui::Id,
    value: &mut String,
    hint: &str,
    (left, right): (f32, f32),
) -> Response {
    let c = colors(ui);
    field_frame(ui, rect, ui.memory(|m| m.has_focus(id)));
    let inner = Rect::from_min_max(
        pos2(rect.left() + left, rect.top()),
        pos2(rect.right() - right, rect.bottom()),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::left_to_right(Align::Center)),
    );
    let hint = egui::RichText::new(hint).font(BODY.font()).color(c.fg3);
    child.add(
        egui::TextEdit::singleline(value)
            .id(id)
            .frame(egui::Frame::NONE)
            .hint_text(hint)
            .font(BODY.font())
            .text_color(c.fg)
            .desired_width(inner.width()),
    )
}

/// The search field with its icon and, once something is typed, the button that clears it.
pub fn search_field(ui: &mut Ui, rect: Rect, id: egui::Id, value: &mut String, hint: &str) {
    text_field(ui, rect, id, value, hint, (36.0, 44.0));
    let mid = rect.center().y;
    let at = pos2(rect.left() + 21.0, mid);
    icons::draw(ui, Icon::Search, at, ICON, colors(ui).fg3);
    if !value.is_empty() {
        let clear = Rect::from_center_size(pos2(rect.right() - 22.0, mid), vec2(36.0, 36.0));
        if icon_button(ui, clear, Icon::Close, true) {
            value.clear();
            ui.memory_mut(|m| m.request_focus(id));
        }
    }
}

/// A row to pick from or that opens a page: the branch icon, a name, a quiet word next to it and
/// an icon at its end.
pub struct Pick<'a> {
    pub name: &'a str,
    pub note: Span<'a>,
    pub end: Option<(Icon, Color32)>,
    /// With a border: a field of the form. Without one: a row of a list.
    pub framed: bool,
    pub chosen: bool,
}

pub fn pick(ui: &mut Ui, rect: Rect, p: &Pick) -> Response {
    let c = colors(ui);
    let resp = hit(ui, rect, true, R_BOX);
    let fill = if resp.hovered() || p.chosen {
        c.hover
    } else if p.framed {
        c.raise
    } else {
        c.bg
    };
    let border = if p.framed {
        Stroke::new(1.0, c.control)
    } else {
        Stroke::NONE
    };
    ui.painter()
        .rect(rect, R_BOX, fill, border, StrokeKind::Inside);
    let mid = rect.center().y;
    let branch = pos2(rect.left() + 24.0, mid);
    icons::draw(ui, Icon::Branch, branch, ICON, c.fg3);
    if let Some((icon, color)) = p.end {
        icons::draw(ui, icon, pos2(rect.right() - 24.0, mid), ICON, color);
    }
    let left = rect.left() + 44.0;
    let room = rect.width() - 44.0 - 44.0;
    // The note gives way to a long name.
    let name = theme::text(
        ui,
        pos2(left, mid),
        Align2::LEFT_CENTER,
        (p.name, STRONG, c.fg),
        room,
    );
    let rest = room - name.width() - 10.0;
    if rest > 40.0 {
        theme::text(
            ui,
            pos2(name.right() + 10.0, mid),
            Align2::LEFT_CENTER,
            p.note,
            rest,
        );
    }
    resp
}

/// A choice of a few items side by side; returns the clicked one.
pub fn segmented(ui: &mut Ui, col: &mut Col, items: &[&str], sel: usize) -> Option<usize> {
    let c = colors(ui);
    let rect = col.row(48.0);
    ui.painter().rect(
        rect,
        R_TRACK,
        c.raise,
        Stroke::new(1.0, c.line),
        StrokeKind::Inside,
    );
    let inner = rect.shrink(5.0);
    let gap = 4.0;
    let n = items.len().max(1) as f32;
    let w = (inner.width() - gap * (n - 1.0)) / n;
    let mut clicked = None;
    for (i, item) in items.iter().enumerate() {
        let left = inner.left() + (w + gap) * i as f32;
        let cell = Rect::from_min_size(pos2(left, inner.top()), vec2(w, inner.height()));
        let resp = hit(ui, cell, true, R_CONTROL);
        let mut color = c.fg2;
        if i == sel {
            ui.painter().rect_filled(cell, R_CONTROL, c.chosen);
            if !ui.visuals().dark_mode {
                ui.painter().rect_stroke(
                    cell,
                    R_CONTROL,
                    Stroke::new(1.0, c.line2),
                    StrokeKind::Inside,
                );
            }
            color = c.fg;
        } else if resp.hovered() {
            ui.painter().rect_filled(cell, R_CONTROL, c.hover);
            color = c.fg;
        }
        let at = (cell.center(), Align2::CENTER_CENTER);
        theme::text(ui, at.0, at.1, (item, MEDIUM, color), w - 8.0);
        if resp.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}

/// A field that opens a list to choose from; returns the clicked item.
pub fn select(ui: &mut Ui, rect: Rect, items: &[&str], sel: usize, enabled: bool) -> Option<usize> {
    let c = colors(ui);
    let resp = hit(ui, rect, enabled, R_CONTROL);
    field_frame(ui, rect, false);
    let color = if enabled { c.fg } else { c.line2 };
    let mid = rect.center().y;
    theme::text(
        ui,
        pos2(rect.left() + 13.0, mid),
        Align2::LEFT_CENTER,
        (items.get(sel).unwrap_or(&""), BODY, color),
        rect.width() - 56.0,
    );
    let down = pos2(rect.right() - 20.0, mid);
    icons::draw(ui, Icon::Down, down, ICON, color);
    let mut clicked = None;
    egui::Popup::menu(&resp)
        .width(rect.width() - 14.0)
        .show(|ui| {
            for (i, item) in items.iter().enumerate() {
                let size = vec2(ui.available_width(), 38.0);
                let (row, _) = ui.allocate_exact_size(size, Sense::hover());
                let resp = hit(ui, row, true, R_CONTROL);
                if resp.hovered() || i == sel {
                    ui.painter().rect_filled(row, R_CONTROL, c.hover);
                }
                theme::text(
                    ui,
                    pos2(row.left() + 8.0, row.center().y),
                    Align2::LEFT_CENTER,
                    (item, BODY, c.fg),
                    row.width() - 44.0,
                );
                if i == sel {
                    let at = pos2(row.right() - 18.0, row.center().y);
                    icons::draw(ui, Icon::Check, at, ICON, c.accent_fg);
                }
                if resp.clicked() {
                    clicked = Some(i);
                    ui.close();
                }
            }
        });
    clicked
}

/// A box to tick with its words; returns whether it was clicked.
pub fn checkbox(ui: &mut Ui, col: &mut Col, label: &str, on: bool) -> bool {
    let c = colors(ui);
    let row = col.row(CONTROL);
    let resp = hit(ui, row, true, R_CONTROL);
    let mark = Rect::from_min_size(pos2(row.left(), row.center().y - 10.0), vec2(ICON, ICON));
    let (fill, border) = match (on, resp.hovered()) {
        (true, false) => (c.accent, c.accent),
        (true, true) => (c.accent_hover, c.accent_hover),
        (false, false) => (c.field, c.control),
        (false, true) => (c.hover, c.fg2),
    };
    let border = Stroke::new(1.0, border);
    ui.painter()
        .rect(mark, 3.0, fill, border, StrokeKind::Inside);
    if on {
        icons::draw(ui, Icon::Check, mark.center(), 18.0, c.on_accent);
    }
    theme::text(
        ui,
        pos2(row.left() + 28.0, row.center().y),
        Align2::LEFT_CENTER,
        (label, BODY, c.fg),
        row.width() - 28.0,
    );
    resp.clicked()
}

/// A message in a tinted box with its icon.
pub fn banner(ui: &mut Ui, col: &mut Col, icon: Icon, color: Color32, spans: &[Span]) -> Response {
    let c = colors(ui);
    let shape = ui.painter().add(egui::Shape::Noop);
    let top = col.y;
    let (x, w) = (col.x + 49.0, col.w - 49.0 - 17.0);
    let height = theme::wrapped(ui, (x, top + 15.0, w), Align::Min, spans) + 30.0;
    let rect = col.row(height);
    icons::draw(ui, icon, pos2(rect.left() + 27.0, top + 27.0), ICON, color);
    ui.painter().set(
        shape,
        egui::epaint::RectShape::new(
            rect,
            R_BOX,
            c.bg.lerp_to_gamma(color, 0.09),
            Stroke::new(1.0, c.bg.lerp_to_gamma(color, 0.45)),
            StrokeKind::Inside,
        ),
    );
    col.gap(24.0);
    ui.interact(
        rect,
        ui.scope_id().with(("banner", top as i32)),
        Sense::click(),
    )
}

pub fn progress(ui: &Ui, rect: Rect, frac: f32) {
    let c = colors(ui);
    ui.painter().rect_filled(rect, PILL, c.track);
    let w = (rect.width() * frac.clamp(0.0, 1.0)).max(rect.height());
    let done = Rect::from_min_size(rect.min, vec2(w, rect.height()));
    ui.painter().rect_filled(done, PILL, c.accent);
}

/// The mark of a step or tool: a tick when done, a dot while it runs or waits.
pub fn state_mark(ui: &Ui, at: egui::Pos2, st: St) {
    let c = colors(ui);
    let p = ui.painter();
    match st {
        St::Done => icons::draw(ui, Icon::Check, at, 18.0, c.accent_fg),
        St::Fail => icons::draw(ui, Icon::Close, at, 18.0, c.danger),
        St::Run => {
            p.circle_filled(at, 4.0, c.accent);
        }
        St::Wait => {
            p.circle_filled(at, 4.0, c.line2);
        }
        St::Skip => {
            let dash = Rect::from_center_size(at, vec2(8.0, 2.0));
            p.rect_filled(dash, 1.0, c.line2);
        }
    }
}
