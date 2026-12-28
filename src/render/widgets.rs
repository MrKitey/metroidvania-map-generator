//! Controls of the pixel interface: square corners, 2 px borders and hard shadows.

use super::theme::{BODY, LABEL, SMALL, Tokens, hard_shadow, pixel_font, tokens};
use super::ui_icons::{self, ICON, UiIcon};
use crate::color::to_hex;
use crate::icon_lib::IconDef;
use crate::icons::Icons;
use crate::text::hud;
use egui::emath::Numeric;
use egui::text::LayoutJob;
use egui::{
    Align, Align2, Color32, Context, FontId, Frame, Galley, Id, Layout, Margin, Painter, Pos2,
    Rect, Response, RichText, Role, Sense, Shape, Stroke, StrokeKind, TextEdit, Ui, Vec2, Widget,
    WidgetInfo, pos2, vec2,
};
use std::ops::RangeInclusive;
use std::sync::Arc;

pub const BORDER: f32 = 2.0;
/// Side of a biome color sample, and of a room type badge.
pub const SWATCH: f32 = 16.0;
pub const BADGE: f32 = 20.0;
/// Height of a list row and of a field.
pub const ROW: f32 = 28.0;
const BUTTON: f32 = 32.0;
const TAB: f32 = 36.0;
const FOLD: f32 = 32.0;
const PAD: f32 = 8.0;
/// Shift of a pressed button, and length of its shadow.
const PRESS: Vec2 = Vec2::splat(2.0);

/// Colors of the theme used by `ui`.
pub fn colors(ui: &Ui) -> &'static Tokens {
    tokens(ui.visuals().dark_mode)
}

/// One line of text, cut with an ellipsis past `max_w`.
pub fn line(
    painter: &Painter,
    text: &str,
    font: FontId,
    color: Color32,
    max_w: f32,
) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap.max_width = max_w.max(0.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    painter.layout_job(job)
}

/// Draws `galley` from `left`, centered on its height. Returns the right edge.
pub fn put_line(painter: &Painter, left: Pos2, galley: Arc<Galley>, color: Color32) -> f32 {
    let rect = Align2::LEFT_CENTER.anchor_size(left, galley.size());
    painter.galley(rect.min.round(), galley, color);
    rect.max.x
}

fn frame_rect(painter: &Painter, rect: Rect, fill: Color32, border: Color32) {
    painter.rect(
        rect,
        0.0,
        fill,
        Stroke::new(BORDER, border),
        StrokeKind::Inside,
    );
}

/// Outline of the control that has the keyboard.
fn focus_ring(ui: &Ui, response: &Response, rect: Rect) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            0.0,
            Stroke::new(BORDER, colors(ui).accent),
            StrokeKind::Outside,
        );
    }
}

/// Dashed outline, drawn inside `rect`.
pub fn dashed_rect(painter: &Painter, rect: Rect, width: f32, color: Color32) {
    let r = rect.shrink(width / 2.0);
    let path = [
        r.left_top(),
        r.right_top(),
        r.right_bottom(),
        r.left_bottom(),
        r.left_top(),
    ];
    painter.extend(Shape::dashed_line(
        &path,
        Stroke::new(width, color),
        6.0,
        4.0,
    ));
}

/// Color sample with its border.
pub fn swatch(painter: &Painter, rect: Rect, fill: Color32, border: Color32) {
    frame_rect(painter, rect, fill, border);
}

/// Room type icon over its own colors.
pub fn badge(painter: &Painter, rect: Rect, def: &IconDef, icons: &mut Icons) {
    frame_rect(painter, rect, def.fill, def.border);
    let side = (rect.width() * 0.8).round();
    let px = (side * painter.ctx().pixels_per_point()).ceil() as u32;
    if let Some(texture) = icons.get(painter.ctx(), &def.id, px) {
        painter.image(
            texture.id(),
            Rect::from_center_size(rect.center(), Vec2::splat(side)),
            Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
}

/// Small accent square: something is modified or waiting.
pub fn mark(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, colors(ui).accent);
}

/// Frame of the palette, the menus, the messages and the dialogs.
pub fn block(fill: Color32, border: Color32, shadow: i8, t: &Tokens) -> Frame {
    Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(BORDER, border))
        .shadow(hard_shadow(shadow, t.shadow))
}

/// Button with a hard shadow, a label and an optional icon.
pub struct PixelButton<'a> {
    label: &'a str,
    icon: Option<&'static UiIcon>,
    /// Shown on hover. An icon without a label also uses it as its name.
    tip: &'a str,
    primary: bool,
    on: bool,
    flat: bool,
    enabled: bool,
}

impl<'a> PixelButton<'a> {
    pub fn new(label: &'a str) -> PixelButton<'a> {
        PixelButton {
            label,
            icon: None,
            tip: "",
            primary: false,
            on: false,
            flat: false,
            enabled: true,
        }
    }

    /// Square button that only shows an icon.
    pub fn square(icon: &'static UiIcon, tip: &'a str) -> PixelButton<'a> {
        PixelButton::new("").icon(icon).tip(tip)
    }

    pub fn icon(mut self, icon: &'static UiIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn tip(mut self, tip: &'a str) -> Self {
        self.tip = tip;
        self
    }

    /// Main action of the screen, filled with the accent.
    pub fn primary(mut self) -> Self {
        self.primary = true;
        self
    }

    /// Toggle that is on, or button whose menu is open.
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    /// Lower, without shadow, to sit inside a banner.
    pub fn flat(mut self) -> Self {
        self.flat = true;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn size(&self, ctx: &Context) -> Vec2 {
        let height = if self.flat { ROW } else { BUTTON };
        if self.label.is_empty() {
            return Vec2::splat(height);
        }
        let icon = if self.icon.is_some() { ICON + PAD } else { 0.0 };
        let text = super::text_width(ctx, self.label, pixel_font(LABEL));
        vec2((text + icon + 2.0 * (PAD + BORDER)).round(), height)
    }
}

impl Widget for PixelButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = colors(ui);
        let enabled = self.enabled && ui.is_enabled();
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, mut response) = ui.allocate_exact_size(self.size(ui.ctx()), sense);
        let name = if self.label.is_empty() {
            self.tip
        } else {
            self.label
        };
        response
            .widget_info(|| WidgetInfo::selected(Role::Button, enabled, self.on, name.to_owned()));

        let down = self.on || response.is_pointer_button_down_on();
        let hover = response.hovered() && enabled;
        let (fill, border, text) = if !enabled {
            (Color32::TRANSPARENT, t.border, t.line)
        } else if self.primary {
            let fill = if hover && !down { t.text } else { t.accent };
            (fill, fill, t.map)
        } else if self.on {
            (t.pressed, t.accent, t.accent)
        } else {
            (t.raised, if hover { t.muted } else { t.border }, t.text)
        };
        let painter = ui.painter();
        if enabled && !down && !self.flat {
            painter.rect_filled(rect.translate(PRESS), 0.0, t.shadow);
        }
        let face = if down && !self.flat {
            rect.translate(PRESS)
        } else {
            rect
        };
        frame_rect(painter, face, fill, border);
        if self.label.is_empty() {
            if let Some(icon) = self.icon {
                icon.paint(painter, face.center(), ICON, text);
            }
        } else {
            let mut x = face.min.x + PAD + BORDER;
            if let Some(icon) = self.icon {
                icon.paint(painter, pos2(x + ICON / 2.0, face.center().y), ICON, text);
                x += ICON + PAD;
            }
            let galley = line(painter, self.label, pixel_font(LABEL), text, f32::INFINITY);
            put_line(painter, pos2(x, face.center().y), galley, text);
        }
        focus_ring(ui, &response, face);
        if !self.tip.is_empty() {
            response = response.on_hover_text(self.tip);
        }
        response
    }
}

/// Cross that closes a panel or a message.
pub fn close(ui: &mut Ui) -> Response {
    row_icon(ui, &ui_icons::CLOSE, hud::CLOSE, false, true)
}

/// Borderless icon of a list row. `on` keeps an accent border.
pub fn row_icon(ui: &mut Ui, icon: &UiIcon, tip: &str, on: bool, enabled: bool) -> Response {
    let t = colors(ui);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(ROW), sense);
    response.widget_info(|| WidgetInfo::selected(Role::Button, enabled, on, tip.to_owned()));
    let color = match (enabled, on) {
        (false, _) => t.line,
        (true, true) => t.accent,
        (true, false) => t.text,
    };
    if on {
        frame_rect(ui.painter(), rect, t.pressed, t.accent);
    } else if enabled && response.hovered() {
        frame_rect(ui.painter(), rect, Color32::TRANSPARENT, t.muted);
    }
    icon.paint(ui.painter(), rect.center(), ICON, color);
    focus_ring(ui, &response, rect);
    response.on_hover_text(tip)
}

/// Tabs over a line. The chosen one opens on the panel below.
pub fn tabs<T: Copy + PartialEq>(ui: &mut Ui, current: &mut T, all: &[(T, &str)]) {
    let t = colors(ui);
    let full = ui.available_rect_before_wrap();
    let base = Rect::from_min_size(
        pos2(full.min.x, full.min.y + TAB - BORDER),
        vec2(full.width(), BORDER),
    );
    ui.painter().rect_filled(base, 0.0, t.border);
    let label_w = |label: &str| super::text_width(ui.ctx(), label, pixel_font(LABEL)).ceil();
    let widths: Vec<f32> = all.iter().map(|(_, label)| label_w(label)).collect();
    // The tabs get closer in a narrow panel, so they never widen it.
    let free = (full.width() - 4.0 - widths.iter().sum::<f32>()) / all.len() as f32;
    let pad = free.floor().clamp(4.0, 12.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(4.0);
        for (&(tab, label), label_w) in all.iter().zip(widths) {
            let on = *current == tab;
            let width = label_w + pad;
            let (rect, response) = ui.allocate_exact_size(vec2(width, TAB), Sense::click());
            response.widget_info(|| WidgetInfo::selected(Role::Tab, true, on, label.to_owned()));
            let color = if on {
                t.accent
            } else if response.hovered() {
                t.text
            } else {
                t.muted
            };
            let painter = ui.painter();
            if on {
                frame_rect(painter, rect, t.panel, t.border);
                let gap = Rect::from_min_max(
                    pos2(rect.min.x + BORDER, rect.max.y - BORDER),
                    pos2(rect.max.x - BORDER, rect.max.y),
                );
                painter.rect_filled(gap, 0.0, t.panel);
            } else if response.hovered() {
                frame_rect(painter, rect, t.raised, t.muted);
            }
            let galley = line(painter, label, pixel_font(LABEL), color, f32::INFINITY);
            let left = pos2(rect.center().x - galley.size().x / 2.0, rect.center().y);
            put_line(painter, left, galley, color);
            focus_ring(ui, &response, rect.shrink(4.0));
            if response.clicked() {
                *current = tab;
            }
        }
    });
}

/// Line across the panel, between two sections.
pub fn rule(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), BORDER), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, colors(ui).border);
}

/// Section title in the pixel font.
pub fn section(ui: &mut Ui, text: &str) -> Response {
    ui.label(RichText::new(text).font(pixel_font(LABEL)))
}

/// Hint, unit or limit under a control.
pub fn hint(ui: &mut Ui, text: &str) -> Response {
    ui.label(RichText::new(text).size(SMALL).color(colors(ui).muted))
}

/// Label of a form row, `width` wide so the fields line up.
pub fn label_cell(ui: &mut Ui, text: &str, width: f32) -> Response {
    let muted = colors(ui).muted;
    ui.allocate_ui_with_layout(
        vec2(width, ROW),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.set_min_width(width);
            ui.label(RichText::new(text).color(muted))
        },
    )
    .inner
}

/// Text field with a 2 px border, in the accent when its text is refused.
pub fn field(ui: &mut Ui, text: &mut String, width: f32, valid: bool) -> Response {
    field_edit(ui, TextEdit::singleline(text), width, valid)
}

pub fn field_edit(ui: &mut Ui, edit: TextEdit, width: f32, valid: bool) -> Response {
    let accent = colors(ui).accent;
    let pad = if width < 48.0 { 6 } else { 8 };
    let response = ui.add(
        edit.desired_width(width)
            .margin(Margin::symmetric(pad, 4))
            .align(Align2::LEFT_CENTER)
            .min_size(vec2(width, ROW)),
    );
    if !valid {
        ui.painter().rect_stroke(
            response.rect,
            0.0,
            Stroke::new(BORDER, accent),
            StrokeKind::Inside,
        );
    }
    response
}

/// Boxed explanation under a field that holds a refused value.
pub fn field_error(ui: &mut Ui, text: &str) {
    let t = colors(ui);
    Frame::NONE
        .fill(t.raised)
        .stroke(Stroke::new(BORDER, t.accent))
        .inner_margin(Margin::same(8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_top(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                ui_icons::WARN.paint(ui.painter(), rect.center(), ICON, t.accent);
                ui.add(egui::Label::new(RichText::new(text).size(SMALL)).wrap());
            });
        });
}

/// Flat rail with a square handle. The drag, the keys and the names come from egui.
pub fn slider<N: Numeric>(
    ui: &mut Ui,
    value: &mut N,
    range: RangeInclusive<N>,
    width: f32,
    name: &str,
) -> Response {
    let t = colors(ui);
    let (lo, hi) = (range.start().to_f64(), range.end().to_f64());
    let response = ui
        .scope(|ui| {
            let widgets = &mut ui.visuals_mut().widgets;
            for style in [
                &mut widgets.inactive,
                &mut widgets.hovered,
                &mut widgets.active,
            ] {
                style.bg_fill = Color32::TRANSPARENT;
                style.bg_stroke = Stroke::NONE;
                style.fg_stroke = Stroke::NONE;
            }
            ui.spacing_mut().slider_width = width;
            ui.spacing_mut().interact_size.y = 20.0;
            ui.add(egui::Slider::new(value, range).show_value(false))
        })
        .inner;
    response.widget_info(|| WidgetInfo::slider(true, value.to_f64(), name.to_owned()));
    let rect = response.rect;
    let share = ((value.to_f64() - lo) / (hi - lo)) as f32;
    let x = egui::lerp(rect.min.x + 4.0..=rect.max.x - 4.0, share);
    let handle = if response.hovered() || response.dragged() {
        t.accent
    } else {
        t.text
    };
    let rail = Rect::from_center_size(rect.center(), vec2(rect.width(), 4.0));
    ui.painter().rect_filled(rail, 0.0, t.line);
    ui.painter().rect_filled(
        Rect::from_center_size(pos2(x.round(), rect.center().y), vec2(8.0, 16.0)),
        0.0,
        handle,
    );
    focus_ring(ui, &response, rect);
    response
}

/// Square box with a pixel check mark.
pub fn checkbox(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let t = colors(ui);
    let text = super::text_width(ui.ctx(), label, FontId::proportional(BODY));
    let (rect, mut response) =
        ui.allocate_exact_size(vec2(BADGE + PAD + text, ROW), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, *on, label));
    let square = Rect::from_center_size(
        pos2(rect.min.x + BADGE / 2.0, rect.center().y),
        Vec2::splat(BADGE),
    );
    let border = if *on {
        t.accent
    } else if response.hovered() {
        t.muted
    } else {
        t.line
    };
    let painter = ui.painter();
    frame_rect(painter, square, t.map, border);
    if *on {
        ui_icons::CHECK.paint(painter, square.center(), 12.0, t.accent);
    }
    let galley = line(
        painter,
        label,
        FontId::proportional(BODY),
        t.text,
        f32::INFINITY,
    );
    put_line(
        painter,
        pos2(square.max.x + PAD, rect.center().y),
        galley,
        t.text,
    );
    focus_ring(ui, &response, rect);
    response
}

/// Label, slider and number box on one row. Returns true when the value changed.
pub fn count_row(
    ui: &mut Ui,
    label: &str,
    label_w: f32,
    value: &mut u32,
    range: RangeInclusive<u32>,
) -> bool {
    const BOX_W: f32 = 36.0;
    ui.horizontal(|ui| {
        label_cell(ui, label, label_w);
        let width = ui.available_width() - BOX_W - ui.spacing().item_spacing.x;
        let mut changed = slider(ui, value, range.clone(), width.max(40.0), label).changed();
        let map = colors(ui).map;
        ui.scope(|ui| {
            let widgets = &mut ui.visuals_mut().widgets;
            widgets.inactive.weak_bg_fill = map;
            widgets.hovered.weak_bg_fill = map;
            ui.spacing_mut().interact_size.x = BOX_W;
            let number = egui::DragValue::new(value).range(range).speed(0.05);
            changed |= ui.add_sized([BOX_W, ROW], number).changed();
        });
        changed
    })
    .inner
}

/// Label, color sample and hexadecimal value. Returns true when the color changed.
pub fn color_row(ui: &mut Ui, label: &str, label_w: f32, color: &mut Color32) -> bool {
    ui.horizontal(|ui| {
        label_cell(ui, label, label_w);
        let mut rgb = [color.r(), color.g(), color.b()];
        let changed = color_button(ui, vec2(44.0, ROW), &mut rgb, label);
        if changed {
            *color = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        }
        ui.label(to_hex(*color));
        changed
    })
    .inner
}

/// Dashed area that tells where a file can be dropped.
pub fn drop_zone(ui: &mut Ui, text: &str, height: f32) {
    let t = colors(ui);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    dashed_rect(ui.painter(), rect, BORDER, t.line);
    let galley = line(
        ui.painter(),
        text,
        FontId::proportional(SMALL),
        t.muted,
        rect.width() - 2.0 * PAD,
    );
    let left = pos2(rect.center().x - galley.size().x / 2.0, rect.center().y);
    put_line(ui.painter(), left, galley, t.muted);
}

/// Color sample that opens the egui color picker. Returns true when the color changed.
pub fn color_button(ui: &mut Ui, size: Vec2, rgb: &mut [u8; 3], tip: &str) -> bool {
    let t = colors(ui);
    let response = ui
        .scope(|ui| {
            ui.spacing_mut().interact_size = size;
            ui.color_edit_button_srgb(rgb)
        })
        .inner;
    let border = if response.hovered() { t.accent } else { t.text };
    ui.painter().rect_stroke(
        response.rect,
        0.0,
        Stroke::new(BORDER, border),
        StrokeKind::Inside,
    );
    focus_ring(ui, &response, response.rect);
    let changed = response.changed();
    response.on_hover_text(tip);
    changed
}

/// Header of a foldable entry.
pub struct Fold<'a> {
    pub label: &'a str,
    /// Section titles use the pixel font, user names do not.
    pub pixel: bool,
    /// Short text on the right, while closed.
    pub note: &'a str,
    /// Width kept before the label for a color sample or a badge.
    pub lead: f32,
    pub default_open: bool,
}

/// State of a `Fold` after its header is drawn.
pub struct Folded {
    pub open: bool,
    /// True on the frame that opened it.
    pub just_opened: bool,
    /// Space kept by `Fold::lead`.
    pub lead: Rect,
}

impl Fold<'_> {
    /// Draws the header. The open state is kept between launches.
    pub fn show(self, ui: &mut Ui, id: Id) -> Folded {
        let t = colors(ui);
        let mut open = ui.data_mut(|d| *d.get_persisted_mut_or(id, self.default_open));
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), FOLD), Sense::click());
        if response.clicked() {
            open = !open;
            ui.data_mut(|d| d.insert_persisted(id, open));
        }
        response
            .widget_info(|| WidgetInfo::selected(Role::DisclosureTriangle, true, open, self.label));
        let painter = ui.painter();
        if response.hovered() {
            frame_rect(painter, rect, t.raised, t.muted);
        }
        let color = if open { t.accent } else { t.text };
        let y = rect.center().y;
        let mut x = rect.min.x + PAD + BORDER;
        let arrow = if open {
            &ui_icons::DOWN
        } else {
            &ui_icons::RIGHT
        };
        arrow.paint(painter, pos2(x + ICON / 2.0, y), ICON, color);
        x += ICON + PAD;
        let lead = Rect::from_center_size(pos2(x + self.lead / 2.0, y), Vec2::splat(self.lead));
        if self.lead > 0.0 {
            x += self.lead + PAD;
        }
        let note = line(
            painter,
            if open { "" } else { self.note },
            FontId::proportional(SMALL),
            t.muted,
            f32::INFINITY,
        );
        let right = rect.max.x - PAD - BORDER;
        let note_w = note.size().x;
        put_line(painter, pos2(right - note_w, y), note, t.muted);
        let font = if self.pixel {
            pixel_font(LABEL)
        } else {
            FontId::proportional(BODY)
        };
        let label = line(painter, self.label, font, color, right - note_w - PAD - x);
        put_line(painter, pos2(x, y), label, color);
        focus_ring(ui, &response, rect.shrink(4.0));
        Folded {
            open,
            just_opened: open && response.clicked(),
            lead,
        }
    }
}

/// Content of an open `Fold`, lined up with its label.
pub fn fold_body(ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
    Frame::NONE
        .inner_margin(Margin {
            left: 32,
            right: 8,
            top: 2,
            bottom: 12,
        })
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            body(ui);
        });
}

/// Small framed text that follows the cursor.
pub struct CursorLabel<'a> {
    pub icon: Option<&'static UiIcon>,
    pub swatch: Option<Color32>,
    pub text: &'a str,
    /// Second line, in the muted color.
    pub detail: &'a str,
}

impl CursorLabel<'_> {
    pub fn show(self, ctx: &Context) {
        let Some(cursor) = ctx.input(|i| i.pointer.hover_pos()) else {
            return;
        };
        let t = tokens(ctx.global_style().visuals.dark_mode);
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            Id::unique("cursor-label"),
        ));
        let font = FontId::proportional(SMALL);
        let text = line(&painter, self.text, font.clone(), t.text, f32::INFINITY);
        let detail = line(&painter, self.detail, font, t.muted, f32::INFINITY);
        let mut lead = 0.0;
        if self.icon.is_some() {
            lead += ICON + PAD;
        }
        if self.swatch.is_some() {
            lead += SWATCH + PAD;
        }
        let has_detail = !self.detail.is_empty();
        let size = vec2(
            lead + text.size().x.max(detail.size().x) + 2.0 * (PAD + BORDER),
            if has_detail { ROW + 20.0 } else { ROW },
        );
        // Stays on screen: flips to the other side of the cursor near an edge.
        let screen = ctx.content_rect();
        let mut min = cursor + vec2(20.0, 20.0);
        if min.x + size.x > screen.max.x {
            min.x = cursor.x - 12.0 - size.x;
        }
        if min.y + size.y > screen.max.y {
            min.y = cursor.y - 12.0 - size.y;
        }
        let rect = Rect::from_min_size(min.round(), size.round());
        painter.rect_filled(rect.translate(PRESS), 0.0, t.shadow);
        frame_rect(&painter, rect, t.panel, t.accent);
        let y = rect.min.y + ROW / 2.0;
        let mut x = rect.min.x + PAD + BORDER;
        if let Some(icon) = self.icon {
            icon.paint(&painter, pos2(x + ICON / 2.0, y), ICON, t.text);
            x += ICON + PAD;
        }
        if let Some(fill) = self.swatch {
            let sample = Rect::from_center_size(pos2(x + SWATCH / 2.0, y), Vec2::splat(SWATCH));
            swatch(&painter, sample, fill, t.muted);
            x += SWATCH + PAD;
        }
        put_line(&painter, pos2(x, y), text, t.text);
        if has_detail {
            put_line(&painter, pos2(x, y + 20.0), detail, t.muted);
        }
    }
}
