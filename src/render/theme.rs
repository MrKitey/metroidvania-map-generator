//! Colors and sizes shared by the drawing code, and the color of each room.

use crate::biome::Biome;
use crate::icon_lib::{self, IconDef};
use crate::icons::{fallback_colors, room_icon_ids};
use crate::world::{Door, Room, RoomKind, World};
use egui::style::{HandleShape, ScrollFadeStyle, ScrollStyle};
use egui::{
    Color32, Context, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, FontId,
    Shadow, Stroke, TextStyle, vec2,
};
use std::sync::Arc;

pub const CORRIDOR_BORDER: Color32 = Color32::from_rgb(150, 150, 150);
/// Color of doors between two different biomes.
pub const TRANSITION_DOOR: Color32 = Color32::from_rgb(240, 230, 180);

/// Room preview over free cells, and over taken cells.
pub const PLACE_FREE: Color32 = Color32::from_rgb(0x0A, 0x64, 0x0F);
pub const PLACE_BLOCKED: Color32 = Color32::from_rgb(0x8C, 0x14, 0x14);
/// Outline and icon over the two colors above, in both themes.
pub const PLACE_SIGN: Color32 = Color32::from_rgb(0xE6, 0xE8, 0xF0);
/// Darkens the app behind a dialog.
pub const SCRIM: Color32 = Color32::from_rgba_premultiplied(4, 5, 8, 178);

/// Interface colors of one theme, by role.
pub struct Tokens {
    /// Map canvas, text fields, and text over the accent.
    pub map: Color32,
    pub panel: Color32,
    /// Buttons, active blocks and messages.
    pub raised: Color32,
    /// Toggles that are on, and open buttons.
    pub pressed: Color32,
    pub border: Color32,
    /// Slider rails and disabled controls.
    pub line: Color32,
    /// Hints, labels and hovered borders.
    pub muted: Color32,
    pub text: Color32,
    pub accent: Color32,
    pub shadow: Color32,
}

const DARK: Tokens = Tokens {
    map: Color32::from_rgb(0x0F, 0x0F, 0x16),
    panel: Color32::from_rgb(0x17, 0x1A, 0x24),
    raised: Color32::from_rgb(0x25, 0x2A, 0x38),
    pressed: Color32::from_rgb(0x3D, 0x44, 0x59),
    border: Color32::from_rgb(0x3D, 0x44, 0x59),
    line: Color32::from_rgb(0x6B, 0x74, 0x90),
    muted: Color32::from_rgb(0xA3, 0xAA, 0xC0),
    text: Color32::from_rgb(0xE6, 0xE8, 0xF0),
    accent: Color32::from_rgb(0xF0, 0xE6, 0xB4),
    shadow: Color32::from_rgb(0x06, 0x07, 0x0B),
};

const LIGHT: Tokens = Tokens {
    map: Color32::from_rgb(0xEC, 0xEC, 0xF2),
    panel: Color32::from_rgb(0xF8, 0xF8, 0xFC),
    raised: Color32::from_rgb(0xE0, 0xE2, 0xEC),
    pressed: Color32::from_rgb(0xE0, 0xE2, 0xEC),
    border: Color32::from_rgb(0xA9, 0xAF, 0xC2),
    line: Color32::from_rgb(0x7C, 0x84, 0x9C),
    muted: Color32::from_rgb(0x4A, 0x52, 0x69),
    text: Color32::from_rgb(0x17, 0x1A, 0x24),
    accent: Color32::from_rgb(0x5E, 0x4A, 0x12),
    shadow: Color32::from_rgb(0x89, 0x90, 0xA8),
};

pub fn tokens(dark: bool) -> &'static Tokens {
    if dark { &DARK } else { &LIGHT }
}

/// Title of a panel or a dialog.
pub const TITLE: f32 = 28.0;
/// Buttons, tabs and section titles, in the pixel font.
pub const LABEL: f32 = 20.0;
/// Fields, numbers and names.
pub const BODY: f32 = 15.0;
/// Hints, units and the status bar.
pub const SMALL: f32 = 14.0;

const PIXEL: &str = "pixel";

/// Pixel font of the titles, tabs and buttons.
pub fn pixel_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(PIXEL.into()))
}

/// Registers the two embedded fonts. The egui fonts stay as a fallback for other scripts.
pub fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    for (name, bytes) in [
        (
            "atkinson",
            include_bytes!("../../assets/fonts/AtkinsonHyperlegible-Regular.ttf").as_slice(),
        ),
        (
            "jersey",
            include_bytes!("../../assets/fonts/Jersey10-Regular.ttf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    let text = fonts.families.entry(FontFamily::Proportional).or_default();
    text.insert(0, "atkinson".to_owned());
    let mut pixel = text.clone();
    pixel.insert(0, "jersey".to_owned());
    fonts.families.insert(FontFamily::Name(PIXEL.into()), pixel);
    ctx.set_fonts(fonts);
}

/// Hard shadow, without blur.
pub fn hard_shadow(offset: i8, color: Color32) -> Shadow {
    Shadow {
        offset: [offset, offset],
        blur: 0,
        spread: 0,
        color,
    }
}

/// Style of the egui widgets, so fields, popups and scroll bars match the custom ones.
pub fn apply_theme(ctx: &Context, dark: bool) {
    let t = tokens(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = t.panel;
    visuals.window_fill = t.panel;
    visuals.window_stroke = Stroke::new(2.0, t.muted);
    visuals.window_corner_radius = CornerRadius::ZERO;
    visuals.menu_corner_radius = CornerRadius::ZERO;
    visuals.window_shadow = hard_shadow(8, t.shadow);
    visuals.popup_shadow = hard_shadow(4, t.shadow);
    visuals.extreme_bg_color = t.map;
    visuals.faint_bg_color = t.raised;
    visuals.weak_text_color = Some(t.muted);
    visuals.warn_fg_color = t.accent;
    visuals.error_fg_color = t.accent;
    visuals.selection.bg_fill = t.line;
    visuals.selection.stroke = Stroke::new(2.0, t.accent);
    visuals.handle_shape = HandleShape::Rect { aspect_ratio: 0.5 };
    visuals.interact_cursor = Some(CursorIcon::PointingHand);
    let widgets = &mut visuals.widgets;
    for (style, fill, weak, stroke, text) in [
        (
            &mut widgets.noninteractive,
            t.panel,
            t.panel,
            t.border,
            t.text,
        ),
        (&mut widgets.inactive, t.muted, t.raised, t.border, t.text),
        (&mut widgets.hovered, t.text, t.raised, t.muted, t.text),
        (&mut widgets.active, t.accent, t.pressed, t.accent, t.text),
        (&mut widgets.open, t.pressed, t.pressed, t.accent, t.accent),
    ] {
        style.bg_fill = fill;
        style.weak_bg_fill = weak;
        style.bg_stroke = Stroke::new(2.0, stroke);
        style.fg_stroke = Stroke::new(2.0, text);
        style.corner_radius = CornerRadius::ZERO;
        style.expansion = 0.0;
    }
    ctx.set_visuals(visuals);
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = vec2(8.0, 4.0);
        style.spacing.interact_size.y = 28.0;
        style.spacing.scroll = ScrollStyle {
            bar_width: 4.0,
            bar_inner_margin: 4.0,
            bar_outer_margin: 4.0,
            fade: ScrollFadeStyle {
                strength: 0.0,
                ..Default::default()
            },
            ..ScrollStyle::solid()
        };
        style.text_styles = [
            (TextStyle::Heading, pixel_font(TITLE)),
            (TextStyle::Button, FontId::proportional(BODY)),
            (TextStyle::Body, FontId::proportional(BODY)),
            (TextStyle::Small, FontId::proportional(SMALL)),
            (TextStyle::Monospace, FontId::monospace(SMALL)),
        ]
        .into();
    });
}

fn darker(c: Color32) -> Color32 {
    Color32::from_rgb(
        (c.r() as f32 * 0.6) as u8,
        (c.g() as f32 * 0.6) as u8,
        (c.b() as f32 * 0.6) as u8,
    )
}

/// Fill and border of the first icon of a room, from the library or the fallbacks.
fn special_colors(r: &Room, icons: &[IconDef]) -> Option<(Color32, Color32)> {
    let id = room_icon_ids(r).next()?;
    if let Some(def) = icon_lib::find(icons, id) {
        return Some((def.fill, def.border));
    }
    fallback_colors(id)
}

/// Fill, border and whether the border is thicker than usual, in one icon lookup.
/// Rooms with a marker or a special kind stand out. Corridors use a darker fill.
pub fn room_style(r: &Room, biomes: &[Biome], icons: &[IconDef]) -> (Color32, Color32, bool) {
    if let Some((fill, border)) = special_colors(r, icons) {
        return (fill, border, true);
    }
    let biome = &biomes[r.biome];
    match r.kind {
        RoomKind::Normal => (biome.fill, biome.border(), false),
        RoomKind::Corridor => (darker(biome.fill), CORRIDOR_BORDER, false),
        RoomKind::Secret | RoomKind::Portal => (biome.fill, biome.border(), true),
    }
}

/// Biome color for a room. Corridors use a darker shade.
pub fn room_fill(r: &Room, biomes: &[Biome], icons: &[IconDef]) -> Color32 {
    room_style(r, biomes, icons).0
}

/// Color of a door. A door inside a biome takes the room color so it blends in,
/// a door between biomes stands out.
pub fn door_color(world: &World, biomes: &[Biome], icons: &[IconDef], d: &Door) -> Color32 {
    let (a, b) = (&world.rooms[d.a], &world.rooms[d.b]);
    if a.biome == b.biome {
        room_fill(b, biomes, icons)
    } else {
        TRANSITION_DOOR
    }
}
