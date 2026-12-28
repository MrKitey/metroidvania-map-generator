//! Shortcuts window and the labels that follow the cursor.

use super::picker::Ghost;
use super::theme::{LABEL, SMALL, pixel_font, tokens};
use super::ui_icons;
use super::widgets::{self as w, CursorLabel};
use crate::biome::Biome;
use crate::icon_lib::{self, IconDef};
use crate::layout::Layout;
use crate::text::hud::{self as t, SHORTCUT_COLUMNS};
use crate::world::{Marker, Room, RoomKind};
use egui::{Align2, Context, Id, Margin, Order, RichText, Ui, vec2};

/// Seconds the "copied" feedback stays next to the seed.
pub const COPIED_TIME: f64 = 1.5;

const HELP_W: f32 = 632.0;
const KEY_W: f32 = 136.0;

/// Shortcuts by theme, on two columns, in the top right corner.
pub fn draw_help(ctx: &Context, open: &mut bool) {
    let theme = tokens(ctx.global_style().visuals.dark_mode);
    let screen = ctx.content_rect();
    egui::Area::new(Id::unique("shortcuts"))
        .order(Order::Foreground)
        .anchor(Align2::RIGHT_TOP, vec2(-12.0, 60.0))
        .show(ctx, |ui| {
            w::block(theme.panel, theme.muted, 4, theme).show(ui, |ui| {
                ui.set_width(HELP_W.min(screen.width() - 32.0) - 2.0 * w::BORDER);
                ui.spacing_mut().item_spacing.y = 0.0;
                egui::Frame::NONE
                    .inner_margin(Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.heading(t::SHORTCUTS);
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if w::close(ui).clicked() {
                                        *open = false;
                                    }
                                },
                            );
                        });
                    });
                w::rule(ui);
                let height = (screen.height() - 160.0).max(120.0);
                egui::ScrollArea::vertical()
                    .max_height(height)
                    .min_scrolled_height(height)
                    .show(ui, |ui| {
                        egui::Frame::NONE
                            .inner_margin(Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.columns_const(|columns: &mut [Ui; 2]| {
                                    for (ui, groups) in columns.iter_mut().zip(SHORTCUT_COLUMNS) {
                                        shortcut_column(ui, groups);
                                    }
                                });
                            });
                    });
            });
        });
}

fn shortcut_column(ui: &mut Ui, groups: &[t::ShortcutGroup]) {
    let theme = w::colors(ui);
    for group in groups {
        ui.add_space(4.0);
        ui.label(
            RichText::new(group.title)
                .font(pixel_font(LABEL))
                .color(theme.accent),
        );
        ui.add_space(4.0);
        if !group.note.is_empty() {
            w::hint(ui, group.note);
        }
        for &(key, action) in group.rows {
            ui.horizontal(|ui| {
                ui.spacing_mut().interact_size.y = 26.0;
                ui.set_min_height(26.0);
                let key = RichText::new(key).size(SMALL);
                ui.allocate_ui_with_layout(
                    vec2(KEY_W, 26.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.set_min_width(KEY_W);
                        ui.label(key);
                    },
                );
                w::hint(ui, action);
            });
        }
        ui.add_space(8.0);
    }
}

/// Room name and its size, in cells and in pixels.
pub fn draw_tooltip(
    ctx: &Context,
    r: &Room,
    biomes: &[Biome],
    special: &[IconDef],
    layout: &Layout,
) {
    let biome = &biomes[r.biome].name;
    let mut name = match r.kind {
        RoomKind::Normal => biome.clone(),
        RoomKind::Corridor => t::CORRIDOR.to_owned(),
        RoomKind::Secret => t::secret_room(biome),
        RoomKind::Portal => t::portal_room(biome),
    };
    match r.marker {
        Some(Marker::Boss) => name.push_str(t::BOSS_SUFFIX),
        Some(Marker::Save) => name.push_str(t::SAVE_SUFFIX),
        None => {}
    }
    if let Some(id) = &r.icon {
        let label = icon_lib::find(special, id)
            .map(|d| d.label.as_str())
            .unwrap_or(id);
        name.push_str(&format!(" ({label})"));
    }
    let px = (r.w * layout.viewport.0, r.h * layout.viewport.1);
    CursorLabel {
        icon: None,
        swatch: None,
        text: &name,
        detail: &t::room_size((r.w, r.h), px),
    }
    .show(ctx);
}

/// Whether the rooms being placed or moved fit, with the size and the position in pixels
/// of a room alone.
pub fn draw_ghost_label(ctx: &Context, ghosts: &[Ghost], placing: bool, layout: &Layout) {
    let Some(first) = ghosts.first() else {
        return;
    };
    let (icon, text) = match (first.free, placing) {
        (false, _) => (&ui_icons::CLOSE, t::OCCUPIED),
        (true, true) => (&ui_icons::CHECK, t::PLACE_FREE),
        (true, false) => (&ui_icons::CHECK, t::DROP_FREE),
    };
    let detail = match ghosts {
        [g] => {
            let (vw, vh) = layout.viewport;
            t::ghost_label(
                g.choice.w,
                g.choice.h,
                i64::from(g.x) * i64::from(vw),
                i64::from(g.y) * i64::from(vh),
            )
        }
        _ => String::new(),
    };
    CursorLabel {
        icon: Some(icon),
        swatch: None,
        text,
        detail: &detail,
    }
    .show(ctx);
}

/// What a click with the biome brush does to the hovered room.
pub fn draw_paint_label(ctx: &Context, from: &Biome, to: &Biome, same: bool) {
    let text = if same {
        t::paint_same(&to.name)
    } else {
        t::paint_change(&from.name, &to.name)
    };
    CursorLabel {
        icon: Some(&ui_icons::BRUSH),
        swatch: Some(to.fill),
        text: &text,
        detail: "",
    }
    .show(ctx);
}

/// Number of rooms in the selection rectangle.
pub fn draw_selection_label(ctx: &Context, count: usize) {
    CursorLabel {
        icon: Some(&ui_icons::COPY),
        swatch: None,
        text: &t::selected(count),
        detail: "",
    }
    .show(ctx);
}
