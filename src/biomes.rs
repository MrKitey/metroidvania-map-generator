//! Biomes tab: one folding entry per biome, plus add and import.

use crate::biome::{self, Biome, MAX_COUNT, MIN_CORRIDORS};
use crate::common::{Notice, SettingsAction};
use crate::layer::LayerStack;
use crate::render::ui_icons;
use crate::render::widgets::{self as w, Fold, PixelButton};
use crate::text::{biomes, files, rooms, settings as text, status};
use egui::{Id, Ui};

const LABEL_W: f32 = 52.0;
const COUNT_LABEL_W: f32 = 108.0;

pub struct BiomesTab {
    /// Message to show over the map, taken by the app each frame.
    pub notice: Option<Notice>,
}

impl BiomesTab {
    pub fn new() -> BiomesTab {
        BiomesTab { notice: None }
    }

    /// Returns the imported biomes, applied by the app after an undo snapshot.
    pub fn draw(
        &mut self,
        ui: &mut Ui,
        biomes_list: &mut Vec<Biome>,
        layers: &mut LayerStack,
    ) -> Option<SettingsAction> {
        let mut action = None;
        let mut remove = None;
        let mut changed = false;
        let last = biomes_list.len() <= 1;

        for (i, b) in biomes_list.iter_mut().enumerate() {
            if i > 0 {
                w::rule(ui);
            }
            let fold = Fold {
                label: &b.name,
                pixel: false,
                note: "",
                lead: w::SWATCH,
                default_open: false,
            }
            .show(ui, Id::unique(("biome", i)));
            w::swatch(ui.painter(), fold.lead, b.fill, w::colors(ui).muted);
            if !fold.open {
                continue;
            }
            // A room of any layer may use the biome, not only the active one.
            let used = layers.layers().iter().any(|l| l.world.uses_biome(i));
            ui.push_id(i, |ui| {
                w::fold_body(ui, |ui| {
                    ui.horizontal(|ui| {
                        let label = w::label_cell(ui, text::NAME, LABEL_W);
                        let width = ui.available_width();
                        changed |= w::field(ui, &mut b.name, width, true)
                            .labelled_by(label.id)
                            .changed();
                    });
                    changed |= w::color_row(ui, text::COLOR, LABEL_W, &mut b.fill);
                    ui.add_space(4.0);
                    w::hint(ui, &text::per_biome(0, MAX_COUNT));
                    for (name, min, value) in [
                        (rooms::SECRET_ROOMS, 0, &mut b.secrets),
                        (rooms::BOSS_ROOMS, 0, &mut b.bosses),
                        (rooms::SAVE_ROOMS, 0, &mut b.saves),
                        (rooms::PORTAL_ROOMS, 0, &mut b.portals),
                        (rooms::CORRIDORS, MIN_CORRIDORS, &mut b.corridors),
                    ] {
                        changed |= w::count_row(ui, name, COUNT_LABEL_W, value, min..=MAX_COUNT);
                    }
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let mut delete = PixelButton::new(text::DELETE).enabled(!last && !used);
                        if !last && !used {
                            delete = delete.icon(&ui_icons::TRASH);
                        }
                        if ui.add(delete).clicked() {
                            remove = Some(i);
                        }
                        if used {
                            w::hint(ui, text::BIOME_USED);
                        } else if last {
                            w::hint(ui, text::BIOME_LAST);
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
                biomes_list.push(Biome::new(biomes::NEW, 128, 128, 128));
                changed = true;
            }
            let import = PixelButton::new(text::IMPORT).icon(&ui_icons::LOAD);
            if ui.add(import).clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .add_filter(files::JSON_FILTER, &[files::JSON_EXT])
                    .pick_file()
            {
                match biome::read(&path) {
                    // The active layer is rebuilt. The other ones keep their rooms.
                    Ok(list) if list.len() < biomes_needed(layers) => {
                        let detail = status::too_few_biomes(biomes_needed(layers));
                        self.notice = Some(Notice::error(status::IMPORT_FAILED, detail));
                    }
                    Ok(list) => action = Some(SettingsAction::ImportBiomes(list, path)),
                    Err(e) => self.notice = Some(Notice::error(status::IMPORT_FAILED, e)),
                }
            }
        });
        ui.add_space(12.0);

        if let Some(i) = remove {
            biomes_list.remove(i);
            for layer in layers.layers_mut() {
                layer.world.reindex_after_biome_removal(i);
            }
            changed = true;
        }
        if changed && let Err(e) = biome::save(biomes_list) {
            self.notice = Some(Notice::error(status::BIOMES_FAILED, e));
        }
        action
    }
}

/// Smallest biome count that covers the rooms of the inactive layers.
fn biomes_needed(layers: &LayerStack) -> usize {
    layers
        .layers()
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != layers.active())
        .flat_map(|(_, layer)| &layer.world.rooms)
        .map(|room| room.biome + 1)
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::biome::Biome;
    use crate::world::World;

    fn input(time: f64) -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(400.0, 800.0),
            )),
            time: Some(time),
            ..Default::default()
        }
    }

    fn draw(
        ctx: &egui::Context,
        time: f64,
        events: Vec<egui::Event>,
        tab: &mut BiomesTab,
        list: &mut Vec<Biome>,
        layers: &mut LayerStack,
    ) -> egui::FullOutput {
        let mut input = input(time);
        input.events = events;
        ctx.run_ui(input, |ui| {
            tab.draw(ui, list, layers);
        })
    }

    /// Center of a painted string, if that string is on screen.
    fn text_center(output: &egui::FullOutput, text: &str) -> Option<egui::Pos2> {
        fn walk(shape: &egui::Shape, text: &str) -> Option<egui::Pos2> {
            match shape {
                egui::Shape::Text(painted) if painted.galley.job.text == text => {
                    Some(painted.pos + painted.galley.rect.center().to_vec2())
                }
                egui::Shape::Vec(shapes) => shapes.iter().find_map(|shape| walk(shape, text)),
                _ => None,
            }
        }
        output
            .shapes
            .iter()
            .find_map(|clipped| walk(&clipped.shape, text))
    }

    fn shows(output: &egui::FullOutput, text: &str) -> bool {
        text_center(output, text).is_some()
    }

    fn click(pos: egui::Pos2) -> Vec<egui::Event> {
        let button = egui::PointerButton::Primary;
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
            egui::Event::PointerButton {
                pos,
                button,
                pressed: false,
                modifiers: egui::Modifiers::default(),
            },
        ]
    }

    #[test]
    fn renaming_a_biome_keeps_its_section_open() {
        let ctx = egui::Context::default();
        crate::render::install_fonts(&ctx);
        let mut list = vec![Biome::new("Castle", 1, 2, 3)];
        let mut tab = BiomesTab::new();
        let mut layers = LayerStack::from_world(World::default());

        let closed = draw(&ctx, 0.0, Vec::new(), &mut tab, &mut list, &mut layers);
        let header = text_center(&closed, "Castle").unwrap();
        closed.drop_without_applying_deltas();

        draw(&ctx, 0.05, click(header), &mut tab, &mut list, &mut layers)
            .drop_without_applying_deltas();
        let open = draw(&ctx, 1.0, Vec::new(), &mut tab, &mut list, &mut layers);
        let name_visible = shows(&open, text::NAME);
        open.drop_without_applying_deltas();
        assert!(name_visible);

        list[0].name.push('x');
        let renamed = draw(&ctx, 2.0, Vec::new(), &mut tab, &mut list, &mut layers);
        let name_still_visible = shows(&renamed, text::NAME);
        renamed.drop_without_applying_deltas();
        assert!(name_still_visible);
    }

    #[test]
    fn an_import_must_cover_the_biomes_of_the_other_layers() {
        let mut world = World::default();
        world.place_manual(
            (0, 0),
            (1, 1),
            crate::world::RoomKind::Normal,
            None,
            Some(4),
        );
        let mut layers = LayerStack::from_world(world);
        // The active layer is rebuilt by the import, so it needs nothing.
        assert_eq!(biomes_needed(&layers), 0);
        layers.add_empty();
        assert_eq!(biomes_needed(&layers), 5);
    }
}
