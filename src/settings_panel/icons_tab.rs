//! Special rooms tab: CRUD for icon definitions.

use crate::common::Notice;
use crate::icon_lib::{self, IconDef};
use crate::icons::Icons;
use crate::layer::LayerStack;
use crate::render::ui_icons;
use crate::render::widgets::{self as w, Fold, PixelButton};
use crate::settings::{MAX_ICON_SIZE, MIN_ICON_SIZE, clamp_icon_size};
use crate::text::{files, settings as text, status};
use egui::{Id, Ui, Vec2};
use std::path::{Path, PathBuf};

const LABEL_W: f32 = 52.0;
const PREVIEW: f32 = 64.0;
const DROP_H: f32 = 52.0;

pub struct IconsTab {
    /// Message to show over the map, taken by the app each frame.
    pub notice: Option<Notice>,
    /// Entry opened last. It receives a dropped image.
    target: Option<String>,
}

impl IconsTab {
    pub fn new() -> IconsTab {
        IconsTab {
            notice: None,
            target: None,
        }
    }

    /// Index of the entry that receives a dropped image: the one opened last, or the end.
    fn drop_target(&self, list: &[IconDef]) -> usize {
        self.target
            .as_ref()
            .and_then(|id| list.iter().position(|d| d.id == *id))
            .unwrap_or(list.len().saturating_sub(1))
    }

    fn report(&mut self, result: Result<PathBuf, Box<dyn std::error::Error>>) {
        if let Err(e) = result {
            self.notice = Some(Notice::error(status::ICONS_FAILED, e));
        }
    }

    pub fn draw(
        &mut self,
        ui: &mut Ui,
        list: &mut Vec<IconDef>,
        layers: &mut LayerStack,
        icons: &mut Icons,
    ) {
        let mut remove = None;
        let mut changed = false;
        let mut reload = None;
        let can_delete = list.len() > 1;

        for i in 0..list.len() {
            if i > 0 {
                w::rule(ui);
            }
            let fold = Fold {
                label: &list[i].label,
                pixel: false,
                note: "",
                lead: w::BADGE,
                default_open: false,
            }
            .show(ui, Id::unique(("special-room", &list[i].id)));
            w::badge(ui.painter(), fold.lead, &list[i], icons);
            if fold.just_opened {
                self.target = Some(list[i].id.clone());
            }
            if !fold.open {
                continue;
            }
            let droppable = i == self.drop_target(list);
            let def = &mut list[i];
            ui.push_id(def.id.clone(), |ui| {
                w::fold_body(ui, |ui| {
                    ui.horizontal(|ui| {
                        let label = w::label_cell(ui, text::LABEL, LABEL_W);
                        let width = ui.available_width();
                        changed |= w::field(ui, &mut def.label, width, true)
                            .labelled_by(label.id)
                            .changed();
                    });
                    changed |= w::color_row(ui, text::FILL, LABEL_W, &mut def.fill);
                    changed |= w::color_row(ui, text::BORDER, LABEL_W, &mut def.border);

                    ui.horizontal_top(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::splat(PREVIEW), egui::Sense::hover());
                        w::badge(ui.painter(), rect, def, icons);
                        ui.vertical(|ui| {
                            let choose = PixelButton::new(text::CHOOSE_FILE).icon(&ui_icons::LOAD);
                            if ui.add(choose).clicked()
                                && let Some(path) = rfd::FileDialog::new()
                                    .add_filter(files::IMAGE_FILTER, files::IMAGE_EXTS)
                                    .pick_file()
                            {
                                match apply_image(def, &path) {
                                    Ok(()) => reload = Some(i),
                                    Err(e) => {
                                        self.notice = Some(Notice::error(status::IMAGE_FAILED, e))
                                    }
                                }
                            }
                            w::hint(ui, text::ICON_FORMATS);
                        });
                    });
                    if droppable {
                        w::drop_zone(ui, text::DROP_IMAGE, DROP_H);
                    }
                    if w::count_row(
                        ui,
                        text::ICON_SIZE,
                        LABEL_W,
                        &mut def.size,
                        MIN_ICON_SIZE..=MAX_ICON_SIZE,
                    ) {
                        def.size = clamp_icon_size(def.size);
                        changed = true;
                    }
                    w::hint(ui, &text::range(MIN_ICON_SIZE, MAX_ICON_SIZE));
                    ui.horizontal(|ui| {
                        let delete = PixelButton::new(text::DELETE)
                            .icon(&ui_icons::TRASH)
                            .enabled(can_delete);
                        if ui.add(delete).clicked() {
                            remove = Some(i);
                        }
                        if !can_delete {
                            w::hint(ui, text::TYPE_LAST);
                        }
                    });
                });
            });
        }
        w::rule(ui);
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            let add = PixelButton::new(text::ADD).icon(&ui_icons::PLUS);
            if ui.add(add).clicked() {
                list.push(icon_lib::new_blank(list));
                changed = true;
            }
        });

        if let Some(i) = reload {
            icons.reload(&list[i]);
            changed = true;
        }
        if let Some(i) = remove {
            let removed = list.remove(i);
            let valid: Vec<String> = list.iter().map(|d| d.id.clone()).collect();
            for layer in layers.layers_mut() {
                layer.world.clear_missing_icons(&valid);
            }
            let _ = std::fs::remove_file(removed.abs_path());
            changed = true;
        }
        if changed {
            icons.sync(list);
            self.report(icon_lib::save(list));
        }
        ui.add_space(12.0);
    }

    /// Applies a dropped image when this tab is open.
    /// Returns true when a drop was handled, so the project opener should skip.
    pub fn handle_drops(
        &mut self,
        dropped: &[PathBuf],
        list: &mut Vec<IconDef>,
        icons: &mut Icons,
    ) -> bool {
        let Some(path) = dropped.iter().find(|p| icon_lib::is_image_path(p)) else {
            return false;
        };
        if list.is_empty() {
            list.push(icon_lib::new_blank(list));
        }
        let idx = self.drop_target(list);
        match apply_image(&mut list[idx], path) {
            Ok(()) => {
                icons.reload(&list[idx]);
                self.report(icon_lib::save(list));
            }
            Err(e) => self.notice = Some(Notice::error(status::IMAGE_FAILED, e)),
        }
        true
    }
}

fn apply_image(def: &mut IconDef, src: &Path) -> Result<(), Box<dyn std::error::Error>> {
    def.file = icon_lib::import_file(&def.id, src)?;
    Ok(())
}
