//! The window: the form (version, server folder, layer, build kind, more options). While a run
//! goes and after it, its state takes the form's place (view.rs). The choices are remembered
//! between starts.

use crate::fit::{self, Fit};
use crate::icons::Icon;
use crate::layer::{self, LayerSource, Pin};
use crate::net;
use crate::progress::{Outcome, Progress, Reporter};
use crate::repo::Repo;
use crate::theme::{self, *};
use crate::widgets::{self, Btn, CONTROL, Col, Pick};
use crate::worker::{self, Job, Profile};
use eframe::egui::{self, Align, Align2, Rect, Ui, pos2, vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

pub const WIDTH: f32 = 460.0;
pub const PAD: f32 = 22.0;
/// The window is at least this high, so it does not jump between short states.
pub const MIN_HEIGHT: f32 = 560.0;
/// Space below a field of the form.
const ROW_GAP: f32 = 20.0;
const SETTINGS_KEY: &str = "settings";

/// What is remembered between starts.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    pub branch: String,
    pub commit: String,
    pub target: String,
    pub layer: bool,
    /// Under its own key: the old one held `Pinned` as the default, which does not match `dev`.
    #[serde(rename = "layer_choice")]
    pub layer_source: LayerSource,
    pub profile: Profile,
    pub keep_backup: bool,
    pub details: bool,
    /// The last successful builds per profile (for the time estimate); never failed or
    /// cancelled ones.
    pub builds: HashMap<String, Vec<crate::estimate::Record>>,
    /// The last successful build, in words.
    pub last: String,
    /// Git URL of the server's repository; empty for the official one.
    pub server_url: String,
    /// Git URL of the layer's repository; empty for the official one.
    pub layer_url: String,
    /// Repository URLs used before (newest first), offered in Settings.
    pub recent_urls: Vec<String>,
    /// Non-official repository URLs the user confirmed to trust.
    pub trusted_urls: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        let target = dirs::home_dir()
            .map(|h| h.join("soulshale-server"))
            .unwrap_or_default();
        Self {
            branch: "dev".to_owned(),
            commit: String::new(),
            target: target.display().to_string(),
            layer: false,
            layer_source: LayerSource::Matching,
            profile: Profile::Release,
            keep_backup: true,
            details: false,
            builds: HashMap::new(),
            last: String::new(),
            server_url: String::new(),
            layer_url: String::new(),
            recent_urls: Vec::new(),
            trusted_urls: Vec::new(),
        }
    }
}

/// A value fetched in the background.
pub enum Fetch<T> {
    Loading,
    Ready(T),
    Failed(String),
}

type Shared<T> = Arc<Mutex<T>>;
/// The branches of a repository: (name, commit).
type BranchList = Fetch<Vec<(String, String)>>;

/// A run in progress or finished.
pub struct Run {
    pub progress: Shared<Progress>,
    pub cancel: Arc<AtomicBool>,
    pub job: Job,
    /// The finished run was taken into the settings.
    pub noted: bool,
}

/// What the window shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Main,
    /// The list of branches.
    Branches,
    Settings,
}

pub struct App {
    pub s: Settings,
    pub page: Page,
    pub draft: crate::settings::Draft,
    pub branches: Shared<Option<BranchList>>,
    /// The layer's branches: name → commit.
    pub layer_branches: Shared<Option<HashMap<String, String>>>,
    /// "server@rev layer@commit" → the layer commit that fits (fetched once in the background).
    pub fits: Shared<HashMap<String, Option<Fit>>>,
    /// commit → (first line of the message, date)
    pub commits: Shared<HashMap<String, Option<(String, String)>>>,
    /// revision → the layer pin of that version
    pub pins: Shared<HashMap<String, Option<Pin>>>,
    pub search: String,
    pub more: bool,
    pub run: Option<Run>,
    pub logo: egui::TextureHandle,
    pub notice: String,
    /// When the commit field last changed; lookups wait until typing pauses.
    commit_edited: f64,
    /// The source changed: once its branches are in, a branch it lacks gives way to its first.
    pub pick_branch: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let s: Settings = cc
            .storage
            .and_then(|st| eframe::get_value(st, SETTINGS_KEY))
            .unwrap_or_default();
        let logo = cc.egui_ctx.load_texture(
            "logo",
            crate::svg_image(crate::LOGO_SVG, 160),
            egui::TextureOptions::LINEAR,
        );
        let app = Self {
            s,
            page: Page::Main,
            draft: crate::settings::Draft::default(),
            branches: Arc::new(Mutex::new(None)),
            layer_branches: Arc::new(Mutex::new(None)),
            fits: Arc::default(),
            commits: Arc::default(),
            pins: Arc::default(),
            search: String::new(),
            more: false,
            run: None,
            logo,
            notice: String::new(),
            commit_edited: f64::NEG_INFINITY,
            pick_branch: false,
        };
        app.refresh_branches(&cc.egui_ctx);
        app
    }

    pub fn server_repo(&self) -> Repo {
        Repo::server(&self.s.server_url)
    }

    pub fn layer_repo(&self) -> Repo {
        Repo::layer(&self.s.layer_url)
    }

    pub fn refresh_branches(&self, ctx: &egui::Context) {
        *self.branches.lock().unwrap_or_else(|e| e.into_inner()) = Some(Fetch::Loading);
        *self
            .layer_branches
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = None;
        let (list, layers, ctx) = (
            self.branches.clone(),
            self.layer_branches.clone(),
            ctx.clone(),
        );
        let (server, layer) = (self.server_repo(), self.layer_repo());
        crate::proc::spawn(move || {
            let base = worker::base_dir();
            let result = match crate::repo::list_refs(&server, &base) {
                Ok(refs) => Fetch::Ready(net::branches(refs)),
                Err(f) => Fetch::Failed(f.title),
            };
            *list.lock().unwrap_or_else(|e| e.into_inner()) = Some(result);
            ctx.request_repaint();
            if let Ok(b) = crate::repo::list_refs(&layer, &base).map(net::branches) {
                *layers.lock().unwrap_or_else(|e| e.into_inner()) = Some(b.into_iter().collect());
                ctx.request_repaint();
            }
        });
    }

    /// The commit the form points at: the commit field, else the branch's newest commit.
    pub fn revision(&self) -> Option<String> {
        if !self.s.commit.trim().is_empty() {
            return Some(self.s.commit.trim().to_owned());
        }
        self.branch_sha(&self.s.branch)
    }

    /// The revision once typing in the commit field has paused, so lookups do not run per key.
    fn settled_revision(&self, ctx: &egui::Context) -> Option<String> {
        let typing = ctx.input(|i| i.time) - self.commit_edited < 0.6;
        if typing { None } else { self.revision() }
    }

    pub fn branch_sha(&self, branch: &str) -> Option<String> {
        let guard = self.branches.lock().unwrap_or_else(|e| e.into_inner());
        match guard.as_ref() {
            Some(Fetch::Ready(list)) => list
                .iter()
                .find(|(b, _)| b == branch)
                .map(|(_, s)| s.clone()),
            _ => None,
        }
    }

    /// The message of a commit (fetched once in the background).
    pub fn commit_title(&self, ctx: &egui::Context, sha: &str) -> Option<(String, String)> {
        let mut map = self.commits.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = map.get(sha) {
            return v.clone();
        }
        map.insert(sha.to_owned(), None);
        let slug = self.server_repo().slug?;
        let (commits, sha, ctx) = (self.commits.clone(), sha.to_owned(), ctx.clone());
        crate::proc::spawn(move || {
            let title = net::commit_title(&slug, &sha);
            commits
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(sha, title);
            ctx.request_repaint();
        });
        None
    }

    /// The layer pin of a version (fetched once in the background).
    pub fn pin(&self, ctx: &egui::Context, rev: &str) -> Option<Pin> {
        let slug = self.server_repo().slug?;
        let key = format!("{slug}@{rev}");
        let mut map = self.pins.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = map.get(&key) {
            return v.clone();
        }
        map.insert(key.clone(), None);
        let (pins, rev, ctx) = (self.pins.clone(), rev.to_owned(), ctx.clone());
        crate::proc::spawn(move || {
            let url = format!(
                "https://raw.githubusercontent.com/{slug}/{rev}/{}",
                layer::PIN_FILE
            );
            let pin = net::get_text(&url).ok().and_then(|t| layer::parse_pin(&t));
            pins.lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(key, pin);
            ctx.request_repaint();
        });
        None
    }

    /// The layer commit of `branch` that fits the chosen server version (looked up once in the
    /// background, as the run does at its start).
    fn fit(&self, ctx: &egui::Context, branch: &str) -> Option<Fit> {
        let server = self.server_repo().slug?;
        let layer = self.layer_repo().slug?;
        let rev = self.settled_revision(ctx)?;
        let head = self
            .layer_branches
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()?
            .get(branch)?
            .clone();
        let key = format!("{server}@{rev} {layer}@{head}");
        let mut map = self.fits.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = map.get(&key) {
            return v.clone();
        }
        map.insert(key.clone(), None);
        let (fits, ctx) = (self.fits.clone(), ctx.clone());
        crate::proc::spawn(move || {
            let fit = fit::pick(&server, &rev, &layer, &head);
            fits.lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(key, Some(fit));
            ctx.request_repaint();
        });
        None
    }

    /// After a change of the source: keeps the branch if the new repository has it, else takes
    /// its first (dev, main, then by name).
    fn pick_existing_branch(&mut self) {
        if !self.pick_branch {
            return;
        }
        let first = match self
            .branches
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
        {
            Some(Fetch::Ready(list)) => {
                if list.iter().any(|(b, _)| *b == self.s.branch) {
                    None
                } else {
                    list.first().map(|(b, _)| b.clone())
                }
            }
            Some(Fetch::Loading) => return,
            _ => None,
        };
        if let Some(b) = first {
            self.s.branch = b;
        }
        self.pick_branch = false;
    }

    pub fn running(&self) -> bool {
        self.run
            .as_ref()
            .is_some_and(|r| matches!(get_outcome(&r.progress), Outcome::Running))
    }

    pub fn start(&mut self, ctx: &egui::Context) {
        self.notice.clear();
        if self.s.target.trim().is_empty() {
            self.notice = "Choose a server folder first.".to_owned();
            return;
        }
        let job = Job {
            server: self.server_repo(),
            layer_repo: self.layer_repo(),
            branch: self.s.branch.clone(),
            commit: self.s.commit.trim().to_owned(),
            target: self.s.target.trim().into(),
            profile: self.s.profile,
            layer: self.s.layer.then(|| self.layer_resolved()),
            layer_fit: self.s.layer_source == LayerSource::Matching
                && self.layer_resolved() != LayerSource::Pinned,
            keep_backup: self.s.keep_backup,
            history: self
                .s
                .builds
                .get(self.s.profile.label())
                .cloned()
                .unwrap_or_default(),
        };
        let progress: Shared<Progress> = Arc::default();
        let cancel = Arc::new(AtomicBool::new(false));
        let rep = Reporter::new(progress.clone(), ctx.clone(), cancel.clone());
        let thread_job = job.clone();
        crate::proc::spawn(move || worker::run(thread_job, rep));
        self.run = Some(Run {
            progress,
            cancel,
            job,
            noted: false,
        });
        self.more = false;
    }

    /// "Build again": the form comes back, with the choices of the last run.
    pub fn back_to_form(&mut self) {
        self.run = None;
        self.notice.clear();
    }

    /// Remembers what a finished run tells for the next one.
    fn note_finished(&mut self) {
        let Some(run) = &mut self.run else { return };
        if run.noted {
            return;
        }
        // Failed and cancelled runs say nothing about how long a build takes.
        if let Outcome::Done(sum) = get_outcome(&run.progress) {
            run.noted = true;
            if let Some(rec) = sum.record {
                let builds = self.s.builds.entry(run.job.profile.label().to_owned());
                crate::estimate::push(builds.or_default(), rec);
            }
            self.s.last = format!(
                "Last build: {} · {} · {}",
                sum.built,
                run.job.profile.label(),
                crate::view::duration(sum.seconds)
            );
        }
    }
}

pub fn get_outcome(p: &Shared<Progress>) -> Outcome {
    p.lock().unwrap_or_else(|e| e.into_inner()).outcome.clone()
}

impl eframe::App for App {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, SETTINGS_KEY, &self.s);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.note_finished();
        self.pick_existing_branch();
        let screen = ui.ctx().content_rect();
        // Leaves room for the title bar and the task bar.
        let max_height = ui
            .ctx()
            .input(|i| i.viewport().monitor_size)
            .map_or(f32::INFINITY, |m| m.y - 100.0);
        ui.painter().rect_filled(screen, 0.0, colors(ui).bg);
        // On a small screen the window scrolls.
        let bottom = egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let origin = ui.max_rect().min;
                let mut col = Col {
                    x: origin.x + PAD,
                    y: origin.y + PAD,
                    w: WIDTH - 2.0 * PAD,
                };
                self.page(ui, &mut col);
                let height = col.y + PAD - origin.y;
                ui.allocate_rect(
                    Rect::from_min_size(origin, vec2(WIDTH, height)),
                    egui::Sense::hover(),
                );
                height
            })
            .inner;
        let height = bottom.max(MIN_HEIGHT).min(max_height).round();
        if (screen.height() - height).abs() > 1.0 {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(WIDTH, height)));
        }
    }
}

impl App {
    fn page(&mut self, ui: &mut Ui, col: &mut Col) {
        match self.page {
            Page::Branches => crate::view::branches(self, ui, col),
            Page::Settings => self.settings_page(ui, col),
            Page::Main => {
                self.header(ui, col);
                if !crate::view::run(self, ui, col) {
                    self.form(ui, col);
                }
            }
        }
    }

    /// Logo, title and the gear that opens Settings.
    fn header(&mut self, ui: &mut Ui, col: &mut Col) {
        let row = col.row(40.0);
        ui.painter().image(
            self.logo.id(),
            Rect::from_min_size(row.min, vec2(40.0, 40.0)),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
        theme::text(
            ui,
            pos2(row.left() + 52.0, row.center().y),
            Align2::LEFT_CENTER,
            ("Soulshale Builder", BRAND, colors(ui).fg),
            row.width() - 104.0,
        );
        let gear = Rect::from_min_size(pos2(row.right() - 40.0, row.top()), vec2(40.0, 40.0));
        let enabled = !self.running();
        if widgets::icon_button(ui, gear, Icon::Gear, enabled) {
            self.open_settings();
        }
        col.gap(26.0);
    }

    /// What is above the form: how the last run ended, a hint that a repository is not the
    /// official one, and what keeps a build from starting.
    fn banners(&mut self, ui: &mut Ui, col: &mut Col) {
        let c = colors(ui);
        if self.run.is_some() {
            let spans = [
                ("Cancelled.", STRONG, c.fg),
                (" Nothing in your server folder was changed.", BODY, c.fg),
            ];
            widgets::banner(ui, col, Icon::Check, c.ok, &spans);
        }
        if let Some(from) = self.other_source() {
            let spans = [
                ("Not the official code: ", BODY, c.fg),
                (from.as_str(), STRONG, c.fg),
            ];
            let resp = widgets::banner(ui, col, Icon::Warn, c.accent_fg, &spans);
            if resp.on_hover_text("Open Settings").clicked() {
                self.open_settings();
            }
        }
        if !self.notice.is_empty() {
            let spans = [(self.notice.as_str(), BODY, c.fg)];
            widgets::banner(ui, col, Icon::Warn, c.danger, &spans);
        }
    }

    /// The repositories in use that are not the official ones.
    fn other_source(&self) -> Option<String> {
        let (server, layer) = (self.server_repo(), self.layer_repo());
        match (server.official, layer.official || !self.s.layer) {
            (true, true) => None,
            (false, true) => Some(server.label()),
            (true, false) => Some(format!("{} (layer)", layer.label())),
            (false, false) => Some(format!("{} and {} (layer)", server.label(), layer.label())),
        }
    }

    /// The form.
    fn form(&mut self, ui: &mut Ui, col: &mut Col) {
        let ctx = ui.ctx().clone();
        let c = colors(ui);
        self.banners(ui, col);

        let label = |ui: &Ui, col: &mut Col, s: &str| {
            col.text(ui, Align::Min, &[(s, LABEL, c.fg)]);
            col.gap(8.0);
        };
        label(ui, col, "Version");
        self.version_field(ui, &ctx, col.row(CONTROL));
        col.gap(ROW_GAP);

        label(ui, col, "Server folder");
        self.folder_field(ui, col.row(CONTROL));
        // A path longer than its field stands below it in full.
        let path = self.s.target.as_str();
        let room = col.w - 84.0 - 8.0 - 26.0;
        if theme::line(ui, &[(path, BODY, c.fg)], f32::INFINITY)
            .size()
            .x
            > room
        {
            col.gap(8.0);
            col.note(ui, Align::Min, path);
        }
        col.gap(ROW_GAP);

        label(ui, col, "Bukkit layer");
        if let Some(i) = widgets::segmented(ui, col, &["Off", "On"], usize::from(self.s.layer)) {
            self.s.layer = i == 1;
        }
        col.gap(8.0);
        // The layer found for this version is under More options; here only if it may not fit.
        let (layer, mismatch) = self.layer_text(&ctx);
        if mismatch && self.s.layer {
            col.text(ui, Align::Min, &[(&layer, NOTE, c.danger)]);
        } else {
            col.note(ui, Align::Min, "For Spigot and Paper plugins.");
        }
        col.gap(ROW_GAP);

        label(ui, col, "Build");
        let labels = Profile::ALL.map(Profile::label);
        let sel = Profile::ALL
            .iter()
            .position(|p| *p == self.s.profile)
            .unwrap_or(0);
        if let Some(i) = widgets::segmented(ui, col, &labels, sel) {
            self.s.profile = Profile::ALL[i];
        }
        col.gap(8.0);
        col.note(ui, Align::Min, self.s.profile.note());
        col.gap(ROW_GAP);

        if widgets::fold(ui, col, "More options", self.more) {
            self.more = !self.more;
        }
        if self.more {
            self.more_options(ui, col, &layer);
            col.gap(ROW_GAP);
        }
        if widgets::wide_button(ui, col, "Build", Btn::Primary) {
            self.start(&ctx);
        }
        col.gap(14.0);
        let base = crate::view::home_short(&worker::base_dir());
        let needs =
            format!("Needs about 10 GB of free disk space. Tools and sources are kept in {base}.");
        col.note(ui, Align::Center, &needs);
        if !self.s.last.is_empty() {
            col.gap(6.0);
            col.note(ui, Align::Center, &self.s.last);
        }
        if self.run.is_some() {
            col.gap(ROW_GAP);
            crate::view::details(self, ui, col);
        }
    }

    /// The branch (and commit) to build; a click opens the list of branches.
    fn version_field(&mut self, ui: &mut Ui, ctx: &egui::Context, rect: Rect) {
        let c = colors(ui);
        let commit = self.s.commit.trim();
        let (note, color) = if !commit.is_empty() {
            (format!("at {commit}"), c.fg3)
        } else if let Some(sha) = self.branch_sha(&self.s.branch) {
            (
                format!("newest commit, {}", &sha[..sha.len().min(7)]),
                c.fg3,
            )
        } else {
            let (state, bad) = self.branch_state();
            (state.to_owned(), if bad { c.danger } else { c.fg3 })
        };
        let row = Pick {
            name: &self.s.branch,
            note: (&note, NOTE, color),
            end: Some((Icon::Right, c.fg3)),
            framed: true,
            chosen: false,
        };
        let resp = widgets::pick(ui, rect, &row);
        let clicked = resp.clicked();
        let title = self
            .settled_revision(ctx)
            .and_then(|r| self.commit_title(ctx, &r))
            .map(|(msg, _)| msg);
        resp.on_hover_ui(|ui| {
            ui.label(format!("{} {note}", self.s.branch));
            if let Some(msg) = &title {
                ui.label(msg);
            }
        });
        if clicked {
            self.search.clear();
            self.page = Page::Branches;
        }
    }

    /// The server folder: typed or picked.
    fn folder_field(&mut self, ui: &mut Ui, row: Rect) {
        let choose = Rect::from_min_max(pos2(row.right() - 84.0, row.top()), row.max);
        let field = Rect::from_min_max(row.min, pos2(choose.left() - 8.0, row.bottom()));
        let id = egui::Id::unique("target");
        widgets::text_field(
            ui,
            field,
            id,
            &mut self.s.target,
            "Folder of the server",
            (13.0, 13.0),
        );
        if widgets::button(ui, choose, "Choose", Btn::Secondary, None) {
            let mut dialog = rfd::FileDialog::new().set_title("Server folder");
            if std::path::Path::new(&self.s.target).is_dir() {
                dialog = dialog.set_directory(&self.s.target);
            }
            if let Some(dir) = dialog.pick_folder() {
                self.s.target = dir.display().to_string();
            }
        }
    }

    /// Why the chosen branch has no commit yet; true when that is a problem.
    fn branch_state(&self) -> (&'static str, bool) {
        match self
            .branches
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
        {
            Some(Fetch::Loading) | None => ("loading the branches…", false),
            Some(Fetch::Failed(_)) => ("branches not loaded", true),
            Some(Fetch::Ready(_)) => ("no longer exists", true),
        }
    }

    /// The layer has a branch of the same name as the chosen one.
    fn layer_has_branch(&self) -> bool {
        self.layer_branches
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .is_some_and(|b| b.contains_key(&self.s.branch))
    }

    /// The layer choice with "Matching" made concrete for the chosen version.
    fn layer_resolved(&self) -> LayerSource {
        layer::resolve(
            self.s.layer_source,
            &self.s.branch,
            &self.s.commit,
            self.layer_has_branch(),
        )
    }

    /// The line under "Bukkit layer": which layer the run takes; true when it may not fit.
    fn layer_text(&self, ctx: &egui::Context) -> (String, bool) {
        let source = self.layer_resolved();
        let version = match self.s.commit.trim() {
            "" => self.s.branch.clone(),
            commit => commit.to_owned(),
        };
        let layer = self.layer_repo();
        let repo = if layer.official {
            "Open Bukkit Layer".to_owned()
        } else {
            layer.label()
        };
        let branch = match source {
            LayerSource::SameBranch => self.s.branch.clone(),
            _ => "main".to_owned(),
        };
        if source == LayerSource::Pinned {
            let pin = self
                .settled_revision(ctx)
                .and_then(|r| self.pin(ctx, &r))
                .map_or_else(|| "release".to_owned(), |p| p.version);
            if layer::pin_may_mismatch(source, &self.s.branch, &self.s.commit) {
                return (format!("{repo} {pin}: older than {version}"), true);
            }
            return (format!("{repo} {pin} · pinned by {version}"), false);
        }
        if self.s.layer_source != LayerSource::Matching {
            return (format!("{repo} {branch} (newest, from source)"), false);
        }
        match self.fit(ctx, &branch) {
            Some(Fit::Commit { sha, older }) => {
                let fits = if older { "older commit, fits" } else { "fits" };
                (
                    format!(
                        "{repo} {branch}@{} · {fits} {version}",
                        &sha[..7.min(sha.len())]
                    ),
                    false,
                )
            }
            Some(Fit::None) => (format!("No layer commit fits {version} (too old)"), true),
            Some(Fit::Unknown(_)) => (
                format!("{repo} {branch} (newest; plugin ABI not checked)"),
                false,
            ),
            None => (
                format!("{repo} {branch} · finding the commit that fits"),
                false,
            ),
        }
    }

    /// The layer choices behind "More options" and the chosen one.
    fn layer_choices(&self, ctx: &egui::Context) -> ([String; 4], usize) {
        let release = match self.settled_revision(ctx).and_then(|r| self.pin(ctx, &r)) {
            Some(pin) => format!("Release {}", pin.version),
            None => "Release".to_owned(),
        };
        let sel = match self.s.layer_source {
            LayerSource::Matching => 0,
            LayerSource::Pinned => 1,
            LayerSource::Main => 2,
            LayerSource::SameBranch => 3,
        };
        let branch = format!("Branch {}", self.s.branch);
        let items = [
            "Matching".to_owned(),
            release,
            "Latest main".to_owned(),
            branch,
        ];
        (items, sel)
    }

    /// Commit, layer version and backup; `layer` names the layer a build would take.
    fn more_options(&mut self, ui: &mut Ui, col: &mut Col, layer: &str) {
        let c = colors(ui);
        let label = |ui: &Ui, col: &mut Col, s: &str| {
            col.text(ui, Align::Min, &[(s, STRONG, c.fg)]);
            col.gap(6.0);
        };
        label(ui, col, "Commit or tag");
        let resp = widgets::text_field(
            ui,
            col.row(CONTROL),
            egui::Id::unique("commit"),
            &mut self.s.commit,
            "Newest commit",
            (13.0, 13.0),
        );
        if resp.changed() {
            self.commit_edited = ui.input(|i| i.time);
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(700));
        }
        col.gap(16.0);

        label(ui, col, "Version of the layer");
        let same = self.layer_has_branch();
        if self.s.layer_source == LayerSource::SameBranch
            && !same
            && self.layer_branches.lock().is_ok_and(|b| b.is_some())
        {
            self.s.layer_source = LayerSource::Matching;
        }
        let ctx = ui.ctx().clone();
        let (items, sel) = self.layer_choices(&ctx);
        let items = items.each_ref().map(String::as_str);
        // The layer's branch of the same name is only offered if there is one.
        let shown = if same { &items[..] } else { &items[..3] };
        if let Some(i) = widgets::select(ui, col.row(CONTROL), shown, sel, self.s.layer) {
            self.s.layer_source = match i {
                0 => LayerSource::Matching,
                1 => LayerSource::Pinned,
                2 => LayerSource::Main,
                _ => LayerSource::SameBranch,
            };
        }
        col.gap(8.0);
        col.note(
            ui,
            Align::Min,
            "Only Matching is checked against the server.",
        );
        if self.s.layer {
            col.note(ui, Align::Min, layer);
        }
        col.gap(4.0);
        let keep = "Keep the previous version as soulshale.bak";
        if widgets::checkbox(ui, col, keep, self.s.keep_backup) {
            self.s.keep_backup = !self.s.keep_backup;
        }
        col.gap(-11.0);
    }
}
