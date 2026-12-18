//! What befalls outsiders who stand still too long in the open (design
//! doc 5.3 and 5.6).
//!
//! Every [`LINGER_AFTER`] that someone stays put in the open of a land not
//! of their blood:
//!
//! | Biome | What comes of it |
//! | --- | --- |
//! | Forest | Predatory vines entangle them: [`VINES_HARM`] (never the last of their health), and they are held for [`VINES_HOLD`] |
//! | Wetlands | Mirror-madness: a hostile shadow duplicate steps out of the water at their place, unless something hostile is there already, and stays for the next while |
//!
//! - **Consequence.** In those lands, the outsider keeps moving.
//! - **Reward.** The land's own blood are spared, as they are every hazard,
//!   and a shadow duplicate is a lurker like any other: there is fighting to
//!   be had, and a hide, for whoever wants it.

use alloc::vec::Vec;

use eq_clock::Tick;

use super::{id_at, Game};
use crate::biome::Biome;
use crate::content::{HEALTH_MENDS_EVERY, LINGER_AFTER, VINES_HARM, VINES_HOLD};
use crate::creature::{Creature, CreatureKind};
use crate::event::{Event, Outcome};

impl Game {
    /// Whether the character at `index` has just stood still another
    /// `LINGER_AFTER` at `now`.
    fn has_lingered(&self, index: usize, now: Tick) -> bool {
        let still = now.since(self.characters[index].arrived_at).as_ticks();
        let after = LINGER_AFTER.as_ticks();
        still >= after && still % after < HEALTH_MENDS_EVERY.as_ticks()
    }

    /// The vines and the mirrors take those who linger.
    pub(super) fn linger(&mut self, now: Tick, events: &mut Vec<Event>) {
        if !now.get().is_multiple_of(HEALTH_MENDS_EVERY.as_ticks()) {
            return;
        }
        for index in 0..self.characters.len() {
            let Some(biome) = self.hazard_for(&self.characters[index]) else { continue };
            if !matches!(biome, Biome::Forest | Biome::Wetlands) || !self.has_lingered(index, now) {
                continue;
            }
            let who = id_at(index);
            if biome == Biome::Forest {
                let character = &mut self.characters[index];
                let harm = VINES_HARM.min(character.health().saturating_sub(1));
                character.mend(-i64::from(harm));
                character.busy_until = character.busy_until.max(now + VINES_HOLD);
                events.push(Event::Character { who, outcome: Outcome::Entangled { harm } });
                continue;
            }
            let place = self.characters[index].place();
            if self.creatures_at(place).any(|creature| creature.being.kind.is_aggressive()) {
                continue;
            }
            let id = self.new_creature_id();
            let mut shadow = Creature::native(CreatureKind::Lurker, id, place, now);
            shadow.gone_at = Some(now + LINGER_AFTER);
            events.push(Event::CreatureAppeared { place, being: shadow.being });
            self.creatures.push(shadow);
            events.push(Event::Character { who, outcome: Outcome::ShadowDuplicate });
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;

    use crate::biome::Biome;
    use crate::content::{LINGER_AFTER, VINES_HARM, VINES_HOLD};
    use crate::creature::CreatureKind;
    use crate::event::{Event, Outcome};
    use crate::game::{id_at, Game};
    use crate::types::Safety;
    use crate::Solo;

    fn lingering_in(biome: Biome) -> Game {
        let mut game = Solo::founded(7, "Wren").game().clone();
        let second = game.zones.iter().enumerate().filter(|(_, zone)| zone.founder.is_some()).nth(1).expect("a second land").0;
        game.zones[second].biome = Some(biome);
        let place = game.zones[second]
            .place_ids()
            .find(|&id| game.map.place(id).is_some_and(|place| place.safety == Safety::Buffer && place.lair.is_none()))
            .expect("open ground");
        game.occupancy.leave(game.characters[0].place, id_at(0));
        game.characters[0].place = place;
        game.characters[0].arrived_at = Tick::ZERO;
        game.occupancy.enter(place, id_at(0));
        game.creatures.retain(|creature| creature.place != place);
        game
    }

    fn linger(game: &mut Game, at: u64) -> Vec<Event> {
        let mut events = Vec::new();
        game.linger(Tick::new(at), &mut events);
        events
    }

    #[test]
    fn the_forest_vines_take_an_outsider_who_stands_still() {
        let mut game = lingering_in(Biome::Forest);
        assert!(linger(&mut game, LINGER_AFTER.as_ticks() - 10).is_empty(), "not yet");
        let events = linger(&mut game, LINGER_AFTER.as_ticks());
        assert_eq!(events, [Event::Character { who: id_at(0), outcome: Outcome::Entangled { harm: VINES_HARM } }]);
        assert_eq!(game.characters[0].busy_until(), Tick::new(LINGER_AFTER.as_ticks()) + VINES_HOLD);
        assert!(linger(&mut game, LINGER_AFTER.as_ticks() + 10).is_empty(), "once each while");
        assert_eq!(linger(&mut game, LINGER_AFTER.as_ticks() * 2).len(), 1, "and again");
    }

    #[test]
    fn standing_by_the_wetland_mirrors_brings_out_a_shadow_once() {
        let mut game = lingering_in(Biome::Wetlands);
        let here = game.characters[0].place();
        let events = linger(&mut game, LINGER_AFTER.as_ticks());
        assert!(events.contains(&Event::Character { who: id_at(0), outcome: Outcome::ShadowDuplicate }));
        assert_eq!(game.creatures_at(here).filter(|creature| creature.being.kind == CreatureKind::Lurker).count(), 1);
        linger(&mut game, LINGER_AFTER.as_ticks() * 2);
        assert_eq!(game.creatures_at(here).count(), 1, "one shadow at a time");
    }
}
