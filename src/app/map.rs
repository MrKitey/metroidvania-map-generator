//! Map panel: camera, pointer for this frame, the palette and the draw call.

use super::interact::Pointer;
use super::{App, History};
use crate::layout::Layout;
use crate::render::{self, Frame, Palette};
use egui::{PointerButton, Pos2, Sense};

impl App {
    pub(super) fn draw_map_panel(&mut self, ui: &mut egui::Ui, now: f64) {
        let ctx = ui.ctx().clone();
        let (response, _) = ui.allocate_painter(ui.available_size(), Sense::hover());
        let map_rect = response.rect;
        let layout = Layout::new(self.settings.viewport());
        let palette = Palette {
            biomes: &self.biomes,
            special: &self.special,
            paint: self.interact.paint_biome,
            keys_off: self.settings.open,
        };
        let free = palette.free_area(&ctx, map_rect, self.palette_open);
        if self.fit {
            let bounds = self.layers.visible_bounds().unwrap_or((0, 0, 1, 1));
            self.view.fit_bounds(bounds, &layout, map_rect, free);
            self.fit = false;
        }
        let picked = palette.show(&ctx, map_rect, &mut self.palette_open, &mut self.icons);
        if let Some(biome) = picked.paint {
            self.interact.set_paint_biome(biome);
        }
        if let Some(icon) = picked.drag {
            self.interact.start_icon_drag(icon);
        }

        let on_map = response.contains_pointer();
        let pointer_pos = ctx.input(|i| i.pointer.hover_pos()).unwrap_or(Pos2::ZERO);
        if on_map {
            let wheel = ctx.input(|i| i.smooth_scroll_delta.y);
            if wheel != 0.0 {
                self.view.zoom_at(wheel, pointer_pos, map_rect);
            }
        }
        if ctx.input(|i| i.pointer.button_pressed(PointerButton::Middle)) && on_map {
            self.interact.panning = true;
        }
        if ctx.input(|i| !i.pointer.button_down(PointerButton::Middle)) {
            self.interact.panning = false;
        }
        if self.interact.panning {
            self.view.pan(ctx.input(|i| i.pointer.delta()));
        }

        let mut history = History {
            undo: &mut self.undo,
            seed: self.seed,
            cells: self.cells,
            biomes: &self.biomes,
            generated: &self.generated,
        };
        let mut pointer = Pointer {
            pos: pointer_pos,
            left: ctx.input(|i| i.pointer.button_pressed(PointerButton::Primary)),
            left_down: ctx.input(|i| i.pointer.button_down(PointerButton::Primary)),
            right: ctx.input(|i| i.pointer.button_pressed(PointerButton::Secondary)),
            on_map,
            consumed: false,
        };

        let labels = if self.layer_frames {
            render::layer_label_rects(&ctx, &self.layers, &layout, &self.view, map_rect)
        } else {
            Vec::new()
        };
        self.interact.begin_layer_drag(
            &mut pointer,
            &mut self.layers,
            &labels,
            &self.view,
            &layout,
            map_rect,
        );

        let ghost = self.interact.update_placing(
            &mut self.layers,
            &self.view,
            &mut pointer,
            &layout,
            map_rect,
            &mut history,
        );
        if ghost.is_none()
            && let Some(choice) = self.interact.placing
        {
            render::draw_drag_outline(&ctx, choice, self.interact.placing_size);
        }

        // Cell under the cursor: hover target, and where dragged rooms are anchored.
        let cell = layout.cell_at(self.view.screen_to_world(pointer.pos, map_rect));
        let hovers = pointer.on_map && !pointer.consumed && self.interact.placing.is_none();
        let room_under = |layers: &crate::layer::LayerStack| {
            hovers.then(|| layers.room_at(cell.0, cell.1)).flatten()
        };
        let mut hovered = room_under(&self.layers);
        // A text field typing a letter or Backspace must not edit the room under the cursor.
        let blocked = self.settings.open
            || self.session.renaming
            || self.dialog.is_some()
            || ctx.text_edit_focused();
        if let Some(hit) = hovered {
            self.interact
                .room_shortcuts(&ctx, &mut self.layers, blocked, hit, &mut history);
        }
        if self
            .interact
            .delete_shortcut(&ctx, &mut self.layers, blocked, hovered, &mut history)
            > 0
        {
            hovered = room_under(&self.layers);
        }
        self.interact
            .update_biome_paint(&pointer, hovered, &mut self.layers, &mut history);
        self.interact
            .update_selection(&pointer, &self.view, &self.layers, &layout, map_rect);
        let mut ghosts =
            self.interact
                .update_layer_moving(&pointer, &mut self.layers, cell, &mut history);
        if ghosts.is_empty() {
            ghosts = self.interact.update_moving(
                &pointer,
                hovered,
                &mut self.layers,
                cell,
                &mut history,
            );
        }
        let placing = ghost.is_some();
        ghosts.extend(ghost);
        self.interact
            .update_icon_drag(&pointer, &mut self.layers, hovered, &mut history);
        self.interact
            .update_cursor(&ctx, &pointer, &ghosts, hovered);

        let frame = Frame {
            layout: &layout,
            view: &self.view,
            map_rect,
            hovered,
            grid: self.grid,
            layer_frames: self.layer_frames,
            labels: &labels,
            ghosts: &ghosts,
            placing,
            selected: self.interact.selected(),
            select_rect: self.interact.select_rect(pointer.pos),
            dragged_icon: self.interact.icon_drag.as_deref(),
            paint_biome: self.interact.paint_biome,
            special: &self.special,
            dark: self.dark,
        };
        render::draw_layers(ui, &self.layers, &self.biomes, &frame, &mut self.icons);
        self.draw_banners(&ctx, free);
        self.draw_notices(&ctx, map_rect, now);
    }
}
