//! Fauna that follows a land's vitality, and Void invasions (design doc
//! 4.8 and 5).
//!
//! **Fauna.** Every `FAUNA_EVERY`, each founded land at peak health with
//! fewer than `FAUNA_MOST` grazers gets another on its open ground, for
//! `FAUNA_STAYS`. A grazer goes for nobody, but fights back when struck,
//! and gives up hides and meat. A land that is not at peak gets none: a
//! land kept well is a land that feeds its hunters, and one worked out has
//! nothing to hunt.
//!
//! **Void invasions.** While the Void consumes the world, every
//! `INVASION_EVERY` each founded land whose corruption has reached
//! `INVASION_AT` is invaded: a wraith crosses onto its open ground for an
//! invasion's length, going for anyone living it finds.

use alloc::vec::Vec;

use eq_clock::Tick;
use eq_world_graph::PlaceId;

use super::Game;
use crate::content::{FAUNA_EVERY, FAUNA_MOST, FAUNA_STAYS, INVASION_AT, INVASION_EVERY};
use crate::creature::{Creature, CreatureKind};
use crate::era::Era;
use crate::event::Event;
use crate::types::{Health, Safety};

impl Game {
    /// The open ground of the land `zone`: wild places that are no lair.
    fn open_places(&self, zone: usize) -> Vec<PlaceId> {
        self.zones[zone]
            .place_ids()
            .filter(|&place| self.map.place(place).is_some_and(|data| data.safety != Safety::Haven && data.lair.is_none()))
            .collect()
    }

    /// Puts a creature of `kind` on the land `zone`'s open ground until `until`.
    pub(super) fn let_loose(&mut self, kind: CreatureKind, zone: usize, until: Tick, now: Tick, events: &mut Vec<Event>) {
        let ground = self.open_places(zone);
        if ground.is_empty() {
            return;
        }
        let place = ground[self.rng.below(ground.len() as u64) as usize];
        let id = self.new_creature_id();
        let mut creature = Creature::native(kind, id, place, now);
        creature.gone_at = Some(until);
        events.push(Event::CreatureAppeared { place, being: creature.being });
        self.creatures.push(creature);
    }

    /// Grazers come to lands at peak health; the Void invades the lands
    /// heaviest with their dead.
    pub(super) fn tend_fauna(&mut self, now: Tick, events: &mut Vec<Event>) {
        if now.get() == 0 {
            return;
        }
        if now.get().is_multiple_of(FAUNA_EVERY.as_ticks()) {
            for zone in 0..self.zones.len() {
                if self.zones[zone].founder().is_none() || self.zones[zone].health() != Health::Peak {
                    continue;
                }
                let grazing = self
                    .creatures
                    .iter()
                    .filter(|creature| creature.being.kind == CreatureKind::Grazer && self.zones[zone].contains(creature.place))
                    .count();
                if grazing < FAUNA_MOST {
                    self.let_loose(CreatureKind::Grazer, zone, now + FAUNA_STAYS, now, events);
                }
            }
        }
        if self.era == Era::VoidConsumption && now.get().is_multiple_of(INVASION_EVERY.as_ticks()) {
            for zone in 0..self.zones.len() {
                if self.zones[zone].founder().is_some() && self.zones[zone].corruption() >= INVASION_AT {
                    self.let_loose(CreatureKind::Lurker, zone, now + INVASION_EVERY, now, events);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;

    use crate::content::{FAUNA_EVERY, FAUNA_MOST, INVASION_AT, INVASION_EVERY};
    use crate::creature::CreatureKind;
    use crate::era::Era;
    use crate::game::Game;
    use crate::Solo;

    fn grazers(game: &Game, zone: usize) -> usize {
        game.creatures.iter().filter(|creature| creature.being.kind == CreatureKind::Grazer && game.zones[zone].contains(creature.place)).count()
    }

    #[test]
    fn a_land_at_peak_health_draws_grazers_up_to_a_few_and_others_none() {
        let mut game = Solo::founded(7, "Wren").game().clone();
        let zone = game.land_of(&game.characters[0]);
        assert_eq!(game.zones[zone].health(), crate::types::Health::Peak, "a new land is whole");
        let mut events = Vec::new();
        for n in 1..=FAUNA_MOST as u64 + 2 {
            game.tend_fauna(Tick::new(FAUNA_EVERY.as_ticks() * n), &mut events);
        }
        assert_eq!(grazers(&game, zone), FAUNA_MOST);
        // A grazer goes for nobody.
        assert!(!CreatureKind::Grazer.is_aggressive());
        assert!(CreatureKind::Grazer.quarry().is_some());
    }

    #[test]
    fn the_void_invades_the_lands_heaviest_with_their_dead() {
        let mut game = Solo::founded(7, "Wren").game().clone();
        let zone = game.land_of(&game.characters[0]);
        let before = game.creatures.len();
        let mut events = Vec::new();
        game.zones[zone].mourn(INVASION_AT);
        game.tend_fauna(Tick::new(INVASION_EVERY.as_ticks()), &mut events);
        let lurkers = |game: &Game| game.creatures.iter().filter(|creature| creature.being.kind == CreatureKind::Lurker).count();
        let without = lurkers(&game);
        game.era = Era::VoidConsumption;
        game.tend_fauna(Tick::new(INVASION_EVERY.as_ticks() * 2), &mut events);
        assert_eq!(lurkers(&game), without + 1);
        assert!(game.creatures.len() > before);
    }
}
