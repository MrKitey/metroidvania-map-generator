//! Settings fields kept as raw text, and their validation.

use crate::settings::{
    DEFAULT_BOSS_SIZES, DEFAULT_CORRIDOR_SIZES, DEFAULT_ROOM_SIZES, MAX_AUTOSAVE_SECS,
    MIN_AUTOSAVE_SECS, Settings,
};
use crate::text::settings as text;
use crate::world::Sizes;

/// Upper bound of the minimum, to keep generation fast.
const MAX_MIN_ROOMS: u64 = 50;
/// Upper bound of the maximum. A map never holds that many rooms per biome.
const MAX_MAX_ROOMS: u64 = 9999;
/// Largest side of an in-game screen, in pixels.
const MAX_VIEWPORT: u64 = 100_000;
/// Largest room side, in cells.
pub const MAX_ROOM_SIDE: u32 = 100;

/// Whole number field. The text is free, the value only follows it while it is valid.
pub struct Number {
    pub text: String,
    value: u64,
    pub min: u64,
    pub max: u64,
}

impl Number {
    fn new(value: u64, min: u64, max: u64) -> Number {
        let value = value.clamp(min, max);
        Number {
            text: value.to_string(),
            value,
            min,
            max,
        }
    }

    fn parsed(&self) -> Option<u64> {
        let value = self.text.trim().parse().ok()?;
        (self.min..=self.max).contains(&value).then_some(value)
    }

    /// Takes the typed text as the new value, or keeps the last valid one.
    pub fn update(&mut self) {
        self.value = self.parsed().unwrap_or(self.value);
    }

    /// Explains why the text is refused, if it is.
    pub fn error(&self) -> Option<String> {
        self.parsed()
            .is_none()
            .then(|| text::out_of_range(self.text.trim(), self.min, self.max, self.value))
    }
}

/// One width and one height field per allowed room size.
pub type SizeFields = Vec<(String, String)>;

/// Fields are kept as raw text so the user can type freely.
pub struct Fields {
    pub viewport_w: Number,
    pub viewport_h: Number,
    pub min_rooms: Number,
    pub max_rooms: Number,
    /// Allowed room sizes.
    pub sizes: SizeFields,
    /// Allowed boss room sizes.
    pub boss_sizes: SizeFields,
    /// Allowed corridor sizes.
    pub corridor_sizes: SizeFields,
    pub autosave: bool,
    /// Delay in seconds.
    pub autosave_secs: Number,
    /// Dark UI theme. Edited by the header switch, not the settings panel.
    pub dark: bool,
}

/// Width and height field texts for each size.
pub fn size_fields(sizes: &[(u32, u32)]) -> SizeFields {
    sizes
        .iter()
        .map(|(w, h)| (w.to_string(), h.to_string()))
        .collect()
}

/// Parses one room side, between 1 and `MAX_ROOM_SIDE`.
pub fn parse_side(text: &str) -> Option<u32> {
    text.trim()
        .parse()
        .ok()
        .filter(|v| (1..=MAX_ROOM_SIDE).contains(v))
}

/// Valid sizes only. Falls back to `defaults` if none is valid.
fn valid_sizes(fields: &[(String, String)], defaults: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let sizes: Vec<(u32, u32)> = fields
        .iter()
        .filter_map(|(w, h)| Some((parse_side(w)?, parse_side(h)?)))
        .collect();
    if sizes.is_empty() {
        defaults.to_vec()
    } else {
        sizes
    }
}

impl Fields {
    pub fn new(settings: &Settings) -> Fields {
        Fields {
            viewport_w: Number::new(settings.viewport.0.into(), 1, MAX_VIEWPORT),
            viewport_h: Number::new(settings.viewport.1.into(), 1, MAX_VIEWPORT),
            min_rooms: Number::new(settings.min_rooms as u64, 1, MAX_MIN_ROOMS),
            max_rooms: Number::new(settings.max_rooms as u64, 0, MAX_MAX_ROOMS),
            sizes: size_fields(&settings.room_sizes),
            boss_sizes: size_fields(&settings.boss_sizes),
            corridor_sizes: size_fields(&settings.corridor_sizes),
            autosave: settings.autosave,
            autosave_secs: Number::new(
                settings.autosave_secs,
                MIN_AUTOSAVE_SECS,
                MAX_AUTOSAVE_SECS,
            ),
            dark: settings.dark,
        }
    }

    pub fn min_rooms(&self) -> usize {
        self.min_rooms.value as usize
    }

    /// 0 means no limit. Never below the minimum otherwise.
    fn max_rooms_setting(&self) -> usize {
        match self.max_rooms.value as usize {
            0 => 0,
            n => n.max(self.min_rooms()),
        }
    }

    /// True when the maximum is below the minimum, so the minimum replaces it.
    pub fn max_is_raised(&self) -> bool {
        self.max_rooms_setting() as u64 != self.max_rooms.value
    }

    /// Same as the setting, with `usize::MAX` for no limit.
    pub fn max_rooms(&self) -> usize {
        match self.max_rooms_setting() {
            0 => usize::MAX,
            n => n,
        }
    }

    /// Seconds before an autosave.
    pub fn autosave_secs(&self) -> u64 {
        self.autosave_secs.value
    }

    /// Size of one in-game screen in pixels.
    pub fn viewport(&self) -> (u32, u32) {
        (self.viewport_w.value as u32, self.viewport_h.value as u32)
    }

    /// Short message for the first refused field, if any.
    pub fn first_error(&self) -> Option<String> {
        [
            (text::WIDTH, &self.viewport_w),
            (text::HEIGHT, &self.viewport_h),
            (text::MINIMUM, &self.min_rooms),
            (text::MAXIMUM, &self.max_rooms),
            (text::AUTOSAVE_DELAY, &self.autosave_secs),
        ]
        .into_iter()
        .find(|(_, field)| field.parsed().is_none())
        .map(|(name, field)| text::enter_range(name, field.min, field.max))
    }

    /// All allowed sizes, ready for the generator. Each list falls back to its defaults
    /// if no size is valid.
    pub fn room_sizes(&self) -> Sizes {
        Sizes {
            rooms: valid_sizes(&self.sizes, DEFAULT_ROOM_SIZES),
            boss: valid_sizes(&self.boss_sizes, DEFAULT_BOSS_SIZES),
            corridor: valid_sizes(&self.corridor_sizes, DEFAULT_CORRIDOR_SIZES),
        }
    }

    /// Current values, validated, in the format saved to disk.
    pub fn settings(&self) -> Settings {
        let sizes = self.room_sizes();
        Settings {
            viewport: self.viewport(),
            min_rooms: self.min_rooms(),
            max_rooms: self.max_rooms_setting(),
            room_sizes: sizes.rooms,
            boss_sizes: sizes.boss,
            corridor_sizes: sizes.corridor,
            autosave: self.autosave,
            autosave_secs: self.autosave_secs(),
            dark: self.dark,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields() -> Fields {
        Fields::new(&Settings::default())
    }

    #[test]
    fn defaults_round_trip() {
        let settings = fields().settings();
        let defaults = Settings::default();
        assert_eq!(settings.viewport, defaults.viewport);
        assert_eq!(settings.min_rooms, defaults.min_rooms);
        assert_eq!(settings.max_rooms, defaults.max_rooms);
        assert_eq!(settings.room_sizes, defaults.room_sizes);
        assert_eq!(settings.autosave, defaults.autosave);
        assert_eq!(settings.autosave_secs, defaults.autosave_secs);
        assert_eq!(settings.dark, defaults.dark);
    }

    fn typed(field: &mut Number, text: &str) {
        field.text = text.to_owned();
        field.update();
    }

    #[test]
    fn saved_values_are_clamped() {
        let f = Fields::new(&Settings {
            min_rooms: 999,
            autosave_secs: 1,
            viewport: (0, 360),
            ..Settings::default()
        });
        assert_eq!(f.min_rooms(), MAX_MIN_ROOMS as usize);
        assert_eq!(f.autosave_secs(), MIN_AUTOSAVE_SECS);
        assert_eq!(f.viewport(), (1, 360));
        assert!(f.first_error().is_none());
    }

    #[test]
    fn refused_text_keeps_the_last_valid_value() {
        let mut f = fields();
        typed(&mut f.min_rooms, "8");
        for text in ["75", "0", "-1", "abc", ""] {
            typed(&mut f.min_rooms, text);
            assert_eq!(f.min_rooms(), 8);
            assert!(f.min_rooms.error().is_some());
            assert!(f.first_error().is_some());
        }
        typed(&mut f.min_rooms, " 12 ");
        assert_eq!(f.min_rooms(), 12);
        assert!(f.min_rooms.error().is_none());
    }

    #[test]
    fn max_rooms_never_below_min() {
        let mut f = fields();
        typed(&mut f.min_rooms, "20");
        typed(&mut f.max_rooms, "10");
        assert!(f.max_is_raised());
        assert_eq!(f.max_rooms(), 20);
        assert_eq!(f.settings().max_rooms, 20);
        typed(&mut f.max_rooms, "0");
        assert!(!f.max_is_raised());
        assert_eq!(f.max_rooms(), usize::MAX);
        assert_eq!(f.settings().max_rooms, 0);
    }

    #[test]
    fn invalid_sizes_are_dropped() {
        let mut f = fields();
        f.sizes = vec![
            ("2".to_owned(), "3".to_owned()),
            ("0".to_owned(), "1".to_owned()),
            ("101".to_owned(), "1".to_owned()),
            ("x".to_owned(), "1".to_owned()),
        ];
        assert_eq!(f.room_sizes().rooms, vec![(2, 3)]);
        f.sizes.clear();
        assert_eq!(f.room_sizes().rooms, DEFAULT_ROOM_SIZES);
    }
}
