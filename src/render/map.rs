//! Drawing of rooms, doors and icons, in world units converted to the map camera.

use super::theme::{LABEL, door_color, pixel_font, room_style};
use super::ui_icons::{self, ICON};
use crate::biome::Biome;
use crate::icon_lib::{self, IconDef};
use crate::icons::{self, Icons};
use crate::layer::{Layer, LayerStack};
use crate::layout::Layout;
use crate::settings;
use crate::view::View;
use crate::world::{Door, Room, World};
use egui::{Align2, Color32, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2, pos2, vec2};

/// Smallest icon, in points.
const MIN_ICON_PX: f32 = 12.0;
/// Size of two icons side by side, as a share of one.
const PAIR_SHARE: f32 = 0.6;

/// How the map is drawn.
pub struct MapView<'a> {
    pub view: &'a View,
    pub map: Rect,
    /// Points per world unit. Icons are rasterized at their drawn size, and a thick
    /// border is one pixel thicker than the others, at any zoom.
    pub scale: f32,
    /// World area on screen. Rooms and doors outside it are skipped. None draws all.
    pub visible: Option<Rect>,
    pub hovered: Option<usize>,
    /// Rooms kept highlighted after a selection rectangle, sorted.
    pub selected: &'a [usize],
    pub selected_border: Color32,
    /// Layer opacity multiplier, 0..=1.
    pub opacity: f32,
}

/// Border and door thickness, in world units.
pub fn line_thickness(layout: &Layout) -> f32 {
    layout.cw.min(layout.ch) * 0.12
}

/// Room rectangle, in world units.
pub fn room_rect(r: &Room, layout: &Layout) -> Rect {
    Rect::from_min_size(
        pos2(r.x as f32 * layout.cw, r.y as f32 * layout.ch),
        vec2(r.w as f32 * layout.cw, r.h as f32 * layout.ch),
    )
}

/// Door rectangle, in world units. It is drawn over the room borders to open a gap.
pub fn door_rect(d: &Door, layout: &Layout) -> Rect {
    let Layout { cw, ch, .. } = *layout;
    let t = line_thickness(layout);
    let (x, y) = (d.x as f32 * cw, d.y as f32 * ch);
    if d.vertical {
        Rect::from_min_size(pos2(x - t, y + ch * 0.3), vec2(2.0 * t, ch * 0.4))
    } else {
        Rect::from_min_size(pos2(x + cw * 0.3, y - t), vec2(cw * 0.4, 2.0 * t))
    }
}

/// Side of an icon in points, at `scale` points per world unit.
/// `icon_size` is `MIN_ICON_SIZE..=MAX_ICON_SIZE`; cell share is `icon_size / 10`.
pub fn icon_side_px(layout: &Layout, scale: f32, icon_size: u32) -> f32 {
    let share = settings::icon_share(icon_size);
    (layout.cw.min(layout.ch) * share * scale).max(MIN_ICON_PX)
}

/// Icons of a room, left to right, as (id, top-left corner, side) in world units.
/// A room with a kind icon and a marker shows both, side by side, smaller.
/// Each id uses its own size from `special`.
pub fn room_icons<'a>(
    r: &'a Room,
    layout: &Layout,
    special: &[IconDef],
    scale: f32,
) -> impl Iterator<Item = (&'a str, Vec2, f32)> {
    // A room has at most two icons, so no allocation is needed.
    let mut ids = [""; 2];
    let mut count = 0;
    for id in icons::room_icon_ids(r) {
        ids[count] = id;
        count += 1;
    }
    let share = if count > 1 { PAIR_SHARE } else { 1.0 };
    let sides = ids.map(|id| {
        let size = icon_lib::size_of(special, id);
        icon_side_px(layout, scale, size) / scale * share
    });
    let total: f32 = sides[..count].iter().sum();
    let c = vec2(
        (r.x as f32 + r.w as f32 / 2.0) * layout.cw,
        (r.y as f32 + r.h as f32 / 2.0) * layout.ch,
    );
    let mut x = c.x - total / 2.0;
    ids.into_iter().zip(sides).take(count).map(move |(id, s)| {
        let corner = vec2(x, c.y - s / 2.0);
        x += s;
        (id, corner, s)
    })
}

/// Grid line color, transparent white.
fn grid_color(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgba_unmultiplied(255, 255, 255, 20)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 25)
    }
}
/// Smallest cell on screen, in points. Below it the grid is too dense and is skipped.
const MIN_GRID_CELL_PX: f32 = 6.0;

pub(super) fn to_screen(view: &View, map: Rect, world: Rect) -> Rect {
    Rect::from_min_max(
        view.world_to_screen(world.min.to_vec2(), map),
        view.world_to_screen(world.max.to_vec2(), map),
    )
}

/// Draws one line per cell edge over `area`, one pixel thick. Meant to be drawn
/// before the map so the rooms cover it.
pub fn draw_grid(
    painter: &Painter,
    layout: &Layout,
    view: &View,
    map: Rect,
    area: Rect,
    dark: bool,
) {
    if layout.cw.min(layout.ch) * view.scale < MIN_GRID_CELL_PX {
        return;
    }
    let stroke = Stroke::new(1.0, grid_color(dark));
    let first_x = (area.min.x / layout.cw).floor() as i32;
    let last_x = (area.max.x / layout.cw).ceil() as i32;
    for i in first_x..=last_x {
        let x = i as f32 * layout.cw;
        let a = view.world_to_screen(vec2(x, area.min.y), map);
        let b = view.world_to_screen(vec2(x, area.max.y), map);
        painter.line_segment([a, b], stroke);
    }
    let first_y = (area.min.y / layout.ch).floor() as i32;
    let last_y = (area.max.y / layout.ch).ceil() as i32;
    for j in first_y..=last_y {
        let y = j as f32 * layout.ch;
        let a = view.world_to_screen(vec2(area.min.x, y), map);
        let b = view.world_to_screen(vec2(area.max.x, y), map);
        painter.line_segment([a, b], stroke);
    }
}

/// Multiplies RGB alpha by `opacity` (0..=1).
fn with_opacity(c: Color32, opacity: f32) -> Color32 {
    let a = (c.a() as f32 * opacity).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

/// Draws rooms, doors and icons with a layer opacity multiplier.
pub fn draw_map_opacity(
    painter: &Painter,
    world: &World,
    biomes: &[Biome],
    special: &[IconDef],
    layout: &Layout,
    map_view: &MapView,
    icons: &mut Icons,
) {
    let (view, map, scale) = (map_view.view, map_view.map, map_view.scale);
    let opacity = map_view.opacity;
    let t = line_thickness(layout) * scale;
    let shown = |rect: Rect| map_view.visible.is_none_or(|v| v.intersects(rect));
    let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));

    for (i, r) in world.rooms.iter().enumerate() {
        let world_rect = room_rect(r, layout);
        if !shown(world_rect) {
            continue;
        }
        let rect = to_screen(view, map, world_rect);
        let (fill, border, thick) = room_style(r, biomes, special);
        let thickness = if thick { t + 1.0 } else { t };
        painter.rect_filled(rect, 0.0, with_opacity(fill, opacity));
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(thickness, with_opacity(border, opacity)),
            StrokeKind::Middle,
        );
        if map_view.selected.binary_search(&i).is_ok() {
            painter.rect_filled(
                rect,
                0.0,
                with_opacity(Color32::from_rgba_unmultiplied(255, 255, 255, 70), opacity),
            );
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(1.0, map_view.selected_border),
                StrokeKind::Inside,
            );
        }
        if map_view.hovered == Some(i) {
            painter.rect_filled(
                rect,
                0.0,
                with_opacity(Color32::from_rgba_unmultiplied(255, 255, 255, 38), opacity),
            );
        }
    }

    // Doors are drawn over the borders to open a gap in them. A door inside a biome
    // takes the room color so it blends in, a door between biomes stands out.
    for d in &world.doors {
        let world_rect = door_rect(d, layout);
        if shown(world_rect) {
            painter.rect_filled(
                to_screen(view, map, world_rect),
                0.0,
                with_opacity(door_color(world, biomes, special, d), opacity),
            );
        }
    }

    // Icons are rasterized at their size in pixels, so they stay sharp at any zoom.
    let ppp = painter.ctx().pixels_per_point();
    let tint = with_opacity(Color32::WHITE, opacity);
    for r in &world.rooms {
        if !shown(room_rect(r, layout)) {
            continue;
        }
        for (id, corner, s) in room_icons(r, layout, special, scale) {
            let dest = Rect::from_min_size(view.world_to_screen(corner, map), vec2(s, s) * scale);
            let px = (s * scale * ppp).ceil() as u32;
            if let Some(tex) = icons.get(painter.ctx(), id, px) {
                painter.image(tex.id(), dest, uv, tint);
            }
        }
    }
}

const LABEL_PAD: f32 = 8.0;
const LABEL_H: f32 = 20.0;
/// Padding around layer group bounds, in cells.
const GROUP_PAD: f32 = 0.35;

/// Screen rect of the frame around the rooms of a layer. None for an empty layer.
fn group_rect(layer: &Layer, layout: &Layout, view: &View, map: Rect) -> Option<Rect> {
    let (x0, y0, x1, y1) = layer.world.bounds_opt()?;
    let world = Rect::from_min_max(
        pos2(
            (x0 as f32 - GROUP_PAD) * layout.cw,
            (y0 as f32 - GROUP_PAD) * layout.ch,
        ),
        pos2(
            (x1 as f32 + GROUP_PAD) * layout.cw,
            (y1 as f32 + GROUP_PAD) * layout.ch,
        ),
    );
    Some(to_screen(view, map, world))
}

/// Screen rect of the layer name label for each visible non-empty layer.
pub fn layer_label_rects(
    ctx: &egui::Context,
    layers: &LayerStack,
    layout: &Layout,
    view: &View,
    map: Rect,
) -> Vec<(usize, Rect)> {
    let mut out = Vec::new();
    for (i, layer) in layers.layers().iter().enumerate() {
        if !layer.visible {
            continue;
        }
        let Some(group) = group_rect(layer, layout, view, map) else {
            continue;
        };
        let lock = if layer.locked { ICON + LABEL_PAD } else { 0.0 };
        let w = super::text_width(ctx, &layer.name, pixel_font(LABEL)) + LABEL_PAD * 2.0 + lock;
        let min = pos2(group.min.x - FRAME_ACTIVE, group.min.y - LABEL_H / 2.0);
        out.push((
            i,
            Rect::from_min_size(min.round(), vec2(w.round(), LABEL_H)),
        ));
    }
    out
}

const FRAME: f32 = 1.5;
const FRAME_ACTIVE: f32 = 2.5;

/// Draws the frame around the rooms of one layer.
pub fn draw_layer_group(
    painter: &Painter,
    layer: &Layer,
    active: bool,
    layout: &Layout,
    view: &View,
    map: Rect,
) {
    let Some(group) = group_rect(layer, layout, view, map) else {
        return;
    };
    painter.rect_filled(group, 0.0, layer.group_fill());
    let width = if active { FRAME_ACTIVE } else { FRAME };
    painter.rect_stroke(
        group,
        0.0,
        Stroke::new(width, layer.group_stroke()),
        StrokeKind::Outside,
    );
}

/// Draws the layer names over the frames. `labels` come from `layer_label_rects`.
pub fn draw_layer_labels(painter: &Painter, layers: &LayerStack, labels: &[(usize, Rect)]) {
    for &(i, rect) in labels {
        let layer = &layers.layers()[i];
        let fill = layer.color32();
        painter.rect_filled(rect, 0.0, fill);
        // Black or white, whichever reads best over the layer color.
        let ink = if fill.intensity() > 0.4 {
            Color32::BLACK
        } else {
            Color32::WHITE
        };
        let mut left = rect.left_center() + vec2(LABEL_PAD, 0.0);
        if layer.locked {
            ui_icons::LOCK.paint(painter, left + vec2(ICON / 2.0, 0.0), ICON, ink);
            left.x += ICON + LABEL_PAD;
        }
        painter.text(
            left,
            Align2::LEFT_CENTER,
            &layer.name,
            pixel_font(LABEL),
            ink,
        );
    }
}
