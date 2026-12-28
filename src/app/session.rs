//! Project name, path, dirty flag and the messages shown over the map.

use super::dialogs::After;
use super::{MAX_CELLS, MIN_CELLS, START_CELLS, build_world};
use crate::common::Notice;
use crate::export::{self, MapData};
use crate::layer::LayerStack;
use crate::layout::Layout;
use crate::project::{self, Loaded, ProjectFile, Snapshot};
use crate::settings_panel::Generated;
use crate::storage;
use crate::text::status;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Seconds a success message stays. An error stays until it is closed.
const NOTICE_TIME: f64 = 4.0;

pub(super) struct Session {
    pub(super) name: String,
    path: Option<PathBuf>,
    created_at: String,
    pub(super) dirty: bool,
    dirty_at: f64,
    pub(super) renaming: bool,
    pub(super) rename_focus: bool,
    name_before: String,
    saved: Option<ProjectFile>,
    last: Option<ProjectFile>,
    notices: Vec<Notice>,
    /// Time each notice was first drawn, in the same order.
    shown_at: Vec<f64>,
}

impl Session {
    pub(super) fn new(name: String) -> Session {
        Session {
            name,
            path: None,
            created_at: project::utc_now(),
            dirty: true,
            dirty_at: 0.0,
            renaming: false,
            rename_focus: false,
            name_before: String::new(),
            saved: None,
            last: None,
            notices: Vec::new(),
            shown_at: Vec::new(),
        }
    }

    /// Shows a message. A new one replaces the previous one with the same title.
    pub(super) fn notify(&mut self, notice: Notice) {
        if let Some(i) = self.notices.iter().position(|n| n.title == notice.title) {
            self.close_notice(i);
        }
        self.notices.push(notice);
    }

    pub(super) fn notices(&self) -> &[Notice] {
        &self.notices
    }

    pub(super) fn close_notice(&mut self, i: usize) {
        self.notices.remove(i);
        if i < self.shown_at.len() {
            self.shown_at.remove(i);
        }
    }

    /// Drops the success messages shown long enough.
    pub(super) fn expire_notices(&mut self, now: f64) {
        self.shown_at.resize(self.notices.len(), now);
        for i in (0..self.notices.len()).rev() {
            if !self.notices[i].error && now - self.shown_at[i] >= NOTICE_TIME {
                self.close_notice(i);
            }
        }
    }

    /// True while a message is about to disappear by itself.
    pub(super) fn notice_expires(&self) -> bool {
        self.notices.iter().any(|n| !n.error)
    }

    pub(super) fn last_error(&self) -> Option<&str> {
        let error = self.notices.iter().rev().find(|n| n.error)?;
        Some(&error.title)
    }

    pub(super) fn has_path(&self) -> bool {
        self.path.is_some()
    }

    /// True when the open project was read from, or saved to, this file.
    pub(super) fn is_open(&self, path: &Path) -> bool {
        self.path.as_deref() == Some(path)
    }

    pub(super) fn start_rename(&mut self) {
        self.name_before = self.name.clone();
        self.renaming = true;
        self.rename_focus = true;
    }

    pub(super) fn cancel_rename(&mut self) {
        self.name = self.name_before.clone();
        self.renaming = false;
    }

    pub(super) fn finish_rename(&mut self, seed: u64) {
        self.renaming = false;
        let trimmed = self.name.trim().to_owned();
        self.name = if trimmed.is_empty() {
            seed.to_string()
        } else {
            trimmed
        };
    }

    fn reset_new(&mut self, name: String, now: f64) {
        self.name = name;
        self.path = None;
        self.created_at = project::utc_now();
        self.renaming = false;
        self.saved = None;
        self.last = None;
        self.dirty = true;
        self.dirty_at = now;
    }

    fn install(&mut self, name: String, path: Option<PathBuf>, file: ProjectFile) {
        self.name = name;
        self.path = path;
        self.created_at = file.created_at().to_owned();
        self.renaming = false;
        self.saved = Some(file.clone());
        self.last = Some(file);
        self.dirty = false;
    }

    fn mark_saved(&mut self, path: &Path, file: ProjectFile) {
        self.path = Some(path.to_owned());
        self.saved = Some(file.clone());
        self.last = Some(file);
        self.dirty = false;
    }

    /// Drops the message of a failed save once a later one worked.
    fn clear_save_error(&mut self) {
        if let Some(i) = self
            .notices
            .iter()
            .position(|n| n.title == status::SAVE_FAILED)
        {
            self.close_notice(i);
        }
    }

    fn sync(&mut self, current: ProjectFile, now: f64) {
        if self.saved.as_ref() != Some(&current) {
            if self.last.as_ref() != Some(&current) {
                self.dirty_at = now;
            }
            self.dirty = true;
        } else {
            self.dirty = false;
        }
        self.last = Some(current);
    }

    /// What the autosave timer wants this frame.
    fn autosave(&self, enabled: bool, secs: u64, now: f64) -> Autosave {
        if !enabled || !self.dirty || self.path.is_none() {
            return Autosave::Skip;
        }
        let delay = secs as f64;
        let elapsed = now - self.dirty_at;
        if elapsed >= delay {
            Autosave::Write(self.path.clone().unwrap())
        } else {
            Autosave::Wait((delay - elapsed).max(0.05))
        }
    }

    fn postpone(&mut self, now: f64) {
        self.dirty_at = now;
    }
}

enum Autosave {
    Skip,
    Write(PathBuf),
    Wait(f64),
}

/// Most recent project that is still on disk. Missing entries are dropped.
fn latest_project() -> Option<PathBuf> {
    let dir = storage::app_dir();
    for entry in project::read_recent(&dir) {
        if entry.path.is_file() {
            return Some(entry.path);
        }
        let _ = project::forget(&dir, &entry.path);
    }
    None
}

impl super::App {
    pub(super) fn open_startup(&mut self) {
        let path = project::startup_path().or_else(latest_project);
        let Some(path) = path else {
            return;
        };
        self.load_path(path);
    }

    pub(super) fn new_project(&mut self, now: f64) {
        self.seed = crate::world::time_seed();
        let name = self.seed.to_string();
        self.cells = START_CELLS;
        self.settings.set_seed(self.seed);
        self.layers = LayerStack::from_world(build_world(
            self.cells,
            self.seed,
            &self.biomes,
            &self.settings,
        ));
        self.generated = Generated::new(&self.settings, &self.biomes);
        self.interact.clear();
        self.undo.clear();
        self.fit = true;
        self.session.reset_new(name, now);
    }

    pub(super) fn load_project(&mut self) {
        if let Some(path) = project::load_dialog() {
            self.load_path(path);
        }
    }

    /// Returns false when nothing was written.
    pub(super) fn save_project(&mut self) -> bool {
        let path = self
            .session
            .path
            .clone()
            .or_else(|| project::save_dialog(&self.session.name, self.seed));
        path.is_some_and(|path| self.write_path(&path, true))
    }

    pub(super) fn load_path(&mut self, path: PathBuf) {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        if !path.is_file() {
            let _ = project::forget(&storage::app_dir(), &path);
            let title = status::load_failed(name);
            self.session.notify(Notice::error(title, status::MISSING));
            return;
        }
        match project::read(&path) {
            Ok(loaded) => {
                let notice = Notice::done(status::PROJECT_LOADED, path.display());
                self.session.notify(notice);
                self.apply_loaded(loaded, Some(path));
            }
            Err(err) => {
                let title = status::load_failed(name);
                self.session.notify(Notice::error(title, err));
            }
        }
    }

    fn apply_loaded(&mut self, loaded: Loaded, path: Option<PathBuf>) {
        let current = self.settings.settings();
        let mut settings = loaded.settings;
        settings.autosave = current.autosave;
        settings.autosave_secs = current.autosave_secs;
        self.settings.apply_loaded(loaded.seed, &settings);
        self.seed = loaded.seed;
        self.cells = loaded.cells.clamp(MIN_CELLS, MAX_CELLS);
        self.grid = loaded.grid;
        self.biomes = loaded.biomes;
        self.layers = loaded.layers;
        self.generated = Generated::new(&self.settings, &self.biomes);
        self.interact.clear();
        self.undo.clear();
        self.fit = true;
        self.session.created_at = loaded.created_at;
        let modified_at = loaded.modified_at;
        let file = self.project_file_named(&loaded.name);
        self.session.install(loaded.name, path, file);
        if let Some(path) = &self.session.path {
            let _ = project::remember(&storage::app_dir(), path, &self.session.name, &modified_at);
        }
    }

    /// `announce` shows a message. Autosave stays quiet unless it fails.
    fn write_path(&mut self, path: &Path, announce: bool) -> bool {
        let file = self.project_file();
        let settings = self.settings.settings();
        let layout = Layout::new(self.settings.viewport());
        let map = MapData {
            seed: self.seed,
            cells: self.cells,
            settings: &settings,
            layers: &self.layers,
            only_layer: None,
            biomes: &self.biomes,
            special: &self.special,
            layout: &layout,
        };
        let thumbnail = match export::thumbnail(&map) {
            Ok(png) => png,
            Err(err) => {
                self.session.notify(Notice::error(status::SAVE_FAILED, err));
                return false;
            }
        };
        match project::write(path, &file, &thumbnail) {
            Ok(modified_at) => {
                self.session.mark_saved(path, file);
                self.session.clear_save_error();
                let _ =
                    project::remember(&storage::app_dir(), path, &self.session.name, &modified_at);
                if announce {
                    self.session
                        .notify(Notice::done(status::PROJECT_SAVED, path.display()));
                }
                true
            }
            Err(err) => {
                self.session.notify(Notice::error(status::SAVE_FAILED, err));
                false
            }
        }
    }

    fn project_file(&self) -> ProjectFile {
        self.project_file_named(&self.session.name)
    }

    fn project_file_named(&self, name: &str) -> ProjectFile {
        ProjectFile::capture(&self.snapshot(name))
    }

    fn snapshot<'a>(&'a self, name: &'a str) -> Snapshot<'a> {
        Snapshot {
            name,
            seed: self.seed,
            cells: self.cells,
            grid: self.grid,
            created_at: &self.session.created_at,
            settings: self.settings.settings(),
            biomes: &self.biomes,
            layers: &self.layers,
        }
    }

    pub(super) fn handle_dropped(&mut self, ctx: &egui::Context, now: f64) {
        let dropped: Vec<PathBuf> = ctx.input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .map(|file| file.path().to_path_buf())
                .collect()
        });
        self.open_dropped(ctx, dropped, now);
    }

    /// Opens the first `.mmg`, or feeds an image to Special rooms when that tab is open.
    pub(super) fn open_dropped(&mut self, ctx: &egui::Context, dropped: Vec<PathBuf>, now: f64) {
        if dropped.is_empty() {
            return;
        }
        if self.tools.special_open()
            && self
                .icons_tab
                .handle_drops(&dropped, &mut self.special, &mut self.icons)
        {
            return;
        }
        let Some(path) = dropped.into_iter().find(|path| project::is_mmg(path)) else {
            self.session
                .notify(Notice::error(status::DROP_FAILED, status::NOT_MMG));
            return;
        };
        self.leave_project(ctx, After::Open(path), now);
    }

    pub(super) fn sync_dirty(&mut self, now: f64) {
        let snapshot = self.snapshot(&self.session.name);
        // Nothing changed since the last frame, so `dirty` is still right. This skips
        // copying every room and door each frame.
        if let Some(last) = &self.session.last
            && last.same_as(&snapshot)
        {
            return;
        }
        let current = ProjectFile::capture(&snapshot);
        self.session.sync(current, now);
    }

    pub(super) fn autosave(&mut self, ctx: &egui::Context, now: f64) {
        // An open question about unsaved changes must not be answered by the timer.
        if self.dialog.is_some() {
            return;
        }
        let settings = self.settings.settings();
        match self
            .session
            .autosave(settings.autosave, settings.autosave_secs, now)
        {
            Autosave::Skip => {}
            Autosave::Write(path) => {
                if !self.write_path(&path, false) {
                    self.session.postpone(now);
                    ctx.request_repaint_after(Duration::from_secs_f64(
                        settings.autosave_secs as f64,
                    ));
                }
            }
            Autosave::Wait(wait) => ctx.request_repaint_after(Duration::from_secs_f64(wait)),
        }
    }
}
