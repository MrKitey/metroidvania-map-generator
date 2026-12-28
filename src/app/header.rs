//! Header bar: project on the left, map actions in the middle, display on the right.

use super::App;
use super::dialogs::After;
use crate::common::SettingsAction;
use crate::export::{self, MapData};
use crate::layout::Layout;
use crate::project;
use crate::render::ui_icons;
use crate::render::widgets::{self as w, PixelButton};
use crate::render::{BODY, LABEL, SMALL, pixel_font, text_width, tokens};
use crate::storage;
use crate::text::hud as t;
use egui::{
    Align, Context, FontId, Frame, Margin, Popup, RichText, Role, Sense, Stroke, StrokeKind,
    TextEdit, Ui, Vec2, WidgetInfo, pos2, vec2,
};

pub(super) const HEADER_H: f32 = 52.0;
const GAP: f32 = 8.0;
/// Below this width, Regenerate Map and Export only show their icon.
const COMPACT_W: f32 = 1150.0;
/// Room for the project name before it is cut.
const NAME_MIN: f32 = 60.0;
const NAME_MAX: f32 = 320.0;
const NAME_EDIT: f32 = 200.0;
const RECENT_W: f32 = 360.0;
const RECENT_ROW: f32 = 48.0;

/// Width of a row of buttons.
fn row_width(ctx: &Context, buttons: &[PixelButton]) -> f32 {
    let widths: f32 = buttons.iter().map(|b| b.size(ctx).x).sum();
    widths + GAP * buttons.len().saturating_sub(1) as f32
}

impl App {
    pub(super) fn draw_header(&mut self, ui: &mut Ui, now: f64) {
        let ctx = ui.ctx().clone();
        let compact = ui.available_width() < COMPACT_W;
        let action = |label, icon| {
            if compact {
                PixelButton::square(icon, label)
            } else {
                PixelButton::new(label).icon(icon)
            }
        };
        let map_buttons = [
            PixelButton::square(&ui_icons::UNDO, t::UNDO_TIP).enabled(!self.undo.is_empty()),
            action(t::REGENERATE, &ui_icons::DICE).primary(),
            action(t::EXPORT, &ui_icons::EXPORT),
        ];
        let theme_tip = if self.dark {
            t::THEME_TO_LIGHT
        } else {
            t::THEME_TO_DARK
        };
        let view_buttons = [
            PixelButton::new(t::TOOLS).on(self.tools.open),
            PixelButton::new(t::LAYER_FRAMES)
                .tip(t::FRAMES_TIP)
                .on(self.layer_frames),
            PixelButton::new(t::GRID).tip(t::GRID_TIP).on(self.grid),
            PixelButton::square(&ui_icons::CENTER, t::CENTER_TIP),
            PixelButton::square(&ui_icons::GEAR, t::SETTINGS_TIP).on(self.settings.open),
            PixelButton::square(&ui_icons::SUN, theme_tip),
            PixelButton::square(&ui_icons::HELP, t::SHORTCUTS).on(self.help_open),
        ];
        let (map_w, view_w) = (
            row_width(&ctx, &map_buttons),
            row_width(&ctx, &view_buttons),
        );

        let bar = ui.max_rect();
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            self.recent_menu(ui, now);
            if ui.add(PixelButton::new(t::NEW)).clicked() {
                self.leave_project(&ctx, After::New, now);
            }
            if ui.add(PixelButton::new(t::LOAD)).clicked() {
                self.leave_project(&ctx, After::Load, now);
            }
            let save = PixelButton::new(t::SAVE).icon(&ui_icons::SAVE);
            if ui.add(save).clicked() {
                self.save_project();
            }
            let left = bar.max.x - ui.cursor().min.x - map_w - view_w - 3.0 * GAP;
            self.project_name(ui, left);

            // The free space is shared on both sides of the map actions.
            let free = bar.max.x - ui.cursor().min.x - map_w - view_w - GAP;
            let space = (free / 2.0).max(0.0).floor();
            ui.add_space(space);
            let clicked = map_buttons.map(|button| ui.add(button).clicked());
            ui.add_space(space);
            match clicked {
                [true, _, _] => self.undo_edit(),
                [_, true, _] => self.apply_action(SettingsAction::Regenerate),
                [_, _, true] => self.export(),
                _ => {}
            }

            let clicked = view_buttons.map(|button| ui.add(button).clicked());
            for (i, _) in clicked.iter().enumerate().filter(|(_, clicked)| **clicked) {
                match i {
                    0 => self.tools.open = !self.tools.open,
                    1 => self.layer_frames = !self.layer_frames,
                    2 => self.grid = !self.grid,
                    3 => self.fit = true,
                    4 => self.settings.open = !self.settings.open,
                    5 => self.toggle_theme(&ctx),
                    _ => self.help_open = !self.help_open,
                }
            }
        });
    }

    /// Project name, edited on click, then whether it is saved. `room` is the free width.
    fn project_name(&mut self, ui: &mut Ui, room: f32) {
        let theme = w::colors(ui);
        let state = if self.session.dirty {
            t::MODIFIED
        } else {
            t::SAVED
        };
        let state_w = text_width(ui.ctx(), state, FontId::proportional(SMALL)) + 8.0 + 2.0 * GAP;
        let show_state = room >= NAME_MIN + state_w;
        let limit = if show_state { room - state_w } else { room }.clamp(40.0, NAME_MAX);
        let font = pixel_font(LABEL);
        if self.session.renaming {
            let edit = TextEdit::singleline(&mut self.session.name).font(font);
            let response = w::field_edit(ui, edit, limit.min(NAME_EDIT), true);
            if self.session.rename_focus {
                response.request_focus();
                self.session.rename_focus = false;
            } else if response.lost_focus() {
                self.session.finish_rename(self.seed);
            }
        } else {
            let name = w::line(
                ui.painter(),
                &self.session.name,
                font,
                theme.text,
                limit - 20.0,
            );
            let size = vec2(name.size().x + 20.0, 32.0);
            let (rect, response) = ui.allocate_exact_size(size, Sense::click());
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &self.session.name));
            if response.hovered() || response.has_focus() {
                let color = if response.has_focus() {
                    theme.accent
                } else {
                    theme.muted
                };
                ui.painter().rect_stroke(
                    rect,
                    0.0,
                    Stroke::new(w::BORDER, color),
                    StrokeKind::Inside,
                );
            }
            w::put_line(
                ui.painter(),
                pos2(rect.min.x + 10.0, rect.center().y),
                name,
                theme.text,
            );
            if response.on_hover_text(t::RENAME_TIP).clicked() {
                self.session.start_rename();
            }
        }
        if !show_state {
            return;
        }
        if self.session.dirty {
            w::mark(ui);
            ui.label(RichText::new(state).size(SMALL).color(theme.accent));
        } else {
            w::hint(ui, state);
        }
    }

    fn recent_menu(&mut self, ui: &mut Ui, now: f64) {
        let id = ui.scope_id().with("recent-open");
        let open = ui.data(|d| d.get_temp(id)).unwrap_or(false);
        let button = ui.add(PixelButton::new(t::RECENT).on(open));
        let theme = tokens(self.dark);
        let mut after = None;
        let popup = Popup::menu(&button)
            .gap(6.0)
            .width(RECENT_W)
            .frame(w::block(theme.panel, theme.muted, 4, theme).inner_margin(Margin::same(4)))
            .show(|ui| {
                ui.set_width(RECENT_W - 12.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                after = self.recent_entries(ui);
                if after.is_some() {
                    ui.close();
                }
            });
        ui.data_mut(|d| d.insert_temp(id, popup.is_some()));
        if let Some(after) = after {
            self.leave_project(ui.ctx(), after, now);
        }
    }

    fn recent_entries(&self, ui: &mut Ui) -> Option<After> {
        let entries = project::read_recent(&storage::app_dir());
        if entries.is_empty() {
            return Frame::NONE
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    w::section(ui, t::NO_RECENT);
                    w::hint(ui, t::NO_RECENT_HINT);
                    let load = PixelButton::new(t::LOAD_PROJECT).icon(&ui_icons::LOAD);
                    ui.add(load).clicked().then_some(After::Load)
                })
                .inner;
        }
        let mut after = None;
        for entry in entries {
            let current = self.session.is_open(&entry.path);
            if recent_row(ui, &entry, current) {
                after = Some(After::Open(entry.path));
            }
        }
        after
    }

    pub(super) fn export(&mut self) {
        let settings = self.settings.settings();
        let layout = Layout::new(self.settings.viewport());
        let map = MapData {
            seed: self.seed,
            cells: self.cells,
            settings: &settings,
            layers: &self.layers,
            only_layer: None,
            biomes: &self.biomes,
            special: &self.special,
            layout: &layout,
        };
        if let Some(notice) = export::save_with_dialog(&map) {
            self.session.notify(notice);
        }
    }
}

/// Name and date on the first line, path on the second. Returns true when clicked.
fn recent_row(ui: &mut Ui, entry: &project::RecentEntry, current: bool) -> bool {
    let theme = w::colors(ui);
    let size = Vec2::new(ui.available_width(), RECENT_ROW);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let path = entry.path.display().to_string();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &entry.name));
    let painter = ui.painter();
    if response.hovered() || response.has_focus() {
        painter.rect(
            rect,
            0.0,
            theme.raised,
            Stroke::new(w::BORDER, theme.muted),
            StrokeKind::Inside,
        );
    }
    let inner = rect.shrink2(vec2(14.0, 4.0));
    let small = FontId::proportional(SMALL);
    let (first, second) = (inner.min.y + 11.0, inner.max.y - 9.0);
    let date = painter.text(
        pos2(inner.max.x, first),
        egui::Align2([Align::Max, Align::Center]),
        entry.date(),
        small.clone(),
        theme.muted,
    );
    let (name, color) = if current {
        (t::open_project(&entry.name), theme.accent)
    } else {
        (entry.name.clone(), theme.text)
    };
    let width = date.min.x - 8.0 - inner.min.x;
    let name = w::line(painter, &name, FontId::proportional(BODY), color, width);
    w::put_line(painter, pos2(inner.min.x, first), name, color);
    let line = w::line(painter, &path, small, theme.muted, inner.width());
    w::put_line(painter, pos2(inner.min.x, second), line, theme.muted);
    response.on_hover_text(path).clicked()
}
