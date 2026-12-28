//! Banner of the biome brush, refusal on a locked layer, and the messages.

use super::App;
use crate::render::ui_icons::{self, ICON, UiIcon};
use crate::render::widgets::{self as w, PixelButton};
use crate::render::{BODY, LABEL, SMALL, pixel_font, tokens};
use crate::text::hud as t;
use egui::{Align2, Context, FontId, Id, Margin, Order, Rect, RichText, Sense, Ui, pos2, vec2};

const BANNER_H: f32 = 40.0;
const LOCKED_W: f32 = 500.0;
const NOTICE_W: f32 = 440.0;

impl App {
    /// Overlays at the top of the map. `free` is the part the palette leaves.
    pub(super) fn draw_banners(&mut self, ctx: &Context, free: Rect) {
        self.refused &= self.layers.is_active_locked();
        let mut top = free.min.y + 10.0;
        let width = free.width() - 26.0;
        if let Some(biome) = self.interact.paint_biome {
            if biome < self.biomes.len() {
                self.paint_banner(ctx, pos2(free.min.x + 1.0, top), width, biome);
            }
            top += BANNER_H + 8.0;
        }
        if self.refused {
            self.locked_toast(ctx, pos2(free.min.x + 1.0, top), width.min(LOCKED_W));
        }
    }

    fn paint_banner(&mut self, ctx: &Context, at: egui::Pos2, width: f32, biome: usize) {
        let theme = tokens(self.dark);
        let layer = &self.layers.layers()[self.layers.active()];
        let rest = t::painting_on(&layer.name, layer.locked);
        let biome = &self.biomes[biome];
        let stop = egui::Area::new(Id::unique("paint-banner"))
            .order(Order::Middle)
            .fixed_pos(at.round())
            .show(ctx, |ui| {
                w::block(theme.panel, theme.accent, 0, theme)
                    .show(ui, |ui| {
                        let size = vec2(width, BANNER_H) - egui::Vec2::splat(2.0 * w::BORDER);
                        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                        let button = PixelButton::new(t::STOP_PAINTING)
                            .icon(&ui_icons::CLOSE)
                            .flat();
                        let button_size = button.size(ctx);
                        let button_rect = Align2::RIGHT_CENTER
                            .anchor_size(rect.right_center() - vec2(4.0, 0.0), button_size);

                        let painter = ui.painter();
                        let limit = button_rect.min.x - 8.0;
                        let y = rect.center().y;
                        let font = FontId::proportional(BODY);
                        let mut x = rect.min.x + 12.0;
                        let brush = pos2(x + ICON / 2.0, y);
                        ui_icons::BRUSH.paint(painter, brush, ICON, theme.accent);
                        x += ICON + 8.0;
                        for (text, color) in [
                            (t::PAINTING, theme.muted),
                            (biome.name.as_str(), theme.text),
                            (rest.as_str(), theme.muted),
                        ] {
                            if color == theme.text {
                                let sample = Rect::from_center_size(
                                    pos2(x + w::SWATCH / 2.0, y),
                                    egui::Vec2::splat(w::SWATCH),
                                );
                                w::swatch(painter, sample, biome.fill, theme.muted);
                                x += w::SWATCH + 8.0;
                            }
                            let line = w::line(painter, text, font.clone(), color, limit - x);
                            x = w::put_line(painter, pos2(x, y), line, color) + 8.0;
                        }
                        ui.put(button_rect, button).clicked()
                    })
                    .inner
            })
            .inner;
        if stop {
            self.interact.stop_painting();
        }
    }

    /// True while the refusal to generate on the locked active layer is shown.
    pub(super) fn locked_notice(&self) -> bool {
        self.refused && self.layers.is_active_locked()
    }

    fn locked_toast(&mut self, ctx: &Context, at: egui::Pos2, width: f32) {
        let active = self.layers.active();
        let name = &self.layers.layers()[active].name;
        let (unlock, close) = egui::Area::new(Id::unique("locked-layer"))
            .order(Order::Foreground)
            .fixed_pos(at.round())
            .show(ctx, |ui| {
                message(ui, width, true, &ui_icons::LOCK, |ui| {
                    let close = w::close(ui).clicked();
                    let label = t::unlock(name);
                    let button = PixelButton::new(&label).icon(&ui_icons::UNLOCK);
                    let button = ui.add(button).clicked();
                    message_text(ui, &t::locked(name), t::NOTHING_GENERATED);
                    (button, close)
                })
            })
            .inner;
        if unlock {
            self.layers.layers_mut()[active].locked = false;
        }
        if unlock || close {
            self.refused = false;
        }
    }

    /// Results of the file actions, stacked in the bottom right corner of the map.
    pub(super) fn draw_notices(&mut self, ctx: &Context, map: Rect, now: f64) {
        self.session.expire_notices(now);
        if self.session.notices().is_empty() {
            return;
        }
        let width = NOTICE_W.min(map.width() - 32.0);
        let closed = egui::Area::new(Id::unique("notices"))
            .order(Order::Foreground)
            .pivot(Align2::RIGHT_BOTTOM)
            .fixed_pos(map.max - vec2(16.0, 16.0))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 12.0;
                let mut closed = None;
                for (i, notice) in self.session.notices().iter().enumerate() {
                    let icon = if notice.error {
                        &ui_icons::WARN
                    } else {
                        &ui_icons::CHECK
                    };
                    ui.push_id(i, |ui| {
                        message(ui, width, notice.error, icon, |ui| {
                            if w::close(ui).clicked() {
                                closed = Some(i);
                            }
                            message_text(ui, &notice.title, &notice.detail);
                        });
                    });
                }
                closed
            })
            .inner;
        if let Some(i) = closed {
            self.session.close_notice(i);
        }
    }
}

/// Raised box with an icon on the left. `content` fills the rest from right to left.
fn message<R>(
    ui: &mut Ui,
    width: f32,
    important: bool,
    icon: &UiIcon,
    content: impl FnOnce(&mut Ui) -> R,
) -> R {
    let theme = w::colors(ui);
    let border = if important { theme.accent } else { theme.muted };
    w::block(theme.raised, border, 4, theme)
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(width - 28.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let (rect, _) = ui.allocate_exact_size(vec2(ICON, 40.0), Sense::hover());
                icon.paint(ui.painter(), rect.center(), ICON, theme.accent);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), content)
                    .inner
            })
            .inner
        })
        .inner
}

fn message_text(ui: &mut Ui, title: &str, detail: &str) {
    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.add(egui::Label::new(RichText::new(title).font(pixel_font(LABEL))).wrap());
        let muted = w::colors(ui).muted;
        ui.add(egui::Label::new(RichText::new(detail).size(SMALL).color(muted)).wrap());
    });
}
