//! Spirit storms: the Spirit Layer's weather over a land heavy with its
//! dead (design doc 4.5).
//!
//! Every `SPIRIT_STORM_EVERY`, each land whose corruption has reached
//! `SPIRIT_STORM_CORRUPTION` is swept by a spirit storm:
//!
//! - **Consequence.** Every spirit in the land loses `SPIRIT_STORM_SCATTERS`
//!   percent of the ectoplasm it holds. An Ash spirit (a burning phantom)
//!   and one anchored by a living Covenant are untouched.
//! - **Reward.** The storm leaves Spirit Shards behind: for
//!   `SPIRIT_SHARDS_LAST` after it, every draw in that land gives twice the
//!   ectoplasm. The dead who brave the storm come out ahead.
//!
//! Between storms, **void phantoms** haunt such a land, unseen by the
//! living: they take half of every draw there. A living Lunar standing with
//! the spirit lights them up and drives them off, and the Seventh are none
//! of their prey.

use alloc::vec::Vec;

use eq_clock::Tick;

use super::{id_at, Game};
use crate::bloodline::Bloodline;
use crate::content::{SPIRIT_SHARDS_LAST, SPIRIT_STORM_CORRUPTION, SPIRIT_STORM_EVERY, SPIRIT_STORM_SCATTERS};
use crate::event::{Event, Outcome};

impl Game {
    /// Sweeps every land heavy enough with its dead with a spirit storm.
    pub(super) fn spirit_storms(&mut self, now: Tick, events: &mut Vec<Event>) {
        if now.get() == 0 || !now.get().is_multiple_of(SPIRIT_STORM_EVERY.as_ticks()) {
            return;
        }
        for zone in 0..self.zones.len() {
            if self.zones[zone].corruption() < SPIRIT_STORM_CORRUPTION {
                continue;
            }
            self.zones[zone].stormed_at = Some(now);
            events.push(Event::SpiritStorm { anchor: self.zones[zone].anchor() });
            for index in 0..self.characters.len() {
                let character = &self.characters[index];
                let caught = character.is_spirit()
                    && self.zones[zone].contains(character.place())
                    && character.bloodline() != Bloodline::Ash
                    && !character.is_seventh()
                    && !self.anchored(index);
                if !caught {
                    continue;
                }
                let before = self.characters[index].ectoplasm();
                let scatters = self.characters[index].storm_scatters(SPIRIT_STORM_SCATTERS);
                self.characters[index].scatter_ectoplasm(scatters);
                let lost = before - self.characters[index].ectoplasm();
                if lost > 0 {
                    events.push(Event::Character { who: id_at(index), outcome: Outcome::StormScattered { lost } });
                }
            }
        }
    }

    /// Whether void phantoms take a share of what the spirit at `index`
    /// draws where it stands, at `now`.
    pub(super) fn phantoms_prey_on(&self, index: usize, now: Tick) -> bool {
        let character = &self.characters[index];
        let here = character.place();
        let haunted = self.zone_at(here).corruption() >= SPIRIT_STORM_CORRUPTION && !self.shards_in_the_air(here, now);
        let lit = self.occupants(here).iter().any(|&other| {
            self.character(other).is_some_and(|other| !other.is_spirit() && other.bloodline() == Bloodline::Lunar)
        });
        haunted && !lit && !self.is_lit(here) && !character.is_seventh()
    }

    /// Whether the land at `place` still holds the Spirit Shards a storm left.
    pub(super) fn shards_in_the_air(&self, place: eq_world_graph::PlaceId, now: Tick) -> bool {
        self.zone_at(place).stormed_at.is_some_and(|at| now < at + SPIRIT_SHARDS_LAST)
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;

    use crate::bloodline::Bloodline;
    use crate::content::{SPIRIT_STORM_CORRUPTION, SPIRIT_STORM_EVERY, SPIRIT_STORM_SCATTERS};
    use crate::event::{Event, Outcome};
    use crate::game::{id_at, Game};
    use crate::types::Cause;

    #[test]
    fn a_land_heavy_with_its_dead_storms_and_scatters_its_spirits_but_not_the_ash() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        let mut events = Vec::new();
        for index in 0..2 {
            game.fell(index, Cause::LongSleep, 0, Tick::new(1), &mut events);
            game.characters[index].gain_ectoplasm(100);
        }
        game.characters[0].bloodline = Bloodline::Ash;
        game.characters[1].bloodline = Bloodline::Tidal;
        let at = Tick::new(SPIRIT_STORM_EVERY.as_ticks());
        let mut events = Vec::new();
        game.spirit_storms(at, &mut events);
        assert!(events.is_empty(), "a land at peace with its dead does not storm");
        game.zones[0].mourn(SPIRIT_STORM_CORRUPTION);
        game.spirit_storms(at, &mut events);
        assert!(events.contains(&Event::SpiritStorm { anchor: game.zones[0].anchor() }));
        assert!(events.contains(&Event::Character { who: id_at(1), outcome: Outcome::StormScattered { lost: SPIRIT_STORM_SCATTERS } }));
        assert_eq!(game.characters[0].ectoplasm(), 100, "a burning phantom is untouched");
        assert!(game.shards_in_the_air(game.characters[1].place(), at));
    }

    #[test]
    fn void_phantoms_haunt_a_heavy_land_unless_a_living_lunar_lights_them_up() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        let mut events = Vec::new();
        game.fell(1, Cause::LongSleep, 0, Tick::new(1), &mut events);
        game.characters[0].bloodline = Bloodline::Tidal;
        let now = Tick::new(10);
        assert!(!game.phantoms_prey_on(1, now));
        game.zones[0].mourn(SPIRIT_STORM_CORRUPTION);
        assert!(game.phantoms_prey_on(1, now));
        game.characters[0].bloodline = Bloodline::Lunar;
        assert!(!game.phantoms_prey_on(1, now), "Ash stands with Bryn and lights them up");
    }
}
