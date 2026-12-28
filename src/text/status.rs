//! Results of the file actions, shown as messages over the map.

use std::fmt::Display;

pub const NO_VALID_ICON: &str = "No valid special room icon";
pub const BAD_VERSION: &str = "Unsupported project version";
pub const EMPTY_MAP: &str = "Empty map";
pub const EMPTY_ROOM: &str = "Empty room";
pub const OVERLAP: &str = "Rooms overlap";
pub const BAD_INDEX: &str = "Invalid project index";

pub const PROJECT_SAVED: &str = "Project saved";
pub const PROJECT_LOADED: &str = "Project loaded";
pub const MAP_EXPORTED: &str = "Map exported";
pub const BIOMES_IMPORTED: &str = "Biomes imported";

pub const SAVE_FAILED: &str = "Could not save the project";
pub const EXPORT_FAILED: &str = "Could not export the map";
pub const SETTINGS_FAILED: &str = "Could not save the settings";
pub const BIOMES_FAILED: &str = "Could not save the biomes";
pub const ICONS_FAILED: &str = "Could not save the special rooms";
pub const IMAGE_FAILED: &str = "Could not use this image";
pub const IMPORT_FAILED: &str = "Could not import the biomes";
pub const DROP_FAILED: &str = "Could not open this file";

pub const NOT_MMG: &str = "It is not a project file.";
pub const MISSING: &str = "The file was moved or deleted.";

pub fn load_failed(name: impl Display) -> String {
    format!("Could not load {name}")
}

pub fn too_few_biomes(needed: usize) -> String {
    format!("Rooms of the other layers need at least {needed} biomes.")
}
