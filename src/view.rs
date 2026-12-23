//! What the window shows in the form's place: the setup, the build's progress, the question before
//! a running server is stopped, done or failed, and the page with the list of branches.

use crate::app::{App, Fetch, Page};
use crate::icons::Icon;
use crate::progress::{Failure, Outcome, STEPS, StepId, Summary, Tool};
use crate::theme::{self, *};
use crate::widgets::{self, Btn, CONTROL, Col, Pick, R_BOX};
use eframe::egui::{self, Align, Align2, Rect, Stroke, Ui, pos2, vec2};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

pub fn duration(secs: u64) -> String {
    match secs {
        0..60 => format!("{secs} s"),
        60..3600 => format!("{} min {} s", secs / 60, secs % 60),
        _ => format!("{} h {} min", secs / 3600, secs % 3600 / 60),
    }
}

/// What the window needs of a run, copied so the worker is not held up while it is drawn.
struct Snapshot {
    outcome: Outcome,
    steps: Vec<St>,
    current: StepId,
    tools: Vec<Tool>,
    installing: bool,
    asking: bool,
    frac: f32,
    status: String,
    eta: Option<Instant>,
    eta_note: &'static str,
}

fn snapshot(app: &App) -> Option<Snapshot> {
    let run = app.run.as_ref()?;
    let p = run.progress.lock().unwrap_or_else(|e| e.into_inner());
    Some(Snapshot {
        outcome: p.outcome.clone(),
        steps: p.steps.clone(),
        current: p.current,
        tools: p.tools.clone(),
        installing: p.installing,
        asking: p.asking,
        frac: p.frac,
        status: p.status.clone(),
        eta: p.eta,
        eta_note: p.eta_note,
    })
}

/// Draws the state of the run; false if there is none to show and the form stands there.
pub fn run(app: &mut App, ui: &mut Ui, col: &mut Col) -> bool {
    let Some(p) = snapshot(app) else {
        return false;
    };
    match &p.outcome {
        Outcome::Cancelled => return false,
        Outcome::Running => {
            // The time left counts down without news from the worker.
            ui.ctx().request_repaint_after(Duration::from_secs(1));
            if p.asking {
                ask_stop(app, ui, col);
            } else if p.installing && p.current == StepId::Setup {
                setup(app, ui, col, &p.tools);
            } else {
                building(app, ui, col, &p);
            }
        }
        Outcome::Done(sum) => done(app, ui, col, sum),
        Outcome::Failed(fail) => failed(app, ui, col, fail),
    }
    true
}

fn title(ui: &Ui, col: &mut Col, align: Align, s: &str) {
    col.text(ui, align, &[(s, TITLE, colors(ui).fg)]);
    col.gap(8.0);
}

fn body(ui: &Ui, col: &mut Col, align: Align, s: &str) {
    col.text(ui, align, &[(s, BODY, colors(ui).fg2)]);
}

/// The server runs in the folder: stop it (with its save) and install, or cancel the run.
/// Asked on every build that finds it running; nothing skips the question.
fn ask_stop(app: &mut App, ui: &mut Ui, col: &mut Col) {
    title(ui, col, Align::Min, "Stop it and install?");
    body(ui, col, Align::Min, "A server is running in this folder.");
    col.gap(10.0);
    body(
        ui,
        col,
        Align::Min,
        "It stops like /stop: worlds and player data are saved first. Its window closes then. \
         Start server starts the new version.",
    );
    col.gap(18.0);
    let (cancel, stop) = widgets::two_buttons(
        ui,
        col,
        ("Cancel", Btn::Secondary),
        ("Stop and install", Btn::Primary),
    );
    if let Some(run) = &app.run {
        if cancel {
            run.cancel.store(true, Ordering::Relaxed);
        }
        if stop {
            run.progress
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .answer = Some(true);
        }
    }
}

fn cancel_button(app: &App, ui: &mut Ui, col: &mut Col) {
    if widgets::wide_button(ui, col, "Cancel", Btn::Secondary)
        && let Some(run) = &app.run
    {
        run.cancel.store(true, Ordering::Relaxed);
    }
}

fn setup(app: &mut App, ui: &mut Ui, col: &mut Col, tools: &[Tool]) {
    let c = colors(ui);
    title(ui, col, Align::Min, "One-time setup");
    let ready = tools.iter().filter(|t| t.st == St::Done).count();
    let line = format!(
        "{ready} of {} done. Later builds skip this step.",
        tools.len()
    );
    body(ui, col, Align::Min, &line);
    col.gap(18.0);
    for t in tools {
        let waits = t.st == St::Wait;
        let name = if waits {
            (t.name.as_str(), BODY, c.fg3)
        } else {
            (t.name.as_str(), STRONG, c.fg)
        };
        let top = col.y;
        let left = theme::line(ui, &[name], col.w).size().x + 24.0 + 16.0;
        // A long path takes more lines, not an ellipsis.
        let detail = [(t.detail.as_str(), NOTE, c.fg3)];
        let place = (col.x + left, top + 13.5, col.w - left);
        let height = theme::wrapped(ui, place, Align::Max, &detail) + 27.0;
        let row = col.row(height.max(48.0));
        let mid = row.top() + 24.0;
        widgets::state_mark(ui, pos2(row.left() + 9.0, mid), t.st);
        let at = pos2(row.left() + 24.0, mid);
        theme::text(ui, at, Align2::LEFT_CENTER, name, col.w);
        let line = Stroke::new(1.0, c.line);
        ui.painter().hline(row.x_range(), row.bottom() - 0.5, line);
    }
    col.gap(22.0);
    cancel_button(app, ui, col);
    col.gap(20.0);
    details(app, ui, col);
}

/// The headline of a running build and the line below it.
fn progress_words(p: &Snapshot) -> (String, String) {
    let Some(end) = p.eta else {
        let line = if p.eta_note.is_empty() {
            &p.status
        } else {
            p.eta_note
        };
        return ("Building".to_owned(), line.to_owned());
    };
    let left = end.saturating_duration_since(Instant::now());
    if left.is_zero() {
        let line = "The last parts take longest".to_owned();
        return ("Almost done".to_owned(), line);
    }
    let minutes = left.as_secs().div_ceil(60).max(1);
    (format!("{minutes} min left"), p.status.clone())
}

fn building(app: &mut App, ui: &mut Ui, col: &mut Col, p: &Snapshot) {
    let c = colors(ui);
    let (head, line) = progress_words(p);
    col.text(ui, Align::Min, &[(&head, NUMBER, c.fg)]);
    col.gap(8.0);
    body(
        ui,
        col,
        Align::Min,
        if line.is_empty() { " " } else { &line },
    );
    if line != p.status && !p.status.is_empty() {
        col.note(ui, Align::Min, &p.status);
    }
    col.gap(26.0);
    widgets::progress(ui, col.row(8.0), p.frac);
    col.gap(18.0);
    let row = col.row(44.0);
    let w = row.width() / STEPS.len() as f32;
    for (n, (id, name)) in STEPS.iter().enumerate() {
        let x = row.left() + w * (n as f32 + 0.5);
        widgets::state_mark(ui, pos2(x, row.top() + 9.0), p.steps[n]);
        let (style, color) = match p.steps[n] {
            _ if *id == p.current => (STEP_NOW, c.fg),
            St::Done => (STEP, c.fg2),
            _ => (STEP, c.fg3),
        };
        let at = pos2(x, row.top() + 34.0);
        theme::text(ui, at, Align2::CENTER_CENTER, (name, style, color), w);
    }
    col.gap(24.0);
    details(app, ui, col);
    col.note(
        ui,
        Align::Min,
        "Your server folder is only touched in the last step.",
    );
    col.gap(18.0);
    cancel_button(app, ui, col);
}

fn done(app: &mut App, ui: &mut Ui, col: &mut Col, sum: &Summary) {
    let c = colors(ui);
    col.gap(18.0);
    col.big_icon(ui, Icon::Check, c.accent_fg);
    col.gap(8.0);
    let head = format!("Done in {}", duration(sum.seconds));
    title(ui, col, Align::Center, &head);
    body(ui, col, Align::Center, &sum.built);
    col.gap(8.0);
    let path = home_short(&sum.binary);
    col.text(ui, Align::Center, &[(&path, CODE, c.fg2)]);
    if !sum.version.is_empty() {
        col.gap(8.0);
        col.note(ui, Align::Center, &sum.version);
    }
    if let Some(b) = &sum.backup {
        col.gap(8.0);
        let kept = format!("The previous version is kept as {b}.");
        col.note(ui, Align::Center, &kept);
    }
    col.gap(24.0);
    let row = col.row(CONTROL);
    if widgets::button(ui, row, "Start server", Btn::Primary, Some(Icon::Play)) {
        app.notice = start_server(&sum.binary).err().unwrap_or_default();
    }
    col.gap(10.0);
    let (open, again) = widgets::two_buttons(
        ui,
        col,
        ("Open folder", Btn::Secondary),
        ("Build again", Btn::Secondary),
    );
    if open {
        open_folder(&app.s.target);
    }
    if !app.notice.is_empty() {
        col.gap(14.0);
        col.text(ui, Align::Center, &[(&app.notice, NOTE, c.danger)]);
    }
    col.gap(20.0);
    details(app, ui, col);
    if again {
        app.back_to_form();
    }
}

fn failed(app: &mut App, ui: &mut Ui, col: &mut Col, fail: &Failure) {
    let c = colors(ui);
    col.gap(18.0);
    col.big_icon(ui, Icon::Warn, c.danger);
    col.gap(8.0);
    title(ui, col, Align::Center, &fail.title);
    if !fail.detail.is_empty() {
        body(ui, col, Align::Center, &fail.detail);
    }
    col.gap(24.0);
    col.text(ui, Align::Min, &[("What you can do", STRONG, c.fg)]);
    col.gap(2.0);
    for hint in &fail.hints {
        col.gap(6.0);
        let dot = pos2(col.x + 5.0, col.y + 12.0);
        ui.painter().circle_filled(dot, 3.0, c.fg2);
        let mut item = Col {
            x: col.x + 18.0,
            w: col.w - 18.0,
            ..*col
        };
        body(ui, &mut item, Align::Min, hint);
        col.y = item.y;
    }
    col.gap(20.0);
    log(app, ui, col);
    col.gap(4.0);
    let (copy, again) = widgets::two_buttons(
        ui,
        col,
        ("Copy log", Btn::Secondary),
        ("Build again", Btn::Primary),
    );
    if copy {
        ui.ctx().copy_text(log_lines(app).join("\n"));
        app.notice = "The log is in the clipboard.".to_owned();
    }
    if !app.notice.is_empty() {
        col.gap(14.0);
        col.note(ui, Align::Center, &app.notice);
    }
    if again {
        app.back_to_form();
    }
}

fn log_lines(app: &App) -> Vec<String> {
    let Some(run) = &app.run else {
        return Vec::new();
    };
    let p = run.progress.lock().unwrap_or_else(|e| e.into_inner());
    p.log.iter().cloned().collect()
}

/// "Details" with the log below it when open.
pub fn details(app: &mut App, ui: &mut Ui, col: &mut Col) {
    let label = if app.s.details {
        "Hide details"
    } else {
        "Details"
    };
    if widgets::fold(ui, col, label, app.s.details) {
        app.s.details = !app.s.details;
    }
    if app.s.details {
        log(app, ui, col);
    }
}

/// The log of the run, newest line at the bottom.
fn log(app: &App, ui: &mut Ui, col: &mut Col) {
    let c = colors(ui);
    let rect = col.row(150.0);
    ui.painter().rect(
        rect,
        R_BOX,
        c.well,
        Stroke::new(1.0, c.line),
        egui::StrokeKind::Inside,
    );
    let lines = log_lines(app);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(16.0, 10.0))));
    child.spacing_mut().item_spacing.y = 4.0;
    let height = child.fonts_mut(|f| f.row_height(&LOG.font()));
    egui::ScrollArea::both()
        .id_salt("log")
        .stick_to_bottom(true)
        .auto_shrink([false, false])
        .show_rows(&mut child, height, lines.len(), |ui, rows| {
            for l in &lines[rows] {
                let color = if l.starts_with("error") || l.starts_with("failed") {
                    c.danger
                } else if l.starts_with("warning") {
                    c.accent_fg
                } else {
                    c.fg
                };
                let line = egui::RichText::new(l).font(LOG.font()).color(color);
                ui.add(egui::Label::new(line).extend());
            }
        });
    col.gap(14.0);
}

/// The words next to the branches everybody meets, of the official repository.
fn branch_words(app: &App, branch: &str) -> &'static str {
    match branch {
        "dev" if app.server_repo().official => "Newest changes, ",
        "main" if app.server_repo().official => "The last release, ",
        _ => "",
    }
}

/// The page with the list of branches and its search field.
pub fn branches(app: &mut App, ui: &mut Ui, col: &mut Col) {
    let c = colors(ui);
    let ctx = ui.ctx().clone();
    let back = widgets::page_head(ui, col, "Version");
    if back || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.page = Page::Main;
    }
    let list = match app
        .branches
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
    {
        Some(Fetch::Ready(b)) => Some(Ok(b.clone())),
        Some(Fetch::Failed(e)) => Some(Err(e.clone())),
        _ => None,
    };
    let id = egui::Id::unique("branch-search");
    if ctx.memory(|m| m.focused().is_none()) {
        ctx.memory_mut(|m| m.request_focus(id));
    }
    let row = col.row(CONTROL);
    widgets::search_field(ui, row, id, &mut app.search, "Search branches");
    match list {
        None => {
            col.gap(14.0);
            for _ in 0..3 {
                ui.painter().rect_filled(col.row(CONTROL), R_BOX, c.raise);
                col.gap(8.0);
            }
        }
        Some(Err(e)) => {
            col.gap(60.0);
            col.big_icon(ui, Icon::Warn, c.accent_fg);
            col.gap(8.0);
            title(ui, col, Align::Center, &e);
            body(ui, col, Align::Center, "Check your internet connection.");
            col.gap(20.0);
            let row = col.row(CONTROL);
            let button = Rect::from_center_size(row.center(), vec2(94.0, CONTROL));
            if widgets::button(ui, button, "Try again", Btn::Primary, None) {
                app.refresh_branches(&ctx);
            }
        }
        Some(Ok(all)) => {
            let q = app.search.to_lowercase();
            let shown: Vec<&(String, String)> = all
                .iter()
                .filter(|(b, _)| b.to_lowercase().contains(&q))
                .collect();
            if shown.is_empty() {
                col.gap(20.0);
                let mut inner = Col {
                    x: col.x + 14.0,
                    ..*col
                };
                body(ui, &mut inner, Align::Min, "No branch matches your search.");
                col.y = inner.y;
                return;
            }
            col.gap(12.0);
            branch_rows(app, ui, col, &shown);
            col.gap(14.0);
            let count = match shown.len() {
                1 => "1 branch".to_owned(),
                n => format!("{n} branches"),
            };
            col.note(ui, Align::Center, &count);
        }
    }
}

/// The found branches; more than nine scroll.
fn branch_rows(app: &mut App, ui: &mut Ui, col: &mut Col, shown: &[&(String, String)]) {
    let c = colors(ui);
    let rect = col.row(CONTROL * shown.len().min(9) as f32);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    child.spacing_mut().item_spacing.y = 0.0;
    egui::ScrollArea::vertical()
        .id_salt("branches")
        .auto_shrink([false, false])
        .show_rows(&mut child, CONTROL, shown.len(), |ui, rows| {
            for (branch, sha) in &shown[rows] {
                let chosen = *branch == app.s.branch;
                let short = &sha[..sha.len().min(7)];
                let note = format!("{}{short}", branch_words(app, branch));
                let row = Pick {
                    name: branch,
                    note: (&note, NOTE, c.fg3),
                    end: chosen.then_some((Icon::Check, c.accent_fg)),
                    framed: false,
                    chosen,
                };
                let size = vec2(ui.available_width(), CONTROL);
                let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                let resp = widgets::pick(ui, rect, &row).on_hover_text(branch);
                if resp.clicked() {
                    app.s.branch.clone_from(branch);
                    app.s.commit.clear();
                    app.page = Page::Main;
                }
            }
        });
}

/// A path with the home folder shown as ~.
pub fn home_short(path: &std::path::Path) -> String {
    match dirs::home_dir().and_then(|h| path.strip_prefix(h).ok().map(std::path::Path::to_path_buf))
    {
        Some(rest) => format!("~{}{}", std::path::MAIN_SEPARATOR, rest.display()),
        None => path.display().to_string(),
    }
}

pub fn open_folder(dir: &str) {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(program).arg(dir).spawn();
}

/// The server in a console window of its own. The window closes when the server ends with 0
/// (`/stop`, or the builder stopping it for an install) and waits for a key after an error or
/// a crash, so its last messages can still be read.
#[cfg(windows)]
fn start_windows(dir: &std::path::Path, binary: &std::path::Path) -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
    // cmd keeps the quotes of a /C line that does not start with one.
    std::process::Command::new("cmd")
        .raw_arg(format!(
            "/C title Soulshale& \"{}\" || pause",
            binary.display()
        ))
        .current_dir(dir)
        .creation_flags(CREATE_NEW_CONSOLE)
        .spawn()
        .is_ok()
}

#[cfg(not(windows))]
fn start_windows(_dir: &std::path::Path, _binary: &std::path::Path) -> bool {
    false
}

/// Starts the server in a terminal window of its own, in the server folder.
pub fn start_server(binary: &std::path::Path) -> Result<(), String> {
    let dir = binary.parent().ok_or("No server folder")?;
    let started = if cfg!(windows) {
        start_windows(dir, binary)
    } else if cfg!(target_os = "macos") {
        let script = format!(
            "tell application \"Terminal\" to do script \"cd '{}' && ./soulshale\"",
            dir.display().to_string().replace('\'', "'\\''")
        );
        std::process::Command::new("osascript")
            .args(["-e", &script])
            .spawn()
            .is_ok()
    } else {
        let terminals: [(&str, &[&str]); 5] = [
            ("x-terminal-emulator", &["-e"]),
            ("gnome-terminal", &["--"]),
            ("konsole", &["-e"]),
            ("xfce4-terminal", &["-x"]),
            ("xterm", &["-e"]),
        ];
        terminals.iter().any(|(t, args)| {
            crate::proc::which(t).is_some()
                && std::process::Command::new(t)
                    .args(*args)
                    .arg(binary)
                    .current_dir(dir)
                    .spawn()
                    .is_ok()
        })
    };
    if started {
        Ok(())
    } else {
        Err("No terminal found to start the server in; start it from the folder.".to_owned())
    }
}
