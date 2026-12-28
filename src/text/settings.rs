//! Labels and buttons of the side panels. Room names come from `rooms`.

use std::fmt::Display;

pub const WINDOW_TITLE: &str = "Settings";
pub const TAB_SPECIAL_ROOM: &str = "Special rooms";

pub const SEED: &str = "Seed";
pub const USE_SEED: &str = "Use seed";
pub const INVALID_SEED: &str = "A seed is a whole number, digits only.";

pub const ADD: &str = "Add";
pub const IMPORT: &str = "Import";
pub const DELETE: &str = "Delete";
pub const ADD_SIZE: &str = "Add size";
pub const RESET: &str = "Reset";
pub const CHOOSE_FILE: &str = "Choose file";

pub const NAME: &str = "Name";
pub const LABEL: &str = "Label";
pub const COLOR: &str = "Color";
pub const FILL: &str = "Fill";
pub const BORDER: &str = "Border";
pub const WIDTH: &str = "Width";
pub const HEIGHT: &str = "Height";
pub const MINIMUM: &str = "Minimum";
pub const MAXIMUM: &str = "Maximum";
pub const PIXELS: &str = "px";
pub const SECONDS: &str = "s";

pub const SCREEN_SIZE: &str = "Screen size";
pub const ROOMS_PER_BIOME: &str = "Rooms per biome";
pub const NO_LIMIT: &str = "0 means no limit";
pub const AUTOSAVE: &str = "Autosave";
pub const AUTOSAVE_ON: &str = "Save automatically";
pub const AUTOSAVE_DELAY: &str = "Delay";

pub const NEXT_GENERATION: &str = "Applied at the next generation.";

/// Biomes tab.
pub const BIOME_USED: &str = "Used on the map";
pub const BIOME_LAST: &str = "The last biome stays";

/// Special rooms tab.
pub const ICON_SIZE: &str = "Size";
pub const ICON_FORMATS: &str = "png, jpg or svg";
pub const DROP_IMAGE: &str = "Drop an image to replace the icon";
pub const TYPE_LAST: &str = "The last type stays";

/// Rooms tab.
pub const DRAG_ROOM: &str = "Drag a room onto the map";
pub const SIZES: &str = "Sizes";
pub const DELETE_SIZE: &str = "Delete this size";

pub fn range(min: impl Display, max: impl Display) -> String {
    format!("{min} to {max}")
}

pub fn per_biome(min: impl Display, max: impl Display) -> String {
    format!("Per biome, {min} to {max}")
}

pub fn size_range(max: impl Display) -> String {
    format!("Width x Height, 1 to {max}")
}

pub fn bad_sizes(max: impl Display) -> String {
    format!("Sizes go from 1 to {max}. Rows with a refused value are not used.")
}

pub fn out_of_range(
    text: &str,
    min: impl Display,
    max: impl Display,
    kept: impl Display,
) -> String {
    let what = if text.is_empty() {
        "This field is empty".to_owned()
    } else {
        format!("{text} is out of range")
    };
    format!(
        "{what}. Enter a whole number from {min} to {max}. The last valid value, {kept}, stays in use."
    )
}

/// Short form of `out_of_range`, for the status bar.
pub fn enter_range(field: &str, min: impl Display, max: impl Display) -> String {
    format!("{field}: enter {min} to {max}.")
}

pub fn raised_to_min(min: impl Display) -> String {
    format!("Below the minimum. {min} is used.")
}

pub fn pending(n: usize) -> String {
    format!("{} not on the map yet", super::hud::count(n, "change"))
}
