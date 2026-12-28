//! Layers tab: one card per layer, with order, visibility, lock and opacity.

use super::History;
use crate::layer::{Layer, LayerStack};
use crate::render::ui_icons::{self, ICON};
use crate::render::widgets::{self as w, PixelButton};
use crate::render::{BODY, SMALL};
use crate::text::hud as t;
use egui::{Align, CursorIcon, Frame, Layout, Margin, RichText, Sense, Stroke, Ui, Vec2, vec2};

const CARD_GAP: f32 = 8.0;
const CARD_PAD: i8 = 8;
/// Left side of the second and third rows, under the color sample.
const INDENT: f32 = ICON + 8.0;

/// State of the tab kept between frames.
#[derive(Default)]
pub struct LayersTab {
    /// Layer whose name is being typed.
    renaming: Option<usize>,
    /// Set when the name field must take the keyboard on its first frame.
    focus: bool,
    /// Layer dragged by its grip.
    dragging: Option<usize>,
    /// Undo snapshot already taken for the current opacity or order drag.
    remembered: bool,
}

/// Result of one Layers tab frame.
#[derive(Default)]
pub struct LayersAction {
    pub changed: bool,
    /// Layer with rooms to delete, once the user agrees.
    pub confirm_delete: Option<usize>,
}

/// What a card asks for, applied after the list is drawn.
enum Ask {
    Activate,
    Duplicate,
    Delete,
}

impl LayersTab {
    pub fn draw(
        &mut self,
        ui: &mut Ui,
        layers: &mut LayerStack,
        history: &mut History,
    ) -> LayersAction {
        let mut action = LayersAction::default();
        let mut ask = None;
        let mut cards = Vec::with_capacity(layers.len());
        ui.spacing_mut().item_spacing.y = CARD_GAP;
        ui.add_space(4.0);
        for i in 0..layers.len() {
            let active = layers.active() == i;
            let card = ui.push_id(i, |ui| {
                self.card(
                    ui,
                    &mut layers.layers_mut()[i],
                    i,
                    active,
                    &mut action.changed,
                )
            });
            cards.push(card.response.rect);
            if let Some(asked) = card.inner {
                ask = Some((i, asked));
            }
        }
        let add = PixelButton::new(t::LAYER_ADD).icon(&ui_icons::PLUS);
        ui.add_space(4.0);
        if ui.add(add).clicked() {
            history.remember(layers);
            layers.add_empty();
            action.changed = true;
        }
        ui.add_space(8.0);

        if !ui.input(|i| i.pointer.any_down()) {
            self.dragging = None;
            self.remembered = false;
        }
        if let (Some(from), Some(pos)) = (self.dragging, ui.ctx().pointer_interact_pos()) {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            let to = cards.iter().filter(|r| r.center().y < pos.y).count();
            // Counts the cards above the cursor. The dragged one does not push itself.
            let to = to.saturating_sub(usize::from(to > from));
            if to != from {
                if !self.remembered {
                    history.remember(layers);
                    self.remembered = true;
                }
                layers.reorder(from, to);
                self.dragging = Some(to);
                action.changed = true;
            }
        }
        match ask {
            Some((i, Ask::Activate)) => {
                layers.set_active(i);
                action.changed = true;
            }
            Some((i, Ask::Duplicate)) => {
                history.remember(layers);
                layers.duplicate(i);
                action.changed = true;
            }
            Some((i, Ask::Delete)) if layers.layers()[i].world.rooms.is_empty() => {
                history.remember(layers);
                layers.remove(i);
                action.changed = true;
            }
            Some((i, Ask::Delete)) => action.confirm_delete = Some(i),
            None => {}
        }
        action
    }

    fn card(
        &mut self,
        ui: &mut Ui,
        layer: &mut Layer,
        i: usize,
        active: bool,
        changed: &mut bool,
    ) -> Option<Ask> {
        let theme = w::colors(ui);
        let (fill, border) = if active || self.dragging == Some(i) {
            (theme.raised, theme.accent)
        } else {
            (theme.panel, theme.border)
        };
        Frame::NONE
            .fill(fill)
            .stroke(Stroke::new(w::BORDER, border))
            .inner_margin(Margin::same(CARD_PAD))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 4.0);
                let ask = self.name_row(ui, layer, i, changed);
                opacity_row(ui, layer, changed);
                let activate = ui
                    .horizontal(|ui| {
                        ui.set_min_height(w::ROW);
                        ui.add_space(INDENT);
                        state_row(ui, layer.locked, active)
                    })
                    .inner;
                ask.or(activate.then_some(Ask::Activate))
            })
            .inner
    }

    fn name_row(
        &mut self,
        ui: &mut Ui,
        layer: &mut Layer,
        i: usize,
        changed: &mut bool,
    ) -> Option<Ask> {
        let theme = w::colors(ui);
        let mut ask = None;
        ui.horizontal(|ui| {
            let (grip, response) = ui.allocate_exact_size(vec2(ICON, w::ROW), Sense::drag());
            let color = if response.hovered() {
                theme.text
            } else {
                theme.muted
            };
            ui_icons::GRIP.paint(ui.painter(), grip.center(), ICON, color);
            if response.drag_started() {
                self.dragging = Some(i);
            }
            response
                .on_hover_cursor(CursorIcon::Grab)
                .on_hover_text(t::LAYER_DRAG);
            *changed |=
                w::color_button(ui, Vec2::splat(w::BADGE), &mut layer.color, t::LAYER_COLOR);

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let first = i == 0;
                let tip = if first {
                    t::LAYER_KEEP_FIRST
                } else {
                    t::LAYER_DELETE
                };
                if w::row_icon(ui, &ui_icons::TRASH, tip, false, !first).clicked() {
                    ask = Some(Ask::Delete);
                }
                if w::row_icon(ui, &ui_icons::COPY, t::LAYER_DUPLICATE, false, true).clicked() {
                    ask = Some(Ask::Duplicate);
                }
                let (icon, tip) = if layer.locked {
                    (&ui_icons::LOCK, t::LAYER_UNLOCK)
                } else {
                    (&ui_icons::UNLOCK, t::LAYER_LOCK)
                };
                if w::row_icon(ui, icon, tip, layer.locked, true).clicked() {
                    layer.locked = !layer.locked;
                    *changed = true;
                }
                let (icon, tip) = if layer.visible {
                    (&ui_icons::EYE, t::LAYER_HIDE)
                } else {
                    (&ui_icons::EYE_OFF, t::LAYER_SHOW)
                };
                if w::row_icon(ui, icon, tip, !layer.visible, true).clicked() {
                    layer.visible = !layer.visible;
                    *changed = true;
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    self.name(ui, layer, i, changed);
                });
            });
        });
        ask
    }

    fn name(&mut self, ui: &mut Ui, layer: &mut Layer, i: usize, changed: &mut bool) {
        if self.renaming != Some(i) {
            let label = egui::Label::new(RichText::new(&layer.name).size(BODY))
                .truncate()
                .sense(Sense::click());
            if ui.add(label).on_hover_text(t::LAYER_RENAME).clicked() {
                self.renaming = Some(i);
                self.focus = true;
            }
            return;
        }
        let width = ui.available_width();
        let response = w::field(ui, &mut layer.name, width, true);
        if std::mem::take(&mut self.focus) {
            response.request_focus();
        } else if !response.has_focus() {
            self.renaming = None;
            if layer.name.trim().is_empty() {
                layer.name = format!("Layer {i}");
            }
            *changed = true;
        }
    }
}

fn opacity_row(ui: &mut Ui, layer: &mut Layer, changed: &mut bool) {
    ui.horizontal(|ui| {
        ui.set_min_height(w::ROW);
        ui.add_space(INDENT);
        w::hint(ui, t::LAYER_OPACITY);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let mut percent = (layer.opacity * 100.0).round();
            let (rect, _) = ui.allocate_exact_size(vec2(44.0, w::ROW), Sense::hover());
            ui.painter().text(
                rect.right_center(),
                egui::Align2::RIGHT_CENTER,
                format!("{percent} %"),
                egui::FontId::proportional(SMALL),
                w::colors(ui).text,
            );
            let width = ui.available_width();
            if w::slider(ui, &mut percent, 5.0..=100.0, width, t::LAYER_OPACITY).changed() {
                layer.opacity = percent / 100.0;
                layer.clamp_opacity();
                *changed = true;
            }
        });
    });
}

/// Tells that the layer is active, or offers to make it so.
fn state_row(ui: &mut Ui, locked: bool, active: bool) -> bool {
    if !active {
        return ui
            .add(PixelButton::new(t::LAYER_SET_ACTIVE).flat())
            .clicked();
    }
    let accent = w::colors(ui).accent;
    let (icon, text) = if locked {
        (&ui_icons::LOCK, t::LAYER_ACTIVE_LOCKED)
    } else {
        (&ui_icons::CARET, t::LAYER_ACTIVE)
    };
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(ICON), Sense::hover());
    icon.paint(ui.painter(), rect.center(), ICON, accent);
    ui.label(RichText::new(text).size(SMALL).color(accent));
    false
}
