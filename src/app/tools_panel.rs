//! Tools panel: Layers, Rooms, Biomes and Special rooms.

use super::App;
use super::dialogs::Dialog;
use super::layers_panel::LayersTab;
use crate::layout::Layout;
use crate::render::{self, widgets as w};
use crate::text;
use egui::{Frame, Margin, ScrollArea, Ui};

/// Which page the Tools panel shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ToolsTab {
    Layers,
    Rooms,
    Biomes,
    Special,
}

const TABS: [(ToolsTab, &str); 4] = [
    (ToolsTab::Layers, text::hud::LAYERS),
    (ToolsTab::Rooms, text::rooms::ROOMS),
    (ToolsTab::Biomes, text::hud::BIOMES),
    (ToolsTab::Special, text::settings::TAB_SPECIAL_ROOM),
];

/// Open flag and the page remembered while the panel is closed.
pub(super) struct Tools {
    pub open: bool,
    pub tab: ToolsTab,
    layers_tab: LayersTab,
}

impl Tools {
    pub(super) fn new() -> Tools {
        Tools {
            open: true,
            tab: ToolsTab::Layers,
            layers_tab: LayersTab::default(),
        }
    }

    /// Special rooms can take a dropped image only while that tab is open.
    pub(super) fn special_open(&self) -> bool {
        self.open && self.tab == ToolsTab::Special
    }
}

impl App {
    /// Draws the Tools heading, the tabs and the current page.
    pub(super) fn draw_tools_body(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing.y = 0.0;
        Frame::NONE
            .inner_margin(Margin {
                left: 12,
                right: 12,
                top: 10,
                bottom: 8,
            })
            .show(ui, |ui| ui.heading(text::hud::TOOLS));
        w::tabs(ui, &mut self.tools.tab, &TABS);
        let margin = if self.tools.tab == ToolsTab::Layers {
            12
        } else {
            8
        };
        ScrollArea::vertical()
            .id_salt(self.tools.tab as usize)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                Frame::NONE
                    .inner_margin(Margin::symmetric(margin, 8))
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        self.draw_tool_tab(ui);
                    });
            });
    }

    fn draw_tool_tab(&mut self, ui: &mut Ui) {
        match self.tools.tab {
            ToolsTab::Rooms => {
                let sizes = self.settings.sizes();
                let layout = Layout::new(self.settings.viewport());
                let fields = self.settings.size_lists_mut();
                let (started, changed) = render::draw_room_list(ui, &sizes, &layout, fields);
                if changed {
                    self.settings.save_settings();
                }
                if let Some((choice, size)) = started {
                    self.interact.start_placing(choice, size);
                }
            }
            ToolsTab::Biomes => {
                if let Some(action) = self.biomes_tab.draw(ui, &mut self.biomes, &mut self.layers) {
                    self.apply_action(action);
                }
            }
            ToolsTab::Layers => {
                let mut history = super::History {
                    undo: &mut self.undo,
                    seed: self.seed,
                    cells: self.cells,
                    biomes: &self.biomes,
                    generated: &self.generated,
                };
                let action = self
                    .tools
                    .layers_tab
                    .draw(ui, &mut self.layers, &mut history);
                if action.changed {
                    self.interact.clear();
                }
                if let Some(layer) = action.confirm_delete {
                    self.dialog = Some(Dialog::DeleteLayer(layer));
                }
            }
            ToolsTab::Special => {
                self.icons_tab
                    .draw(ui, &mut self.special, &mut self.layers, &mut self.icons);
            }
        }
    }
}
