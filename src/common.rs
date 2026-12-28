//! Common types used across the application.

use crate::biome::Biome;
use std::fmt::Display;
use std::path::PathBuf;

/// What the panel asks the app to do.
pub enum SettingsAction {
    /// Generate a new map with a fresh seed.
    Regenerate,
    /// Generate a map with this seed.
    UseSeed(u64),
    /// Replace the biomes with the ones read from this file, then generate.
    ImportBiomes(Vec<Biome>, PathBuf),
}

/// Message shown over the map. An error stays until it is closed.
pub struct Notice {
    pub title: String,
    pub detail: String,
    pub error: bool,
}

impl Notice {
    pub fn done(title: impl Into<String>, detail: impl Display) -> Notice {
        Notice {
            title: title.into(),
            detail: detail.to_string(),
            error: false,
        }
    }

    pub fn error(title: impl Into<String>, detail: impl Display) -> Notice {
        Notice {
            title: title.into(),
            detail: detail.to_string(),
            error: true,
        }
    }
}
