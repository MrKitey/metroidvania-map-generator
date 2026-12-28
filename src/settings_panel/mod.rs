//! Side panel to edit generation settings. Special rooms live in the Tools panel.

mod fields;
mod icons_tab;
mod pending;
mod settings_tab;
mod widgets;

use crate::common::{Notice, SettingsAction};
use crate::render::widgets as w;
use crate::settings::{self, Settings as Saved};
use crate::text::{settings as text, status};
use crate::world::Sizes;
use egui::{Frame, Margin};
use fields::Fields;
pub use fields::SizeFields;
pub use icons_tab::IconsTab;
pub use pending::{Generated, Pending};
pub use widgets::size_list;

/// Default and smallest width of the side panels, in points.
pub const PANEL_W: f32 = 320.0;
pub const PANEL_MIN_W: f32 = 280.0;

pub struct Settings {
    pub open: bool,
    fields: Fields,
    /// Shows the current seed, can be edited and applied with "Use seed".
    seed: String,
    /// Message to show over the map, taken by the app each frame.
    pub notice: Option<Notice>,
}

impl Settings {
    pub fn new(seed: u64, saved: &Saved) -> Settings {
        Settings {
            open: false,
            fields: Fields::new(saved),
            seed: seed.to_string(),
            notice: None,
        }
    }

    /// Normal rooms per biome, at least 1.
    pub fn min_rooms(&self) -> usize {
        self.fields.min_rooms()
    }

    /// Never below the minimum. `usize::MAX` means no limit.
    pub fn max_rooms(&self) -> usize {
        self.fields.max_rooms()
    }

    /// Size of one in-game screen in pixels.
    pub fn viewport(&self) -> (u32, u32) {
        self.fields.viewport()
    }

    /// All allowed room sizes, ready for the generator.
    pub fn sizes(&self) -> Sizes {
        self.fields.room_sizes()
    }

    /// Editable size lists for the rooms panel.
    pub fn size_lists_mut(&mut self) -> (&mut SizeFields, &mut SizeFields, &mut SizeFields) {
        (
            &mut self.fields.sizes,
            &mut self.fields.boss_sizes,
            &mut self.fields.corridor_sizes,
        )
    }

    /// Writes the current fields to settings.json. Only a failure is reported.
    pub fn save_settings(&mut self) {
        if let Err(e) = settings::save(&self.fields.settings()) {
            self.notice = Some(Notice::error(status::SETTINGS_FAILED, e));
        }
    }

    /// Short message for the first field that holds a refused value.
    pub fn first_error(&self) -> Option<String> {
        self.fields.first_error()
    }

    /// Keeps the theme flag in sync with the header switch.
    pub fn set_dark(&mut self, dark: bool) {
        self.fields.dark = dark;
    }

    /// Current field values, validated, in the format saved to disk.
    pub fn settings(&self) -> Saved {
        self.fields.settings()
    }

    /// Called after each regeneration so the field shows the seed in use.
    pub fn set_seed(&mut self, seed: u64) {
        self.seed = seed.to_string();
    }

    /// Replaces the generation fields after a project load. The panel stays as it was.
    /// Keeps the theme, which is not part of a project file.
    pub fn apply_loaded(&mut self, seed: u64, saved: &Saved) {
        let dark = self.fields.dark;
        self.fields = Fields::new(saved);
        self.fields.dark = dark;
        self.set_seed(seed);
    }

    /// Draws the panel and returns what the user asked for, if anything.
    pub fn draw(&mut self, ui: &mut egui::Ui, pending: Pending) -> Option<SettingsAction> {
        ui.spacing_mut().item_spacing.y = 0.0;
        Frame::NONE
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(text::WINDOW_TITLE);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if w::close(ui).clicked() {
                            self.open = false;
                        }
                    });
                });
            });
        w::rule(ui);

        let mut action = None;
        if pending.count > 0 {
            action = settings_tab::draw_pending(ui, pending);
        }
        let mut changed = false;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (asked, edited) =
                    settings_tab::draw(ui, &mut self.fields, &mut self.seed, pending);
                action = action.take().or(asked);
                changed = edited;
            });
        if changed {
            self.save_settings();
        }
        action
    }
}
