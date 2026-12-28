//! Header, palette, layers, status bar, shortcuts and the labels drawn over the map.

use std::fmt::Display;

/// One block of the shortcuts window, as (key, action) rows.
pub struct ShortcutGroup {
    pub title: &'static str,
    pub note: &'static str,
    pub rows: &'static [(&'static str, &'static str)],
}

pub const SHORTCUTS: &str = "Shortcuts";
/// The two columns of the shortcuts window.
pub const SHORTCUT_COLUMNS: [&[ShortcutGroup]; 2] = [
    &[
        ShortcutGroup {
            title: "Project",
            note: "",
            rows: &[
                ("Ctrl+N", "New project"),
                ("Ctrl+O", "Load project"),
                ("Ctrl+S", "Save project"),
                ("Ctrl+Z", "Undo"),
            ],
        },
        ShortcutGroup {
            title: "View",
            note: "",
            rows: &[
                ("Wheel", "Zoom"),
                ("Middle drag", "Pan"),
                ("C", "Recenter"),
                ("G", "Grid"),
                ("F", "Layer frames"),
            ],
        },
        ShortcutGroup {
            title: "Panels",
            note: "",
            rows: &[
                ("L", "Rooms"),
                ("M", "Biomes"),
                ("Tab", "Settings"),
                ("Esc", "Quit, asks to save"),
            ],
        },
    ],
    &[
        ShortcutGroup {
            title: "Edit",
            note: "",
            rows: &[
                ("Drag from Rooms", "Place a room"),
                ("Left drag", "Move room or group"),
                ("Left drag empty", "Select rooms"),
                ("Click biome", "Paint rooms"),
                ("Drag legend icon", "Set room type"),
                ("Del or Backspace", "Delete rooms"),
            ],
        },
        ShortcutGroup {
            title: "Hovered room",
            note: "Off while Settings is open",
            rows: &[
                ("B", "Boss room"),
                ("S", "Save room"),
                ("H", "Secret room"),
                ("P", "Portal room"),
            ],
        },
    ],
];

pub const RECENT: &str = "Recent";
pub const NEW: &str = "New";
pub const LOAD: &str = "Load";
pub const SAVE: &str = "Save";
pub const REGENERATE: &str = "Regenerate Map";
pub const EXPORT: &str = "Export";
pub const TOOLS: &str = "Tools";
pub const LAYER_FRAMES: &str = "Frames";
pub const GRID: &str = "Grid";
pub const MODIFIED: &str = "Modified";
pub const SAVED: &str = "Saved";

/// Hover texts of the header.
pub const RENAME_TIP: &str = "Click to rename the project";
pub const UNDO_TIP: &str = "Undo (Ctrl+Z)";
pub const FRAMES_TIP: &str = "Layer borders and names (F)";
pub const GRID_TIP: &str = "Cell grid (G)";
pub const CENTER_TIP: &str = "Recenter (C)";
pub const SETTINGS_TIP: &str = "Settings (Tab)";
pub const THEME_TO_LIGHT: &str = "Light mode";
pub const THEME_TO_DARK: &str = "Dark mode";

pub const NO_RECENT: &str = "No recent project";
pub const NO_RECENT_HINT: &str = "Projects you save or load appear here.";
pub const LOAD_PROJECT: &str = "Load a project";

/// Entry of the recent list that is already open.
pub fn open_project(name: &str) -> String {
    format!("{name} (open)")
}

pub const CLOSE: &str = "Close";

/// Layers tab.
pub const BIOMES: &str = "Biomes";
pub const LAYERS: &str = "Layers";
pub const LAYER_ADD: &str = "Add layer";
pub const LAYER_DRAG: &str = "Drag to reorder";
pub const LAYER_COLOR: &str = "Layer color";
pub const LAYER_RENAME: &str = "Click to rename";
pub const LAYER_HIDE: &str = "Hide layer";
pub const LAYER_SHOW: &str = "Show layer";
pub const LAYER_LOCK: &str = "Lock layer";
pub const LAYER_UNLOCK: &str = "Unlock layer";
pub const LAYER_DUPLICATE: &str = "Duplicate layer";
pub const LAYER_DELETE: &str = "Delete layer";
pub const LAYER_KEEP_FIRST: &str = "The first layer cannot be deleted";
pub const LAYER_OPACITY: &str = "Opacity";
pub const LAYER_ACTIVE: &str = "Active layer: edits go here";
pub const LAYER_ACTIVE_LOCKED: &str = "Active, but locked";
pub const LAYER_SET_ACTIVE: &str = "Make active";

/// Palette over the map.
pub const PALETTE: &str = "Palette";
pub const PALETTE_FOLD: &str = "Fold the palette";
pub const PALETTE_UNFOLD: &str = "Unfold the palette";
pub const PAINT_BIOME: &str = "Paint biome";
pub const PAINT_HINT: &str = "Click, then paint rooms";
pub const PAINT_STOP_HINT: &str = "Click again to stop";
pub const MARK_ROOM: &str = "Mark room";
pub const MARK_HINT: &str = "Drag onto a room";
pub const KEYS_OFF: &str = "B, S, H, P are off while Settings is open";

/// Names of the built-in room types.
pub const LEGEND_BOSS: &str = "Boss";
pub const LEGEND_SAVE: &str = "Save";
pub const LEGEND_SECRET: &str = "Secret";
pub const LEGEND_PORTAL: &str = "Portal";

/// Banner of the biome brush.
pub const PAINTING: &str = "Painting";
pub const STOP_PAINTING: &str = "Stop painting";

pub fn painting_on(layer: &str, locked: bool) -> String {
    if locked {
        format!("on {layer}. It is locked, unlock it to paint.")
    } else {
        format!("on {layer}. Click or drag over rooms.")
    }
}

/// Labels next to the cursor.
pub const PLACE_FREE: &str = "Free. Release to place.";
pub const DROP_FREE: &str = "Free. Release to drop.";
pub const OCCUPIED: &str = "Occupied. Move to an empty spot.";

pub fn paint_change(from: &str, to: &str) -> String {
    format!("{from} to {to}")
}

pub fn paint_same(biome: &str) -> String {
    format!("Already {biome}")
}

/// Room name in the tooltip.
pub const CORRIDOR: &str = "Corridor";
pub const BOSS_SUFFIX: &str = " (boss)";
pub const SAVE_SUFFIX: &str = " (save)";

pub fn secret_room(biome: &str) -> String {
    format!("{biome} (secret)")
}

pub fn portal_room(biome: &str) -> String {
    format!("{biome} (portal)")
}

/// Size of a room in cells, then in pixels.
pub fn room_size((w, h): (u32, u32), (px_w, px_h): (u32, u32)) -> String {
    format!("{w}x{h}, {px_w}x{px_h} px")
}

/// Size in cells and position in pixels of the room being placed or moved.
pub fn ghost_label(w: u32, h: u32, x: impl Display, y: impl Display) -> String {
    format!("{w}x{h} at {x}, {y} px")
}

/// Generation refused on a locked layer.
pub const NOTHING_GENERATED: &str = "Nothing was generated.";

pub fn locked(layer: &str) -> String {
    format!("{layer} is locked")
}

pub fn unlock(layer: &str) -> String {
    format!("Unlock {layer}")
}

/// Status bar.
pub const SEED: &str = "Seed";
pub const COPY_SEED: &str = "Copy the seed";
pub const MODE_SELECT: &str = "Mode: Select";
pub const UNSAVED_AUTOSAVE: &str = "Unsaved changes. Autosave is on.";
pub const UNSAVED: &str = "Unsaved changes.";

/// `1 room`, `2 rooms`.
pub fn rooms(n: usize) -> String {
    count(n, "room")
}

pub fn count(n: usize, noun: &str) -> String {
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}

pub fn active_layer(layer: &str, locked: bool) -> String {
    format!("{layer} active{}", if locked { ", locked" } else { "" })
}

pub fn zoom(percent: impl Display) -> String {
    format!("Zoom {percent} %")
}

pub fn mode_paint(biome: &str) -> String {
    format!("Mode: Paint {biome}")
}

pub fn mode_place(w: u32, h: u32) -> String {
    format!("Mode: Place {w}x{h}")
}

pub fn mode_mark(kind: &str) -> String {
    format!("Mode: Mark {kind}")
}

pub fn mode_move(n: usize) -> String {
    format!("Mode: Move {}", rooms(n))
}

pub fn selected(n: usize) -> String {
    format!("{} selected", rooms(n))
}

pub fn pending(n: usize) -> String {
    let verb = if n == 1 { "applies" } else { "apply" };
    format!("{} {verb} at the next generation.", count(n, "setting"))
}

pub fn not_generated(layer: &str) -> String {
    format!("Nothing generated. {layer} is locked.")
}
