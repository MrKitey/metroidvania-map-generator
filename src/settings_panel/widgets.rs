//! Editable size list of the Rooms tab.

use super::fields::{MAX_ROOM_SIDE, SizeFields, parse_side, size_fields};
use crate::render::ui_icons;
use crate::render::widgets::{self as w, PixelButton};
use crate::text::settings as text;
use egui::{Align, Layout, Ui};

const SIDE_W: f32 = 40.0;
const CROSS_W: f32 = 8.0;
const GAP: f32 = 4.0;
const COLUMN_GAP: f32 = 12.0;
/// Two fields, the cross between them, and the delete icon.
const COLUMN_W: f32 = 2.0 * SIDE_W + CROSS_W + w::ROW + 3.0 * GAP;

/// Width and height fields with a delete icon per size, on two columns when they fit,
/// then "Add size" and "Reset". Returns true if anything changed.
pub fn size_list(ui: &mut Ui, fields: &mut SizeFields, defaults: &[(u32, u32)]) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        w::section(ui, text::SIZES);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            w::hint(ui, &text::size_range(MAX_ROOM_SIDE));
        });
    });
    let columns = if ui.available_width() >= 2.0 * COLUMN_W + COLUMN_GAP {
        2
    } else {
        1
    };
    let mut remove = None;
    let mut refused = false;
    for (row, sizes) in fields.chunks_mut(columns).enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for (column, (width, height)) in sizes.iter_mut().enumerate() {
                let i = row * columns + column;
                if column > 0 {
                    ui.add_space(COLUMN_GAP - GAP);
                }
                ui.push_id(i, |ui| {
                    for (side, value) in [width, height].into_iter().enumerate() {
                        if side == 1 {
                            w::label_cell(ui, "x", CROSS_W);
                        }
                        let valid = parse_side(value).is_some();
                        refused |= !valid;
                        changed |= w::field(ui, value, SIDE_W, valid).changed();
                    }
                    if w::row_icon(ui, &ui_icons::TRASH, text::DELETE_SIZE, false, true).clicked() {
                        remove = Some(i);
                    }
                });
            }
        });
    }
    if refused {
        w::field_error(ui, &text::bad_sizes(MAX_ROOM_SIDE));
    }
    if let Some(i) = remove {
        fields.remove(i);
        changed = true;
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let add = PixelButton::new(text::ADD_SIZE).icon(&ui_icons::PLUS);
        if ui.add(add).clicked() {
            fields.push(("1".to_owned(), "1".to_owned()));
            changed = true;
        }
        if ui.add(PixelButton::new(text::RESET)).clicked() {
            *fields = size_fields(defaults);
            changed = true;
        }
    });
    changed
}
