//! Each biome's second hazard, which flares for `FLARE_LASTS` at the start
//! of every `FLARE_EVERY` (design doc 5's more hazards).
//!
//! Like the first hazards, a flare falls on the living out in the open who
//! are not of the biome's blood, and never takes the last of anyone's
//! health. The land's own are spared; that is the reward for being of it.
//!
//! | Biome | Flare | While it lasts |
//! | --- | --- | --- |
//! | Volcanic | Ash plume | Hauls yield half: you cannot see the seam |
//! | Forest | Spore haze | Hallucinations: leaving a place takes twice as long |
//! | Salt Flats | Dust storm | Leaving a place takes twice as long, and it scours `DUST_HARM` when it rises |
//! | Caverns | Darkness and gas | The gas takes `GAS_HARM` when it rises |
//! | Wetlands | Mirror-madness | Your blows strike your own reflection as often as your foe: half land |
//! | Shoreline | none: the tides are hazard enough | |

use alloc::vec::Vec;

use eq_clock::Tick;

use super::Game;
use crate::biome::Biome;
use crate::content::{DUST_HARM, FLARE_EVERY, FLARE_LASTS, GAS_HARM};
use crate::event::Event;

impl Game {
    /// Whether the second hazards are flaring at `now`.
    pub fn flaring(now: Tick) -> bool {
        now.get() % FLARE_EVERY.as_ticks() < FLARE_LASTS.as_ticks()
    }

    /// The biome whose flare is on the character at `index` now, if any.
    pub(super) fn flare_on(&self, index: usize, now: Tick) -> Option<Biome> {
        if !Self::flaring(now) {
            return None;
        }
        self.hazard_for(&self.characters[index])
    }

    /// When a flare rises, the dust and the gas take their toll.
    pub(super) fn raise_flares(&mut self, now: Tick, events: &mut Vec<Event>) {
        if now.get() == 0 || !now.get().is_multiple_of(FLARE_EVERY.as_ticks()) {
            return;
        }
        for index in 0..self.characters.len() {
            let harm = match self.hazard_for(&self.characters[index]) {
                Some(Biome::SaltFlats) => DUST_HARM,
                Some(Biome::Caverns) => GAS_HARM,
                _ => continue,
            };
            let character = &mut self.characters[index];
            let harm = harm.min(character.health().saturating_sub(1));
            if harm > 0 {
                let health = character.hurt(harm);
                events.push(Event::Character { who: super::id_at(index), outcome: crate::event::Outcome::Battered { damage: harm, health } });
            }
        }
    }

    /// How much of a haul the flare on the character at `index` leaves, in percent.
    pub(super) fn flare_yield_percent(&self, index: usize, now: Tick) -> u64 {
        if self.flare_on(index, now) == Some(Biome::Volcanic) { 50 } else { 100 }
    }

    /// How much longer leaving takes under the flare on the character at `index`, in percent.
    pub(super) fn flare_travel_percent(&self, index: usize, now: Tick) -> u64 {
        match self.flare_on(index, now) {
            Some(Biome::Forest | Biome::SaltFlats) => 200,
            _ => 100,
        }
    }

    /// How much of a blow struck by the character at `index` lands under the
    /// flare on them, in percent.
    pub(super) fn flare_striking_percent(&self, index: usize, now: Tick) -> u32 {
        if self.flare_on(index, now) == Some(Biome::Wetlands) { 50 } else { 100 }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;

    use crate::biome::Biome;
    use crate::content::{FLARE_EVERY, FLARE_LASTS, GAS_HARM};
    use crate::game::{id_at, Game};
    use crate::types::Safety;
    use crate::Solo;

    /// A founded world with Wren out in the open of a land of `biome`, not hers.
    fn abroad(biome: Biome) -> Game {
        let mut game = Solo::founded(7, "Wren").game().clone();
        let zone = (0..game.zones.len()).find(|&zone| game.zones[zone].founder().is_some() && game.zone_index(game.characters[0].place()) != zone).unwrap();
        game.zones[zone].biome = Some(biome);
        let place = game.zones[zone].place_ids().find(|&id| game.map.place(id).is_some_and(|data| data.safety == Safety::Buffer)).unwrap();
        game.occupancy.leave(game.characters[0].place, id_at(0));
        game.characters[0].place = place;
        game.occupancy.enter(place, id_at(0));
        game
    }

    #[test]
    fn a_flare_falls_on_outsiders_in_the_open_while_it_lasts() {
        let game = abroad(Biome::Volcanic);
        let flaring = Tick::new(FLARE_EVERY.as_ticks());
        let calm = Tick::new(FLARE_EVERY.as_ticks() + FLARE_LASTS.as_ticks());
        assert_eq!(game.flare_yield_percent(0, flaring), 50);
        assert_eq!(game.flare_yield_percent(0, calm), 100);
        let game = abroad(Biome::Forest);
        assert_eq!(game.flare_travel_percent(0, flaring), 200);
        let game = abroad(Biome::Wetlands);
        assert_eq!(game.flare_striking_percent(0, flaring), 50);
    }

    #[test]
    fn the_caverns_gas_takes_its_toll_when_it_rises() {
        let mut game = abroad(Biome::Caverns);
        let before = game.characters[0].health();
        let mut events = Vec::new();
        game.raise_flares(Tick::new(FLARE_EVERY.as_ticks()), &mut events);
        assert_eq!(game.characters[0].health(), before - GAS_HARM);
    }
}
