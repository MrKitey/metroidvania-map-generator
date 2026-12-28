//! Camera control: pan, zoom and fit-to-map.

use crate::layout::{Layout, MARGIN};
use egui::{Pos2, Rect, Vec2, vec2};

/// Zoom factor applied per `POINTS_PER_STEP` of scroll.
const ZOOM_STEP: f32 = 1.1;
/// Scroll points that equal one 10% zoom step. Matches one mouse-wheel notch.
const POINTS_PER_STEP: f32 = 40.0;
/// Zoom limits, in screen points per world unit.
const MIN_SCALE: f32 = 2.0;
const MAX_SCALE: f32 = 200.0;
const START_SCALE: f32 = 20.0;

/// Pan and zoom state. `scale` is screen points per world unit.
pub struct View {
    /// World point shown at the center of the map area.
    center: Vec2,
    pub scale: f32,
}

impl View {
    pub fn new() -> View {
        View {
            center: Vec2::ZERO,
            scale: START_SCALE,
        }
    }

    /// Centers cell bounds `(x0, y0, x1, y1)` (max excluded) in `free`, the part of the
    /// map area that nothing covers.
    pub fn fit_bounds(
        &mut self,
        bounds: (i32, i32, i32, i32),
        layout: &Layout,
        map: Rect,
        free: Rect,
    ) {
        let (x0, y0, x1, y1) = bounds;
        let w = ((x1 - x0) as f32 * layout.cw).max(layout.cw);
        let h = ((y1 - y0) as f32 * layout.ch).max(layout.ch);
        let avail = (free.size() - vec2(2.0 * MARGIN, 2.0 * MARGIN)).max(Vec2::splat(1.0));
        self.scale = (avail.x / w).min(avail.y / h).clamp(MIN_SCALE, MAX_SCALE);
        let middle = vec2(
            x0 as f32 * layout.cw + w / 2.0,
            y0 as f32 * layout.ch + h / 2.0,
        );
        self.center = middle - (free.center() - map.center()) / self.scale;
    }

    /// Zoom in percent. 100 % is the scale of a new view.
    pub fn percent(&self) -> u32 {
        (self.scale / START_SCALE * 100.0).round() as u32
    }

    /// Moves the map by a screen-space drag.
    pub fn pan(&mut self, screen_delta: Vec2) {
        self.center -= screen_delta / self.scale;
    }

    /// Zooms around `cursor`, keeping that world point under it.
    /// `wheel` is the egui scroll delta in points. One mouse notch is about 40.
    pub fn zoom_at(&mut self, wheel: f32, cursor: Pos2, map: Rect) {
        let before = self.screen_to_world(cursor, map);
        let factor = ZOOM_STEP.powf(wheel / POINTS_PER_STEP);
        self.scale = (self.scale * factor).clamp(MIN_SCALE, MAX_SCALE);
        let after = self.screen_to_world(cursor, map);
        self.center += before - after;
    }

    /// Screen position of a world point, in the map area.
    pub fn world_to_screen(&self, world: Vec2, map: Rect) -> Pos2 {
        map.center() + (world - self.center) * self.scale
    }

    /// World point under a screen position, in the map area.
    pub fn screen_to_world(&self, screen: Pos2, map: Rect) -> Vec2 {
        self.center + (screen - map.center()) / self.scale
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    #[test]
    fn a_fitted_map_stays_in_the_free_area() {
        let layout = Layout::new((640, 360));
        let map = Rect::from_min_size(pos2(320.0, 52.0), vec2(960.0, 716.0));
        let free = map.with_min_x(532.0);
        let mut view = View::new();
        view.fit_bounds((-10, -4, 30, 20), &layout, map, free);
        let min = view.world_to_screen(vec2(-10.0 * layout.cw, -4.0), map);
        let max = view.world_to_screen(vec2(30.0 * layout.cw, 20.0), map);
        assert!(free.expand(0.1).contains_rect(Rect::from_min_max(min, max)));
        assert!((Rect::from_min_max(min, max).center() - free.center()).length() < 0.1);
    }
}
