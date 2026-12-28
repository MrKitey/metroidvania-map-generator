//! Questions asked before losing something.

use super::hud::rooms;

pub const CANCEL: &str = "Cancel";

pub const QUIT_TITLE: &str = "Save before quitting?";
pub const QUIT_ANYWAY: &str = "Quit without saving";
pub const SAVE_QUIT: &str = "Save and quit";

pub const LEAVE_TITLE: &str = "Save this project first?";
pub const LEAVE_ANYWAY: &str = "Do not save";
pub const SAVE_LEAVE: &str = "Save and continue";

pub const DELETE_LAYER: &str = "Delete layer and rooms";
pub const DELETE_LAYER_NOTE: &str = "They are deleted with the layer. Other layers do not change.";

pub fn quit_text(project: &str) -> String {
    format!("“{project}” has changes that are not saved. If you quit now, you lose them.")
}

pub fn leave_text(project: &str) -> String {
    format!("“{project}” has changes that are not saved. If you continue, you lose them.")
}

pub fn delete_layer_title(layer: &str) -> String {
    format!("Delete {layer}?")
}

pub fn layer_contains(layer: &str, n: usize) -> String {
    format!("{layer} contains {}.", rooms(n))
}
