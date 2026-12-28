//! Settings sections: seed, screen size, room counts and autosave.

use super::fields::{Fields, Number};
use super::{Pending, SettingsAction};
use crate::render::ui_icons;
use crate::render::widgets::{self as w, PixelButton};
use crate::text::{hud, settings as text};
use egui::{Frame, Margin, RichText, Stroke, Ui};

const NUMBER_W: f32 = 64.0;

fn section(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    Frame::NONE
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.set_min_width(ui.available_width());
            w::section(ui, title);
            body(ui);
        });
}

/// Name on the left, field and unit on the right. An accent mark means the value waits
/// for the next generation. Returns true when the text changed.
fn number_row(ui: &mut Ui, name: &str, field: &mut Number, unit: &str, waiting: bool) -> bool {
    let error = field.error();
    let accent = waiting || error.is_some();
    let changed = ui
        .horizontal(|ui| {
            if waiting {
                w::mark(ui);
            }
            let t = w::colors(ui);
            let color = if accent { t.accent } else { t.muted };
            let label = ui.label(RichText::new(name).color(color));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !unit.is_empty() {
                    w::label_cell(ui, unit, 20.0);
                }
                w::field(ui, &mut field.text, NUMBER_W, error.is_none())
                    .labelled_by(label.id)
                    .changed()
            })
            .inner
        })
        .inner;
    if changed {
        field.update();
    }
    if let Some(error) = field.error() {
        w::field_error(ui, &error);
    }
    changed
}

/// Returns what the user asked for, and whether a field changed.
pub fn draw(
    ui: &mut Ui,
    fields: &mut Fields,
    seed: &mut String,
    pending: Pending,
) -> (Option<SettingsAction>, bool) {
    let mut action = None;
    let mut changed = false;

    section(ui, text::SEED, |ui| {
        let parsed = seed.trim().parse().ok();
        ui.horizontal(|ui| {
            let button = PixelButton::new(text::USE_SEED).enabled(parsed.is_some());
            let width = ui.available_width() - button.size(ui.ctx()).x - 10.0;
            w::field(ui, seed, width, parsed.is_some());
            if ui.add(button).clicked()
                && let Some(seed) = parsed
            {
                action = Some(SettingsAction::UseSeed(seed));
            }
        });
        if parsed.is_none() {
            w::field_error(ui, text::INVALID_SEED);
        }
    });
    w::rule(ui);

    section(ui, text::SCREEN_SIZE, |ui| {
        changed |= number_row(ui, text::WIDTH, &mut fields.viewport_w, text::PIXELS, false);
        changed |= number_row(
            ui,
            text::HEIGHT,
            &mut fields.viewport_h,
            text::PIXELS,
            false,
        );
    });
    w::rule(ui);

    section(ui, text::ROOMS_PER_BIOME, |ui| {
        let min = &mut fields.min_rooms;
        changed |= number_row(ui, text::MINIMUM, min, "", pending.min_rooms);
        if min.error().is_none() {
            w::hint(ui, &text::range(min.min, min.max));
        }
        let max = &mut fields.max_rooms;
        changed |= number_row(ui, text::MAXIMUM, max, "", pending.max_rooms);
        if fields.max_is_raised() {
            w::hint(ui, &text::raised_to_min(fields.min_rooms()));
        } else {
            w::hint(ui, text::NO_LIMIT);
        }
    });
    w::rule(ui);

    section(ui, text::AUTOSAVE, |ui| {
        changed |= w::checkbox(ui, &mut fields.autosave, text::AUTOSAVE_ON).changed();
        let secs = &mut fields.autosave_secs;
        changed |= number_row(ui, text::AUTOSAVE_DELAY, secs, text::SECONDS, false);
    });
    (action, changed)
}

/// Reminder at the bottom of the panel, with the button that applies the changes.
pub fn draw_pending(ui: &mut Ui, pending: Pending) -> Option<SettingsAction> {
    let t = w::colors(ui);
    egui::Panel::bottom("settings-pending")
        .resizable(false)
        .show_separator_line(false)
        .frame(
            Frame::NONE
                .fill(t.raised)
                .inner_margin(Margin::symmetric(12, 12)),
        )
        .show(ui, |ui| {
            let top = ui.max_rect().expand(12.0);
            ui.painter().hline(
                top.x_range(),
                top.min.y + 1.0,
                Stroke::new(w::BORDER, t.accent),
            );
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.horizontal(|ui| {
                w::mark(ui);
                ui.colored_label(t.accent, text::pending(pending.count));
            });
            ui.label(RichText::new(text::NEXT_GENERATION).size(crate::render::SMALL));
            let button = PixelButton::new(hud::REGENERATE)
                .icon(&ui_icons::DICE)
                .primary();
            ui.add(button)
                .clicked()
                .then_some(SettingsAction::Regenerate)
        })
        .inner
}
