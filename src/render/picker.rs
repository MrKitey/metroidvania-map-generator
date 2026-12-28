//! Rooms tab of the Tools panel, and the preview of the room being dragged.

use super::map::to_screen;
use super::pack::pack_rooms;
use super::theme::{PLACE_BLOCKED, PLACE_FREE, PLACE_SIGN, SMALL, tokens};
use super::ui_icons::{self, ICON};
use super::widgets::{self as w, BORDER, Fold};
use crate::layout::Layout;
use crate::settings::{DEFAULT_BOSS_SIZES, DEFAULT_CORRIDOR_SIZES, DEFAULT_ROOM_SIZES};
use crate::settings_panel::{self, SizeFields};
use crate::text::{hud, rooms, settings as text};
use crate::view::View;
use crate::world::{Choice, Pick, Sizes};
use egui::{
    Align2, Color32, Context, CursorIcon, FontId, Frame, Id, LayerId, Margin, Order, Painter, Rect,
    Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};

/// Room being placed, snapped to the cell grid. `free` is false if it overlaps a room.
pub struct Ghost {
    pub x: i32,
    pub y: i32,
    pub choice: Choice,
    pub free: bool,
}

/// One room size, as a small room with its size in the middle.
fn draw_tile(painter: &Painter, rect: Rect, choice: Choice, colors: (Color32, Color32, Color32)) {
    let (fill, border, text) = colors;
    painter.rect(
        rect,
        0.0,
        fill,
        Stroke::new(BORDER, border),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        format!("{}x{}", choice.w, choice.h),
        FontId::proportional(SMALL),
        text,
    );
}

/// Tiles of one open section. Returns the one whose drag started, with its size.
fn draw_tiles(
    ui: &mut Ui,
    pick: Pick,
    list: &[(u32, u32)],
    layout: &Layout,
) -> Option<(Choice, Vec2)> {
    let t = w::colors(ui);
    let width = ui.available_width().max(1.0);
    let (tiles, bottom) = pack_rooms(list, pick, layout, width);
    let (area, _) = ui.allocate_exact_size(vec2(width, bottom), Sense::hover());
    let mut started = None;
    for (i, (choice, rect)) in tiles.into_iter().enumerate() {
        let rect = rect.translate(area.min.to_vec2());
        let response = ui
            .interact(rect, ui.scope_id().with(("tile", i)), Sense::drag())
            .on_hover_cursor(CursorIcon::Grab);
        response.widget_info(|| {
            let name = format!("{}x{}", choice.w, choice.h);
            WidgetInfo::labeled(Role::Button, true, name)
        });
        let colors = if response.dragged() {
            (t.accent, t.accent, t.map)
        } else if response.hovered() || response.has_focus() {
            (t.raised, t.accent, t.text)
        } else {
            (t.raised, t.muted, t.text)
        };
        draw_tile(ui.painter(), rect, choice, colors);
        if response.drag_started() {
            started = Some((choice, rect.size()));
        }
    }
    started
}

/// Draws the room sizes and their fields. Returns the size whose drag started, with its
/// size in the list, and whether any size list was edited.
pub fn draw_room_list(
    ui: &mut Ui,
    sizes: &Sizes,
    layout: &Layout,
    (room_fields, boss_fields, corridor_fields): (
        &mut SizeFields,
        &mut SizeFields,
        &mut SizeFields,
    ),
) -> (Option<(Choice, Vec2)>, bool) {
    let sections = [
        (
            rooms::ROOMS,
            Pick::Room,
            &sizes.rooms,
            room_fields,
            DEFAULT_ROOM_SIZES,
        ),
        (
            rooms::BOSS_ROOMS,
            Pick::Boss,
            &sizes.boss,
            boss_fields,
            DEFAULT_BOSS_SIZES,
        ),
        (
            rooms::CORRIDORS,
            Pick::Corridor,
            &sizes.corridor,
            corridor_fields,
            DEFAULT_CORRIDOR_SIZES,
        ),
    ];
    let mut drag = None;
    let mut changed = false;
    for (i, (title, pick, list, fields, defaults)) in sections.into_iter().enumerate() {
        if i > 0 {
            w::rule(ui);
        }
        let id = Id::unique(("room-section", i));
        let fold = Fold {
            label: title,
            pixel: true,
            note: &hud::count(list.len(), "size"),
            lead: 0.0,
            default_open: i == 0,
        }
        .show(ui, id);
        if !fold.open {
            continue;
        }
        ui.push_id(i, |ui| {
            Frame::NONE
                .inner_margin(Margin {
                    left: 8,
                    right: 6,
                    top: 0,
                    bottom: 12,
                })
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.horizontal(|ui| {
                        let (icon, _) = ui.allocate_exact_size(Vec2::splat(ICON), Sense::hover());
                        let muted = w::colors(ui).muted;
                        ui_icons::DRAG.paint(ui.painter(), icon.center(), ICON, muted);
                        w::hint(ui, text::DRAG_ROOM);
                    });
                    if let Some(started) = draw_tiles(ui, pick, list, layout) {
                        drag = Some(started);
                    }
                    ui.add_space(4.0);
                    changed |= settings_panel::size_list(ui, fields, defaults);
                });
        });
    }
    w::rule(ui);
    (drag, changed)
}

/// Dragged room while the cursor is off the map, above the panels.
/// `size` is the size of that entry in the list.
pub fn draw_drag_outline(ctx: &Context, choice: Choice, size: Vec2) {
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let t = tokens(ctx.global_style().visuals.dark_mode);
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("room-drag")));
    let rect = Rect::from_center_size(pos, size);
    draw_tile(&painter, rect, choice, (t.raised, t.accent, t.text));
}

/// Rooms being placed or moved, in the map camera. A solid outline and a check mean they
/// fit, dashes and a cross mean they do not, so color is not the only sign.
pub fn draw_ghosts(painter: &Painter, ghosts: &[Ghost], layout: &Layout, view: &View, map: Rect) {
    for g in ghosts {
        let world = Rect::from_min_size(
            pos2(g.x as f32 * layout.cw, g.y as f32 * layout.ch),
            vec2(g.choice.w as f32 * layout.cw, g.choice.h as f32 * layout.ch),
        );
        let rect = to_screen(view, map, world);
        if !rect.intersects(map) {
            continue;
        }
        let icon = if g.free {
            painter.rect(
                rect,
                0.0,
                PLACE_FREE,
                Stroke::new(BORDER, PLACE_SIGN),
                StrokeKind::Inside,
            );
            &ui_icons::CHECK
        } else {
            painter.rect_filled(rect, 0.0, PLACE_BLOCKED);
            w::dashed_rect(painter, rect, BORDER, PLACE_SIGN);
            &ui_icons::CLOSE
        };
        let side = ICON.min(rect.width().min(rect.height()) - 2.0 * BORDER);
        if ghosts.len() == 1 && side >= 8.0 {
            icon.paint(painter, rect.center(), side, PLACE_SIGN);
        }
    }
}
