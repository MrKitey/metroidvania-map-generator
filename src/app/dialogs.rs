//! Questions asked before losing something: unsaved changes, or the rooms of a layer.

use super::App;
use crate::render::ui_icons::{self, ICON};
use crate::render::widgets::{self as w, PixelButton};
use crate::render::{SCRIM, tokens};
use crate::text::dialogs as t;
use egui::{Align, Context, FontId, Frame, Id, Layout, Margin, Modal, RichText, Ui, vec2};
use std::path::PathBuf;

const WIDTH: f32 = 480.0;
const TEXT: f32 = 16.0;

/// Action that replaces or closes the open project.
pub(super) enum After {
    New,
    /// Pick a project file, then open it.
    Load,
    Open(PathBuf),
    Quit,
}

pub(super) enum Dialog {
    /// The project has unsaved changes.
    Discard(After),
    /// The layer at this index still has rooms.
    DeleteLayer(usize),
}

enum Answer {
    Cancel,
    /// Goes on and loses what the dialog warned about.
    Accept,
    SaveFirst,
}

impl App {
    /// Runs `after`, or asks first when the project has unsaved changes.
    pub(super) fn leave_project(&mut self, ctx: &Context, after: After, now: f64) {
        if self.session.dirty {
            self.dialog = Some(Dialog::Discard(after));
        } else {
            self.run_after(ctx, after, now);
        }
    }

    fn run_after(&mut self, ctx: &Context, after: After, now: f64) {
        match after {
            After::New => self.new_project(now),
            After::Load => self.load_project(),
            After::Open(path) => self.load_path(path),
            After::Quit => {
                self.quitting = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    /// Keeps the window open while there are unsaved changes, and asks what to do.
    pub(super) fn guard_close(&mut self, ctx: &Context) {
        if self.quitting || !self.session.dirty || !ctx.input(|i| i.viewport().close_requested()) {
            return;
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        self.dialog = Some(Dialog::Discard(After::Quit));
    }

    pub(super) fn draw_dialog(&mut self, ctx: &Context, now: f64) {
        let Some(dialog) = &self.dialog else {
            return;
        };
        let theme = tokens(self.dark);
        let modal = Modal::new(Id::unique("dialog"))
            .backdrop_color(SCRIM)
            .frame(w::block(theme.panel, theme.muted, 8, theme))
            .show(ctx, |ui| {
                ui.set_width(WIDTH.min(ctx.content_rect().width() - 32.0));
                match dialog {
                    Dialog::Discard(after) => self.discard_body(ui, matches!(after, After::Quit)),
                    Dialog::DeleteLayer(layer) => self.delete_body(ui, *layer),
                }
            });
        let answer = if modal.should_close() {
            Some(Answer::Cancel)
        } else {
            modal.inner
        };
        let Some(answer) = answer else {
            return;
        };
        match (self.dialog.take(), answer) {
            (Some(Dialog::Discard(after)), Answer::Accept) => self.run_after(ctx, after, now),
            (Some(Dialog::Discard(after)), Answer::SaveFirst) => {
                // A cancelled or failed save keeps the project open.
                if self.save_project() {
                    self.run_after(ctx, after, now);
                }
            }
            (Some(Dialog::DeleteLayer(layer)), Answer::Accept) => {
                self.push_undo();
                self.layers.remove(layer);
                self.interact.clear();
            }
            _ => {}
        }
    }

    fn discard_body(&self, ui: &mut Ui, quit: bool) -> Option<Answer> {
        let name = &self.session.name;
        let (title, text, anyway, save) = if quit {
            (
                t::QUIT_TITLE,
                t::quit_text(name),
                t::QUIT_ANYWAY,
                t::SAVE_QUIT,
            )
        } else {
            (
                t::LEAVE_TITLE,
                t::leave_text(name),
                t::LEAVE_ANYWAY,
                t::SAVE_LEAVE,
            )
        };
        header(ui, title);
        body(ui, |ui| {
            ui.label(RichText::new(text).font(FontId::proportional(TEXT)));
            buttons(ui, |ui| {
                if main_button(ui, PixelButton::new(save).icon(&ui_icons::SAVE)) {
                    Some(Answer::SaveFirst)
                } else if ui.add(PixelButton::new(anyway)).clicked() {
                    Some(Answer::Accept)
                } else if ui.add(PixelButton::new(t::CANCEL)).clicked() {
                    Some(Answer::Cancel)
                } else {
                    None
                }
            })
        })
    }

    fn delete_body(&self, ui: &mut Ui, layer: usize) -> Option<Answer> {
        let layer = &self.layers.layers()[layer];
        header(ui, &t::delete_layer_title(&layer.name));
        body(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) =
                    ui.allocate_exact_size(vec2(w::SWATCH, w::SWATCH), egui::Sense::hover());
                w::swatch(ui.painter(), rect, layer.color32(), w::colors(ui).muted);
                let text = t::layer_contains(&layer.name, layer.world.rooms.len());
                ui.label(RichText::new(text).size(TEXT));
            });
            ui.label(RichText::new(t::DELETE_LAYER_NOTE).size(TEXT));
            buttons(ui, |ui| {
                let delete = PixelButton::new(t::DELETE_LAYER).icon(&ui_icons::TRASH);
                if main_button(ui, PixelButton::new(t::CANCEL)) {
                    Some(Answer::Cancel)
                } else if ui.add(delete).clicked() {
                    Some(Answer::Accept)
                } else {
                    None
                }
            })
        })
    }
}

fn header(ui: &mut Ui, title: &str) {
    let theme = w::colors(ui);
    ui.spacing_mut().item_spacing.y = 0.0;
    Frame::NONE
        .fill(theme.raised)
        .inner_margin(Margin::symmetric(12, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_min_width(ui.available_width());
                let size = vec2(ICON, 32.0);
                let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                ui_icons::WARN.paint(ui.painter(), rect.center(), ICON, theme.accent);
                ui.add(egui::Label::new(RichText::new(title).heading()).truncate());
            });
        });
    w::rule(ui);
}

fn body<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::NONE
        .inner_margin(Margin {
            left: 12,
            right: 12,
            top: 16,
            bottom: 16,
        })
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            content(ui)
        })
        .inner
}

/// Row of buttons on the right. The first one added is the rightmost.
fn buttons(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> Option<Answer>) -> Option<Answer> {
    ui.add_space(4.0);
    let row = vec2(ui.available_width(), 34.0);
    ui.allocate_ui_with_layout(row, Layout::right_to_left(Align::Center), content)
        .inner
}

/// Safe answer of the dialog. It takes the keyboard, so Enter never loses anything.
fn main_button(ui: &mut Ui, button: PixelButton) -> bool {
    let response = ui.add(button.primary());
    if ui.memory(|m| m.focused()).is_none() {
        response.request_focus();
    }
    response.clicked()
}
