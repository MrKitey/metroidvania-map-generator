//! Application state and the work done each frame: input, regeneration, camera,
//! hover, room placement and drawing.

mod dialogs;
mod header;
mod interact;
mod layers_panel;
mod map;
mod overlays;
mod session;
mod status_bar;
mod tools_panel;

use crate::biome::{self, Biome};
use crate::biomes::BiomesTab;
use crate::common::{Notice, SettingsAction};
use crate::icon_lib::{self, IconDef};
use crate::icons::Icons;
use crate::layer::LayerStack;
use crate::platform::WaylandDrop;
use crate::render::{self, COPIED_TIME};
use crate::settings;
use crate::settings_panel::{Generated, IconsTab, PANEL_MIN_W, PANEL_W, Settings};
use crate::text::status;
use crate::view::View;
use crate::world::{Params, World, time_seed};
use dialogs::{After, Dialog};
use egui::{FocusDirection, Frame, Key, Margin, Modifiers, Panel, Popup};
use header::HEADER_H;
use interact::Interaction;
use session::Session;
use status_bar::STATUS_H;
use std::collections::VecDeque;
use std::time::Duration;

/// Map size limits, as a number of room cells.
const MIN_CELLS: u32 = 96;
const MAX_CELLS: u32 = 5120;
const START_CELLS: u32 = 768;
const UNDO_LIMIT: usize = 50;

/// Snapshot of the map and the values regen may change.
pub(super) struct UndoEntry {
    layers: LayerStack,
    seed: u64,
    cells: u32,
    biomes: Vec<Biome>,
    generated: Generated,
}

/// Undo stack, with the values a snapshot needs besides the layers.
pub(super) struct History<'a> {
    undo: &'a mut VecDeque<UndoEntry>,
    seed: u64,
    cells: u32,
    biomes: &'a [Biome],
    generated: &'a Generated,
}

impl History<'_> {
    /// Pushes a snapshot. Drops the oldest entry past `UNDO_LIMIT`.
    pub(super) fn remember(&mut self, layers: &LayerStack) {
        self.undo.push_back(UndoEntry {
            layers: layers.clone(),
            seed: self.seed,
            cells: self.cells,
            biomes: self.biomes.to_vec(),
            generated: self.generated.clone(),
        });
        if self.undo.len() > UNDO_LIMIT {
            self.undo.pop_front();
        }
    }

    /// Drops the last snapshot, after an edit that changed nothing.
    pub(super) fn forget(&mut self) {
        self.undo.pop_back();
    }
}

/// Builds a world from the biomes and the settings.
fn build_world(cells: u32, seed: u64, biomes: &[Biome], settings: &Settings) -> World {
    let extras: Vec<_> = biomes.iter().map(Biome::extras).collect();
    World::generate(&Params {
        cells,
        seed,
        extras: &extras,
        min_rooms: settings.min_rooms(),
        max_rooms: settings.max_rooms(),
        sizes: &settings.sizes(),
    })
}

pub struct App {
    cells: u32,
    seed: u64,
    biomes: Vec<Biome>,
    special: Vec<IconDef>,
    settings: Settings,
    layers: LayerStack,
    view: View,
    icons: Icons,
    /// Set when the view must be refit to the map, done once the layout is known.
    fit: bool,
    /// Time of the last seed copy, used to show the "copied" feedback.
    copied_at: f64,
    help_open: bool,
    /// Rooms, biomes, layers and special rooms.
    tools: tools_panel::Tools,
    biomes_tab: BiomesTab,
    icons_tab: IconsTab,
    palette_open: bool,
    /// Settings the map on screen was generated with.
    generated: Generated,
    grid: bool,
    /// Layer group fill, border and name labels on the map.
    layer_frames: bool,
    /// Question waiting for an answer. It blocks the rest of the app.
    dialog: Option<Dialog>,
    /// Set once the user agreed to quit, so the window may close.
    quitting: bool,
    /// Set when a generation was refused on a locked layer.
    refused: bool,
    session: Session,
    interact: Interaction,
    /// File drops on Wayland, where winit does not report them.
    wayland_drop: Option<WaylandDrop>,
    undo: VecDeque<UndoEntry>,
    /// Dark UI theme when true.
    dark: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> App {
        let loaded = settings::load();
        render::install_fonts(&cc.egui_ctx);
        render::apply_theme(&cc.egui_ctx, loaded.dark);
        let seed = time_seed();
        let biomes = biome::load();
        let special = icon_lib::load();
        let settings = Settings::new(seed, &loaded);
        let world = build_world(START_CELLS, seed, &biomes, &settings);
        let layers = LayerStack::from_world(world);
        let mut icons = Icons::new();
        icons.sync(&special);
        let generated = Generated::new(&settings, &biomes);
        let mut app = App {
            cells: START_CELLS,
            seed,
            biomes,
            special,
            settings,
            layers,
            view: View::new(),
            icons,
            fit: true,
            copied_at: f64::NEG_INFINITY,
            help_open: false,
            tools: tools_panel::Tools::new(),
            biomes_tab: BiomesTab::new(),
            icons_tab: IconsTab::new(),
            palette_open: true,
            generated,
            grid: true,
            layer_frames: true,
            dialog: None,
            quitting: false,
            refused: false,
            session: Session::new(seed.to_string()),
            interact: Interaction::new(),
            wayland_drop: WaylandDrop::start(&cc.egui_ctx, cc),
            undo: VecDeque::new(),
            dark: loaded.dark,
        };
        crate::project::register_mime();
        app.open_startup();
        app
    }

    /// Flips the UI theme and writes it to settings.json.
    pub(super) fn toggle_theme(&mut self, ctx: &egui::Context) {
        self.dark = !self.dark;
        self.settings.set_dark(self.dark);
        render::apply_theme(ctx, self.dark);
        let _ = settings::save(&self.settings.settings());
    }

    /// Keeps a project name that is still the previous seed in step with the new one.
    fn change_seed(&mut self, seed: u64) {
        if self.session.name == self.seed.to_string() {
            self.session.name = seed.to_string();
        }
        self.seed = seed;
    }

    fn push_undo(&mut self) {
        History {
            undo: &mut self.undo,
            seed: self.seed,
            cells: self.cells,
            biomes: &self.biomes,
            generated: &self.generated,
        }
        .remember(&self.layers);
    }

    fn undo_edit(&mut self) {
        let Some(prev) = self.undo.pop_back() else {
            return;
        };
        self.layers = prev.layers;
        self.cells = prev.cells;
        self.biomes = prev.biomes;
        self.generated = prev.generated;
        self.change_seed(prev.seed);
        self.settings.set_seed(prev.seed);
        self.interact.clear();
    }

    /// Rebuilds the active layer from the current seed, cells and biomes.
    fn regen(&mut self) {
        self.settings.set_seed(self.seed);
        *self.layers.active_world_mut() =
            build_world(self.cells, self.seed, &self.biomes, &self.settings);
        self.generated = Generated::new(&self.settings, &self.biomes);
        self.interact.clear();
        self.fit = true;
    }

    fn apply_action(&mut self, action: SettingsAction) {
        self.refused = self.layers.is_active_locked();
        if self.refused {
            return;
        }
        // Snapshot before the seed and the biomes change, so undo restores them.
        self.push_undo();
        match action {
            SettingsAction::UseSeed(seed) => self.change_seed(seed),
            SettingsAction::Regenerate => self.change_seed(time_seed()),
            SettingsAction::ImportBiomes(biomes, path) => {
                self.biomes = biomes;
                self.session.notify(match biome::save(&self.biomes) {
                    Ok(_) => Notice::done(status::BIOMES_IMPORTED, path.display()),
                    Err(e) => Notice::error(status::BIOMES_FAILED, e),
                });
                self.change_seed(time_seed());
            }
        }
        self.regen();
    }

    /// Keyboard shortcuts. Returns after closing overlays, or asks to quit.
    /// While the project name is being typed, only Escape is handled. It cancels the edit.
    /// An open dialog or menu keeps the keyboard.
    fn handle_keys(&mut self, ctx: &egui::Context, now: f64) {
        if self.dialog.is_some() || Popup::is_any_open(ctx) {
            return;
        }
        if self.session.renaming {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.session.cancel_rename();
            }
            return;
        }

        // Tab moves between the controls once one of them has the keyboard.
        if ctx.memory(|m| m.focused()).is_none()
            && ctx.input(|i| i.key_pressed(Key::Tab) && i.modifiers.is_none())
        {
            self.settings.open = !self.settings.open;
            ctx.memory_mut(|m| m.move_focus(FocusDirection::None));
        }
        if !ctx.text_edit_focused() && ctx.input(|i| i.key_pressed(Key::L)) {
            self.tools.open = true;
            self.tools.tab = tools_panel::ToolsTab::Rooms;
        }
        if !ctx.text_edit_focused() && ctx.input(|i| i.key_pressed(Key::M)) {
            self.tools.open = true;
            self.tools.tab = tools_panel::ToolsTab::Biomes;
        }

        // Consumed, so a dialog opened by this key does not close on it.
        let mut escape = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::N)) {
            self.leave_project(ctx, After::New, now);
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::O)) {
            self.leave_project(ctx, After::Load, now);
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::S)) {
            self.save_project();
        }
        // A focused text field keeps Ctrl+Z for its own undo.
        if !ctx.text_edit_focused() && ctx.input(|i| i.modifiers.command && i.key_pressed(Key::Z)) {
            self.undo_edit();
        }
        if escape && self.help_open {
            self.help_open = false;
            escape = false;
        }
        if escape && self.interact.cancel() {
            escape = false;
        }
        if escape && self.tools.open {
            self.tools.open = false;
            escape = false;
        }

        if self.settings.open {
            return;
        }
        if escape {
            self.leave_project(ctx, After::Quit, now);
            return;
        }

        if ctx.text_edit_focused() {
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::C)) {
            self.fit = true;
        }
        if ctx.input(|i| i.key_pressed(Key::G)) {
            self.grid = !self.grid;
        }
        if ctx.input(|i| i.key_pressed(Key::F)) {
            self.layer_frames = !self.layer_frames;
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        self.guard_close(&ctx);
        self.handle_keys(&ctx, now);

        let panel = Frame::NONE.fill(render::tokens(self.dark).panel);
        Panel::top("header")
            .exact_size(HEADER_H)
            .resizable(false)
            .frame(panel.inner_margin(Margin::symmetric(12, 0)))
            .show(ui, |ui| self.draw_header(ui, now));
        let pending = self.generated.pending(&self.settings, &self.biomes);
        Panel::bottom("status")
            .exact_size(STATUS_H)
            .resizable(false)
            .frame(panel.inner_margin(Margin::symmetric(12, 0)))
            .show(ui, |ui| self.draw_status_bar(ui, now, pending));

        if self.tools.open {
            Panel::left("tools")
                .default_size(PANEL_W)
                .min_size(PANEL_MIN_W)
                .frame(panel)
                .show(ui, |ui| self.draw_tools_body(ui));
        }
        if self.settings.open {
            let action = Panel::right("settings")
                .default_size(PANEL_W)
                .min_size(PANEL_MIN_W)
                .frame(panel)
                .show(ui, |ui| self.settings.draw(ui, pending))
                .inner;
            if let Some(action) = action {
                self.apply_action(action);
            }
        }
        let notices = [
            self.settings.notice.take(),
            self.biomes_tab.notice.take(),
            self.icons_tab.notice.take(),
        ];
        for notice in notices.into_iter().flatten() {
            self.session.notify(notice);
        }

        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(render::tokens(self.dark).map))
            .show(ui, |ui| self.draw_map_panel(ui, now));
        if self.help_open {
            render::draw_help(&ctx, &mut self.help_open);
        }
        self.draw_dialog(&ctx, now);

        self.handle_dropped(&ctx, now);
        let wayland_paths = self
            .wayland_drop
            .as_mut()
            .map(|drop| drop.poll())
            .unwrap_or_default();
        self.open_dropped(&ctx, wayland_paths, now);
        self.sync_dirty(now);
        self.autosave(&ctx, now);

        if now - self.copied_at < COPIED_TIME || self.session.notice_expires() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        render::tokens(self.dark).map.to_normalized_gamma_f32()
    }
}
