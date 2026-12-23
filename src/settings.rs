//! The Settings page behind the gear: where the sources come from. By default the official
//! repositories; a fork is given by its Git URL. A repository that is not the official one needs
//! a one-time confirmation that its code is trusted. No login is stored: Git uses the machine's.

use crate::app::{App, Page};
use crate::icons::Icon;
use crate::repo::{self, LAYER_URL, Repo, SERVER_URL};
use crate::theme::{self, *};
use crate::widgets::{self, Btn, CONTROL, Col};
use eframe::egui::{self, Align, Align2, Ui, pos2};

/// How many repository URLs Settings remembers.
const RECENT: usize = 5;

/// The page's unsaved state.
#[derive(Default)]
pub struct Draft {
    pub server: String,
    pub layer: String,
    pub error: String,
    /// The cleaned-up URLs (server, layer) waiting for the trust confirmation.
    pub confirm: Option<(String, String)>,
}

impl App {
    pub fn open_settings(&mut self) {
        self.draft = Draft {
            server: self.s.server_url.clone(),
            layer: self.s.layer_url.clone(),
            ..Draft::default()
        };
        self.page = Page::Settings;
    }

    pub fn settings_page(&mut self, ui: &mut Ui, col: &mut Col) {
        if let Some((server, layer)) = self.draft.confirm.clone() {
            self.confirm_page(ui, col, &server, &layer);
            return;
        }
        let c = colors(ui);
        if widgets::page_head(ui, col, "Settings") {
            self.page = Page::Main;
        }
        let server_official = SERVER_URL.trim_end_matches(".git");
        let layer_official = LAYER_URL.trim_end_matches(".git");
        let server = &mut self.draft.server;
        repo_field(ui, col, "Server repository", server, server_official);
        let own = repo_state(
            ui,
            col,
            server,
            Repo::server,
            "A Git address: https or SSH.",
        );
        col.gap(20.0);
        let layer = &mut self.draft.layer;
        repo_field(ui, col, "Layer repository", layer, layer_official);
        let own = repo_state(ui, col, layer, Repo::layer, "") || own;
        col.gap(14.0);
        let row = col.row(22.0);
        let at = pos2(row.left(), row.center().y);
        let align = Align2::LEFT_CENTER;
        if widgets::link(ui, at, align, "Reset to official", FOLD, own) {
            self.draft.server.clear();
            self.draft.layer.clear();
        }
        col.gap(20.0);
        self.recent_list(ui, col);
        col.note(
            ui,
            Align::Min,
            "A private repository uses this computer's Git login (credential manager or SSH \
             key). The builder stores no passwords.",
        );
        if !self.draft.error.is_empty() {
            col.gap(14.0);
            col.text(ui, Align::Min, &[(&self.draft.error, MEDIUM, c.danger)]);
        }
        col.gap(18.0);
        let (cancel, save) =
            widgets::two_buttons(ui, col, ("Cancel", Btn::Secondary), ("Save", Btn::Primary));
        if cancel {
            self.page = Page::Main;
        }
        if save {
            self.save_settings(ui.ctx());
        }
    }

    /// The repository URLs used before; "Server" and "Layer" put one into that field.
    fn recent_list(&mut self, ui: &mut Ui, col: &mut Col) {
        let shown: Vec<String> = self
            .s
            .recent_urls
            .iter()
            .filter(|u| **u != self.draft.server && **u != self.draft.layer)
            .cloned()
            .collect();
        if shown.is_empty() {
            return;
        }
        let c = colors(ui);
        col.text(ui, Align::Min, &[("Recent", STRONG, c.fg)]);
        for url in shown {
            col.gap(6.0);
            let top = col.y;
            let place = (col.x, top, col.w - 120.0);
            let height = theme::wrapped(ui, place, Align::Min, &[(&url, CODE, c.fg2)]);
            let row = col.row(height);
            let mid = top + 10.5;
            let at = pos2(row.right(), mid);
            if widgets::link(ui, at, Align2::RIGHT_CENTER, "Layer", NOTE, true) {
                self.draft.layer.clone_from(&url);
            }
            let at = pos2(row.right() - 52.0, mid);
            if widgets::link(ui, at, Align2::RIGHT_CENTER, "Server", NOTE, true) {
                self.draft.server.clone_from(&url);
            }
        }
        col.gap(20.0);
    }

    fn save_settings(&mut self, ctx: &egui::Context) {
        let checked = |input: &str, what: &str, make: fn(&str) -> Repo| {
            repo::check_url(input)
                .map(|u| if make(&u).official { String::new() } else { u })
                .map_err(|e| format!("{what}: {e}"))
        };
        let server = checked(&self.draft.server, "Server repository", Repo::server);
        let layer = checked(&self.draft.layer, "Layer repository", Repo::layer);
        let (server, layer) = match (server, layer) {
            (Ok(s), Ok(l)) => (s, l),
            (Err(e), _) | (_, Err(e)) => {
                self.draft.error = e;
                return;
            }
        };
        let untrusted = [&server, &layer]
            .iter()
            .any(|u| !u.is_empty() && !self.s.trusted_urls.contains(u));
        if untrusted {
            self.draft.confirm = Some((server, layer));
            return;
        }
        self.apply_sources(ctx, server, layer);
    }

    fn apply_sources(&mut self, ctx: &egui::Context, server: String, layer: String) {
        for url in [&server, &layer] {
            if url.is_empty() {
                continue;
            }
            self.s.recent_urls.retain(|u| u != url);
            self.s.recent_urls.insert(0, url.clone());
            self.s.recent_urls.truncate(RECENT);
        }
        let changed = server != self.s.server_url || layer != self.s.layer_url;
        self.s.server_url = server;
        self.s.layer_url = layer;
        if changed {
            self.s.commit.clear();
            self.pick_branch = true;
            self.refresh_branches(ctx);
        }
        self.draft = Draft::default();
        self.page = Page::Main;
    }

    /// The one-time question before a repository that is not the official one is used.
    fn confirm_page(&mut self, ui: &mut Ui, col: &mut Col, server: &str, layer: &str) {
        let c = colors(ui);
        let mut urls: Vec<&str> = [server, layer]
            .into_iter()
            .filter(|u| !u.is_empty() && !self.s.trusted_urls.iter().any(|t| t == u))
            .collect();
        urls.dedup();
        col.gap(18.0);
        col.big_icon(ui, Icon::Warn, c.accent_fg);
        col.gap(8.0);
        let head = ("Not the official code", TITLE, c.fg);
        col.text(ui, Align::Center, &[head]);
        for url in &urls {
            col.gap(8.0);
            col.text(ui, Align::Center, &[(url, CODE, c.fg2)]);
        }
        col.gap(20.0);
        let (from, it) = if urls.len() == 1 {
            ("this repository", "it")
        } else {
            ("these repositories", "them")
        };
        let words = format!(
            "A build runs code from {from} on your computer. Go on only if you trust the people \
             behind {it}. You are asked once."
        );
        col.text(ui, Align::Center, &[(&words, BODY, c.fg2)]);
        col.gap(18.0);
        let (back, trust) = widgets::two_buttons(
            ui,
            col,
            ("Back", Btn::Secondary),
            ("I trust it", Btn::Primary),
        );
        if back {
            self.draft.confirm = None;
        }
        if trust {
            for url in urls {
                self.s.trusted_urls.push(url.to_owned());
            }
            self.apply_sources(ui.ctx(), server.to_owned(), layer.to_owned());
        }
    }
}

/// A repository URL field with its name above it.
fn repo_field(ui: &mut Ui, col: &mut Col, label: &str, value: &mut String, official: &str) {
    col.text(ui, Align::Min, &[(label, STRONG, colors(ui).fg)]);
    col.gap(6.0);
    let id = egui::Id::unique(label);
    widgets::text_field(ui, col.row(CONTROL), id, value, official, (13.0, 13.0));
}

/// The line below a repository field: `hint`, or that it is not the official repository (then
/// true).
fn repo_state(ui: &Ui, col: &mut Col, value: &str, make: fn(&str) -> Repo, hint: &str) -> bool {
    let own = !repo::check_url(value).is_ok_and(|u| make(&u).official);
    if own {
        let c = colors(ui);
        col.gap(8.0);
        let words = "Not the official repository";
        col.text(ui, Align::Min, &[(words, NOTE, c.accent_fg)]);
    } else if !hint.is_empty() {
        col.gap(8.0);
        col.note(ui, Align::Min, hint);
    }
    own
}
