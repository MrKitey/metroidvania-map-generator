//! Drawing of the whole frame: the map, then the screen overlays.

mod hud;
mod map;
mod pack;
mod palette;
mod picker;
mod theme;
pub mod ui_icons;
pub mod widgets;

pub use hud::{COPIED_TIME, draw_help};
pub use map::{
    MapView, door_rect, draw_grid, draw_layer_group, draw_map_opacity, layer_label_rects,
    line_thickness, room_icons, room_rect,
};
pub use palette::Palette;
pub use picker::{Ghost, draw_drag_outline, draw_room_list};
pub use theme::{
    BODY, LABEL, SCRIM, SMALL, apply_theme, door_color, install_fonts, pixel_font, room_style,
    tokens,
};

use crate::biome::Biome;
use crate::icon_lib::IconDef;
use crate::icons::Icons;
use crate::layer::LayerStack;
use crate::layout::Layout;
use crate::view::View;
use egui::{Color32, FontId, Rect, Stroke, StrokeKind, Ui};

pub fn text_width(ctx: &egui::Context, text: &str, font: FontId) -> f32 {
    ctx.fonts_mut(|f| {
        f.layout_no_wrap(text.to_owned(), font, Color32::WHITE)
            .size()
            .x
    })
}

/// Everything about the current frame that the renderer needs besides the world.
pub struct Frame<'a> {
    pub layout: &'a Layout,
    pub view: &'a View,
    pub map_rect: Rect,
    /// Layer and room under the cursor.
    pub hovered: Option<(usize, usize)>,
    pub grid: bool,
    /// Layer group fill and border.
    pub layer_frames: bool,
    /// Layer names to draw, with their place on screen.
    pub labels: &'a [(usize, Rect)],
    /// Rooms being placed or dragged, drawn together as free or blocked.
    pub ghosts: &'a [Ghost],
    /// True while a new room is placed, false while rooms are moved.
    pub placing: bool,
    /// Rooms highlighted by the selection rectangle.
    pub selected: &'a [usize],
    /// Selection rectangle, in screen points, while the button is held.
    pub select_rect: Option<Rect>,
    /// Icon id being dragged from the palette, if any.
    pub dragged_icon: Option<&'a str>,
    /// Biome currently used for paint mode, if any.
    pub paint_biome: Option<usize>,
    /// Special-room library used for colors and the drag preview.
    pub special: &'a [IconDef],
    /// Dark map canvas when true.
    pub dark: bool,
}

/// World area shown by the camera, with one unit of margin so nothing pops at the edges.
fn visible_area(view: &View, map: Rect) -> Rect {
    let a = view.screen_to_world(map.min, map);
    let b = view.screen_to_world(map.max, map);
    Rect::from_min_max(a.to_pos2(), b.to_pos2()).expand(1.0)
}

/// Draws every visible layer, then what follows the cursor.
pub fn draw_layers(
    ui: &mut Ui,
    layers: &LayerStack,
    biomes: &[Biome],
    f: &Frame,
    icons: &mut Icons,
) {
    let t = tokens(f.dark);
    let ctx = ui.ctx().clone();
    let painter = ui.painter().with_clip_rect(f.map_rect);
    painter.rect_filled(f.map_rect, 0.0, t.map);
    let area = visible_area(f.view, f.map_rect);
    if f.grid {
        draw_grid(&painter, f.layout, f.view, f.map_rect, area, f.dark);
    }
    let active = layers.active();
    // The brush only paints an unlocked active layer.
    let painted = f
        .paint_biome
        .zip(f.hovered)
        .filter(|&(_, (layer, _))| layer == active && !layers.is_active_locked());
    for (i, layer) in layers.layers().iter().enumerate() {
        if !layer.visible {
            continue;
        }
        if f.layer_frames {
            draw_layer_group(&painter, layer, i == active, f.layout, f.view, f.map_rect);
        }
        let view = MapView {
            view: f.view,
            map: f.map_rect,
            scale: f.view.scale,
            visible: Some(area),
            hovered: f
                .hovered
                .filter(|&(li, _)| li == i && painted.is_none())
                .map(|(_, ri)| ri),
            selected: if i == active { f.selected } else { &[] },
            selected_border: t.text,
            opacity: layer.opacity,
        };
        draw_map_opacity(
            &painter,
            &layer.world,
            biomes,
            f.special,
            f.layout,
            &view,
            icons,
        );
    }
    map::draw_layer_labels(&painter, layers, f.labels);
    picker::draw_ghosts(&painter, f.ghosts, f.layout, f.view, f.map_rect);
    if let Some(rect) = f.select_rect {
        painter.rect_filled(rect, 0.0, t.text.gamma_multiply(0.12));
        widgets::dashed_rect(&painter, rect, 1.0, t.text);
        hud::draw_selection_label(&ctx, f.selected.len());
    }

    if let Some(icon) = f.dragged_icon {
        palette::draw_dragged_icon(&ctx, icon, f.special, icons);
    } else if !f.ghosts.is_empty() {
        hud::draw_ghost_label(&ctx, f.ghosts, f.placing, f.layout);
    } else if let Some((biome, (li, ri))) = painted {
        let room = &layers.layers()[li].world.rooms[ri];
        let world = room_rect(room, f.layout);
        let rect = map::to_screen(f.view, f.map_rect, world);
        painter.rect(
            rect,
            0.0,
            biomes[biome].fill,
            Stroke::new(widgets::BORDER, t.accent),
            StrokeKind::Inside,
        );
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0, Color32::BLACK),
            StrokeKind::Outside,
        );
        let same = room.biome == biome;
        hud::draw_paint_label(&ctx, &biomes[room.biome], &biomes[biome], same);
    } else if let Some((li, ri)) = f.hovered
        && f.select_rect.is_none()
    {
        let room = &layers.layers()[li].world.rooms[ri];
        hud::draw_tooltip(&ctx, room, biomes, f.special, f.layout);
    }
}
