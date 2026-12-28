//! Settings that wait for the next generation.

use super::Settings;
use crate::biome::Biome;
use crate::world::{Extras, Sizes};

/// Settings the map on screen was generated with.
#[derive(Clone, PartialEq)]
pub struct Generated {
    min_rooms: usize,
    max_rooms: usize,
    sizes: Sizes,
    extras: Vec<Extras>,
}

/// What differs between the settings and the map on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pending {
    pub min_rooms: bool,
    pub max_rooms: bool,
    /// Every waiting change: the two above, each size list, and the biome counts.
    pub count: usize,
}

impl Generated {
    pub fn new(settings: &Settings, biomes: &[Biome]) -> Generated {
        Generated {
            min_rooms: settings.min_rooms(),
            max_rooms: settings.max_rooms(),
            sizes: settings.sizes(),
            extras: biomes.iter().map(Biome::extras).collect(),
        }
    }

    pub fn pending(&self, settings: &Settings, biomes: &[Biome]) -> Pending {
        let now = Generated::new(settings, biomes);
        let min_rooms = self.min_rooms != now.min_rooms;
        let max_rooms = self.max_rooms != now.max_rooms;
        let changes = [
            min_rooms,
            max_rooms,
            self.sizes.rooms != now.sizes.rooms,
            self.sizes.boss != now.sizes.boss,
            self.sizes.corridor != now.sizes.corridor,
            self.extras != now.extras,
        ];
        Pending {
            min_rooms,
            max_rooms,
            count: changes.into_iter().filter(|&changed| changed).count(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::biome::default_biomes;
    use crate::settings::Settings as Saved;

    #[test]
    fn counts_only_what_a_generation_would_change() {
        let mut biomes = default_biomes();
        let mut saved = Saved::default();
        let generated = Generated::new(&Settings::new(1, &saved), &biomes);
        assert_eq!(
            generated.pending(&Settings::new(1, &saved), &biomes),
            Pending::default()
        );

        // Names, colors and the screen size show at once.
        biomes[0].name = "Keep".to_owned();
        saved.viewport = (320, 180);
        assert_eq!(
            generated.pending(&Settings::new(1, &saved), &biomes).count,
            0
        );

        saved.min_rooms += 1;
        saved.boss_sizes.pop();
        biomes[0].bosses += 1;
        biomes[1].saves += 1;
        let pending = generated.pending(&Settings::new(1, &saved), &biomes);
        assert!(pending.min_rooms && !pending.max_rooms);
        assert_eq!(pending.count, 3);
    }
}
