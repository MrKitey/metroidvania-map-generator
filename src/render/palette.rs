//! Palette over the map: biomes to paint with, and room types to drag onto a room.

use super::text_width;
use super::theme::{BODY, LABEL, SMALL, Tokens, pixel_font, tokens};
use super::ui_icons::{self, ICON, UiIcon};
use super::widgets::{self as w, BADGE, ROW, SWATCH};
use crate::biome::Biome;
use crate::icon_lib::{self, IconDef};
use crate::icons::Icons;
use crate::text::{hud as t, icons as ids};
use egui::{
    Align2, Context, CursorIcon, FontId, Id, Order, Rect, Response, RichText, Role, ScrollArea,
    Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};

/// Free space between the palette and the left side of the map area.
const LEFT: f32 = 12.0;
/// Usual distance to the top of the map area. A tall palette starts at `TOP_MIN`.
const TOP: f32 = 92.0;
const TOP_MIN: f32 = 16.0;
const MIN_W: f32 = 192.0;
const MAX_W: f32 = 236.0;
const HEADER: f32 = 32.0;
const TITLE_ROW: f32 = 28.0;
const HINT_ROW: f32 = 22.0;
/// Two lines of small text.
const WARNING: f32 = 44.0;
const PAD: f32 = 8.0;
/// Everything but the rows: borders, header, titles, hints and the line between the lists.
const CHROME: f32 =
    2.0 * w::BORDER + HEADER + 2.0 * w::BORDER + 4.0 * PAD + 2.0 * (TITLE_ROW + HINT_ROW);

pub struct Palette<'a> {
    pub biomes: &'a [Biome],
    pub special: &'a [IconDef],
    /// Biome of the brush, if it is on.
    pub paint: Option<usize>,
    /// True while the room keys are disabled.
    pub keys_off: bool,
}

/// What the user did on the palette this frame.
#[derive(Default)]
pub struct PaletteAction {
    /// Biome row clicked.
    pub paint: Option<usize>,
    /// Icon id of the room type whose drag started.
    pub drag: Option<String>,
}

/// Key that sets a built-in room type on the hovered room.
fn key_of(id: &str) -> &'static str {
    match id {
        ids::BOSS => "B",
        ids::SAVE => "S",
        ids::SECRET => "H",
        ids::PORTAL => "P",
        _ => "",
    }
}

/// Rows shown by each list when `room` rows fit. A list that needs less leaves the rest
/// to the other one, otherwise the biomes get 60 %.
fn split_rows(biomes: usize, special: usize, room: usize) -> (usize, usize) {
    if biomes + special <= room {
        return (biomes, special);
    }
    let share = (room * 3 / 5).max(1);
    let shown = biomes.min(share.max(room.saturating_sub(special)));
    (shown, special.min(room.saturating_sub(shown).max(1)))
}

impl Palette<'_> {
    fn width(&self, ctx: &Context) -> f32 {
        let font = || FontId::proportional(BODY);
        let biomes = self
            .biomes
            .iter()
            .map(|b| SWATCH + text_width(ctx, &b.name, font()) + ICON);
        let special = self
            .special
            .iter()
            .map(|d| BADGE + text_width(ctx, &d.label, font()) + 10.0);
        let row = biomes.chain(special).fold(0.0, f32::max);
        (row + 48.0).round().clamp(MIN_W, MAX_W)
    }

    /// Map area left free by the palette, used to fit the map.
    pub fn free_area(&self, ctx: &Context, map: Rect, open: bool) -> Rect {
        let left = map.min.x + LEFT + self.width(ctx) + PAD;
        if open && left < map.center().x {
            map.with_min_x(left)
        } else {
            map
        }
    }

    pub fn show(
        &self,
        ctx: &Context,
        map: Rect,
        open: &mut bool,
        icons: &mut Icons,
    ) -> PaletteAction {
        let theme = tokens(ctx.global_style().visuals.dark_mode);
        let warning = if self.keys_off { WARNING } else { 0.0 };
        let room = ((map.height() - 2.0 * TOP_MIN - CHROME - warning) / ROW).max(2.0) as usize;
        let (biomes, special) = split_rows(self.biomes.len(), self.special.len(), room);
        let height = CHROME + warning + (biomes + special) as f32 * ROW;
        let top = TOP.min(map.height() - TOP_MIN - height).max(TOP_MIN);

        let mut action = PaletteAction::default();
        egui::Area::new(Id::unique("palette"))
            .order(Order::Middle)
            .fixed_pos(map.min + vec2(LEFT, if *open { top } else { TOP }))
            .constrain(false)
            .show(ctx, |ui| {
                w::block(theme.panel, theme.border, 4, theme).show(ui, |ui| {
                    ui.set_width(self.width(ctx) - 2.0 * w::BORDER);
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    header(ui, open);
                    if !*open {
                        return;
                    }
                    w::rule(ui);
                    ui.add_space(PAD);
                    let hint = if self.paint.is_some() {
                        t::PAINT_STOP_HINT
                    } else {
                        t::PAINT_HINT
                    };
                    let scrolls = biomes < self.biomes.len();
                    let count = scrolls.then_some(self.biomes.len());
                    list_title(ui, &ui_icons::BRUSH, t::PAINT_BIOME, hint, count);
                    rows(ui, "palette-biomes", biomes, |ui| {
                        for (i, biome) in self.biomes.iter().enumerate() {
                            if biome_row(ui, biome, self.paint == Some(i)).clicked() {
                                action.paint = Some(i);
                            }
                        }
                    });
                    ui.add_space(PAD);
                    let (line, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 2.0), Sense::hover());
                    ui.painter()
                        .rect_filled(line.shrink2(vec2(12.0, 0.0)), 0.0, theme.border);
                    ui.add_space(PAD);
                    let scrolls = special < self.special.len();
                    let count = scrolls.then_some(self.special.len());
                    list_title(ui, &ui_icons::DRAG, t::MARK_ROOM, t::MARK_HINT, count);
                    if self.keys_off {
                        keys_warning(ui, theme);
                    }
                    rows(ui, "palette-special", special, |ui| {
                        for def in self.special {
                            if type_row(ui, def, icons, self.keys_off).drag_started() {
                                action.drag = Some(def.id.clone());
                            }
                        }
                    });
                    ui.add_space(PAD);
                });
            });
        action
    }
}

fn header(ui: &mut Ui, open: &mut bool) {
    let theme = w::colors(ui);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), HEADER), Sense::click());
    let tip = if *open {
        t::PALETTE_FOLD
    } else {
        t::PALETTE_UNFOLD
    };
    response.widget_info(|| WidgetInfo::labeled(Role::DisclosureTriangle, true, tip));
    if response.clicked() {
        *open = !*open;
    }
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(rect, 0.0, theme.raised);
    }
    if response.has_focus() {
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(w::BORDER, theme.accent),
            StrokeKind::Inside,
        );
    }
    painter.text(
        pos2(rect.min.x + PAD, rect.center().y),
        Align2::LEFT_CENTER,
        t::PALETTE,
        pixel_font(LABEL),
        theme.text,
    );
    let arrow = if *open {
        &ui_icons::DOWN
    } else {
        &ui_icons::RIGHT
    };
    let center = pos2(rect.max.x - PAD - ICON / 2.0, rect.center().y);
    arrow.paint(painter, center, ICON, theme.text);
    response.on_hover_text(tip);
}

/// Title and hint of one list. The count is only given when the list scrolls.
fn list_title(ui: &mut Ui, icon: &UiIcon, title: &str, hint: &str, count: Option<usize>) {
    let theme = w::colors(ui);
    let size = vec2(ui.available_width(), TITLE_ROW + HINT_ROW);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    let left = rect.min.x + 12.0;
    let y = rect.min.y + TITLE_ROW / 2.0;
    icon.paint(painter, pos2(left + ICON / 2.0, y), ICON, theme.accent);
    let title_at = pos2(left + ICON + PAD, y);
    painter.text(
        title_at,
        Align2::LEFT_CENTER,
        title,
        pixel_font(LABEL),
        theme.accent,
    );
    if let Some(count) = count {
        painter.text(
            pos2(rect.max.x - 12.0, y),
            Align2::RIGHT_CENTER,
            count,
            FontId::proportional(SMALL),
            theme.muted,
        );
    }
    painter.text(
        pos2(left, rect.min.y + TITLE_ROW + HINT_ROW / 2.0 - 2.0),
        Align2::LEFT_CENTER,
        hint,
        FontId::proportional(SMALL),
        theme.muted,
    );
}

fn keys_warning(ui: &mut Ui, theme: &Tokens) {
    let size = vec2(ui.available_width(), WARNING);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let icon = rect.min + vec2(12.0 + ICON / 2.0, 12.0);
    ui_icons::WARN.paint(ui.painter(), icon, ICON, theme.accent);
    let text = Rect::from_min_max(
        rect.min + vec2(12.0 + ICON + PAD, 0.0),
        rect.max - vec2(8.0, 0.0),
    );
    let label = RichText::new(t::KEYS_OFF).size(SMALL).color(theme.accent);
    ui.scope_builder(egui::UiBuilder::new().max_rect(text), |ui| {
        ui.add(egui::Label::new(label).wrap());
    });
}

/// List limited to `shown` rows. It scrolls when it holds more.
fn rows(ui: &mut Ui, id: &str, shown: usize, content: impl FnOnce(&mut Ui)) {
    let height = shown as f32 * ROW;
    ScrollArea::vertical()
        .id_salt(id)
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, true])
        .show(ui, content);
}

fn row(ui: &mut Ui, sense: Sense, on: bool, name: &str) -> (Rect, Response) {
    let theme = w::colors(ui);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), sense);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, name.to_owned()));
    let rect = rect.shrink2(vec2(4.0, 0.0));
    let active = on || response.has_focus();
    if active || response.hovered() {
        let (fill, border) = if active {
            (theme.pressed, theme.accent)
        } else {
            (theme.raised, theme.muted)
        };
        ui.painter().rect(
            rect,
            0.0,
            fill,
            Stroke::new(w::BORDER, border),
            StrokeKind::Inside,
        );
    }
    (rect.shrink2(vec2(10.0, 0.0)), response)
}

fn biome_row(ui: &mut Ui, biome: &Biome, on: bool) -> Response {
    let theme = w::colors(ui);
    let (rect, response) = row(ui, Sense::click(), on, &biome.name);
    let painter = ui.painter();
    let y = rect.center().y;
    let sample = Rect::from_center_size(pos2(rect.min.x + SWATCH / 2.0, y), Vec2::splat(SWATCH));
    w::swatch(painter, sample, biome.fill, theme.muted);
    let mut right = rect.max.x;
    if on {
        let center = pos2(right - ICON / 2.0, y);
        ui_icons::BRUSH.paint(painter, center, ICON, theme.accent);
        right -= ICON + PAD;
    }
    let color = if on { theme.accent } else { theme.text };
    let left = sample.max.x + PAD;
    let font = FontId::proportional(BODY);
    let name = w::line(painter, &biome.name, font, color, right - left);
    w::put_line(painter, pos2(left, y), name, color);
    response
}

fn type_row(ui: &mut Ui, def: &IconDef, icons: &mut Icons, keys_off: bool) -> Response {
    let theme = w::colors(ui);
    let (rect, response) = row(ui, Sense::drag(), false, &def.label);
    let painter = ui.painter();
    let y = rect.center().y;
    let boxed = Rect::from_center_size(pos2(rect.min.x + BADGE / 2.0, y), Vec2::splat(BADGE));
    w::badge(painter, boxed, def, icons);
    let mut right = rect.max.x;
    let key = key_of(&def.id);
    if !key.is_empty() && !keys_off {
        let font = FontId::proportional(SMALL);
        let at = pos2(right, y);
        right = painter
            .text(at, Align2::RIGHT_CENTER, key, font, theme.muted)
            .min
            .x
            - PAD;
    }
    let left = boxed.max.x + PAD;
    let font = FontId::proportional(BODY);
    let label = w::line(painter, &def.label, font, theme.text, right - left);
    w::put_line(painter, pos2(left, y), label, theme.text);
    response.on_hover_cursor(CursorIcon::Grab)
}

/// Room type being dragged, centered on the cursor.
pub fn draw_dragged_icon(ctx: &Context, icon_id: &str, special: &[IconDef], icons: &mut Icons) {
    let (Some(pos), Some(def)) = (
        ctx.input(|i| i.pointer.hover_pos()),
        icon_lib::find(special, icon_id),
    ) else {
        return;
    };
    let painter = ctx.layer_painter(egui::LayerId::new(
        Order::Foreground,
        Id::unique("type-drag"),
    ));
    w::badge(
        &painter,
        Rect::from_center_size(pos.round(), Vec2::splat(40.0)),
        def,
        icons,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lists_share_the_rows() {
        assert_eq!(split_rows(6, 5, 20), (6, 5));
        assert_eq!(split_rows(20, 10, 18), (10, 8));
        assert_eq!(split_rows(20, 4, 18), (14, 4));
        assert_eq!(split_rows(4, 30, 18), (4, 14));
        assert_eq!(split_rows(9, 9, 1), (1, 1));
    }
}
