//! Status bar: seed, room count, active layer, zoom, current mode and the last message.

use super::App;
use crate::render::{COPIED_TIME, SMALL, ui_icons, widgets as w};
use crate::settings_panel::Pending;
use crate::text::hud as t;
use egui::{Align, Label, Layout, RichText, Sense, Ui};

pub(super) const STATUS_H: f32 = 32.0;
const GAP: f32 = 28.0;

impl App {
    pub(super) fn draw_status_bar(&mut self, ui: &mut Ui, now: f64, pending: Pending) {
        let theme = w::colors(ui);
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            w::hint(ui, t::SEED);
            let seed = RichText::new(self.seed.to_string()).size(SMALL);
            let seed = ui
                .add(Label::new(seed).sense(Sense::click()))
                .on_hover_text(t::COPY_SEED);
            let copied = now - self.copied_at < COPIED_TIME;
            let icon = if copied {
                &ui_icons::CHECK
            } else {
                &ui_icons::COPY
            };
            let copy = w::row_icon(ui, icon, t::COPY_SEED, false, true);
            if seed.clicked() || copy.clicked() {
                ui.ctx().copy_text(self.seed.to_string());
                self.copied_at = now;
            }

            ui.spacing_mut().item_spacing.x = GAP;
            ui.add_space(GAP - 8.0);
            let layer = &self.layers.layers()[self.layers.active()];
            w::hint(ui, &t::rooms(self.layers.room_count()));
            w::hint(ui, &t::active_layer(&layer.name, layer.locked));
            w::hint(ui, &t::zoom(self.view.percent()));
            match self.mode() {
                Some(mode) => ui.label(RichText::new(mode).size(SMALL).color(theme.accent)),
                None => w::hint(ui, t::MODE_SELECT),
            };
            let message = self.status_message(pending);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let message = RichText::new(message).size(SMALL).color(theme.accent);
                ui.add(Label::new(message).truncate());
            });
        });
    }

    /// Gesture or tool in use. None while the mouse only selects.
    fn mode(&self) -> Option<String> {
        let moved = self.interact.moving_count();
        if let Some(choice) = self.interact.placing {
            Some(t::mode_place(choice.w, choice.h))
        } else if moved > 0 {
            Some(t::mode_move(moved))
        } else if let Some(id) = &self.interact.icon_drag {
            crate::icon_lib::find(&self.special, id).map(|def| t::mode_mark(&def.label))
        } else {
            let biome = self.biomes.get(self.interact.paint_biome?)?;
            Some(t::mode_paint(&biome.name))
        }
    }

    /// Most useful message right now. The first one that applies wins.
    fn status_message(&self, pending: Pending) -> String {
        let selected = self.interact.selected().len();
        if self.settings.open
            && let Some(error) = self.settings.first_error()
        {
            error
        } else if self.locked_notice() {
            t::not_generated(&self.layers.layers()[self.layers.active()].name)
        } else if let Some(error) = self.session.last_error() {
            format!("{error}.")
        } else if selected > 0 {
            t::selected(selected)
        } else if pending.count > 0 {
            t::pending(pending.count)
        } else if !self.session.dirty {
            String::new()
        } else if self.session.has_path() && self.settings.settings().autosave {
            t::UNSAVED_AUTOSAVE.to_owned()
        } else {
            t::UNSAVED.to_owned()
        }
    }
}
