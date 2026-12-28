//! Pixel icons of the interface, drawn on a 16x16 grid in one color.

use crate::icons::{UI_ICON_PX, texture_from_svg};
use egui::{Color32, Id, Painter, Pos2, Rect, TextureHandle, Vec2, pos2};

/// Side of an icon in points.
pub const ICON: f32 = 16.0;

pub struct UiIcon {
    name: &'static str,
    svg: &'static str,
}

macro_rules! ui_icons {
    ($($id:ident = $file:literal),* $(,)?) => {
        $(pub static $id: UiIcon = UiIcon {
            name: $file,
            svg: include_str!(concat!("../../assets/ui/", $file, ".svg")),
        };)*
    };
}

ui_icons! {
    BRUSH = "brush",
    CARET = "caret",
    CENTER = "center",
    CHECK = "check",
    CLOSE = "close",
    COPY = "copy",
    DICE = "dice",
    DOWN = "down",
    DRAG = "drag",
    EXPORT = "export",
    EYE = "eye",
    EYE_OFF = "eye-off",
    GEAR = "gear",
    GRIP = "grip",
    HELP = "help",
    LOAD = "load",
    LOCK = "lock",
    PLUS = "plus",
    RIGHT = "right",
    SAVE = "save",
    SUN = "sun",
    TRASH = "trash",
    UNDO = "undo",
    UNLOCK = "unlock",
    WARN = "warn",
}

impl UiIcon {
    /// Draws the icon centered on `center`. The texture is built on first use.
    pub fn paint(&self, painter: &Painter, center: Pos2, side: f32, color: Color32) {
        let ctx = painter.ctx();
        let id = Id::unique(("ui-icon", self.name));
        let texture = ctx
            .data(|d| d.get_temp::<TextureHandle>(id))
            .unwrap_or_else(|| {
                let svg = self.svg.replace("currentColor", "white");
                let texture = texture_from_svg(ctx, self.name, svg.as_bytes(), UI_ICON_PX)
                    .expect("embedded icon is valid SVG");
                ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
                texture
            });
        // Whole points keep the pixel grid sharp.
        let min = (center - Vec2::splat(side / 2.0)).round();
        painter.image(
            texture.id(),
            Rect::from_min_size(min, Vec2::splat(side)),
            Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
            color,
        );
    }
}
