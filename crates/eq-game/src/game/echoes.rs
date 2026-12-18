//! Sound carries underground (design doc 5, ecosystem traits).
//!
//! A fight between people in the Subterranean Caverns rings through the
//! rock: everyone living elsewhere in that land hears where it is.
//!
//! - **Reward.** The people of a cavern land hear trouble: kin can come
//!   to a fight, and the wary can keep away from it.
//! - **Consequence.** Nobody fights unheard underground: an ambush in the
//!   caves calls the whole land to it.

use alloc::vec::Vec;

use super::{id_at, Game};
use crate::biome::Biome;
use crate::event::{Event, Outcome};
use eq_world_graph::PlaceId;

impl Game {
    /// Lets everyone living elsewhere in a cavern land hear a fight at `place`.
    pub(super) fn echo_fight(&self, place: PlaceId, events: &mut Vec<Event>) {
        if self.biome_at(place) != Some(Biome::Caverns) {
            return;
        }
        let zone = self.zone_index(place);
        for (index, character) in self.characters.iter().enumerate() {
            let elsewhere = character.place() != place && self.zone_index(character.place()) == zone;
            if elsewhere && !character.is_spirit() {
                events.push(Event::Character { who: id_at(index), outcome: Outcome::HeardFighting { at: place } });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use crate::biome::Biome;
    use crate::event::{Event, Outcome};
    use crate::game::{id_at, Game};

    #[test]
    fn a_fight_in_the_caves_is_heard_across_the_land_and_nowhere_else() {
        let mut game = crate::Solo::founded(7, "Wren").game().clone();
        let zone = game.zones.iter().position(|zone| zone.founder.is_some()).unwrap();
        game.zones[zone].biome = Some(Biome::Caverns);
        let places: Vec<_> = game.map.places().map(|(place, _)| place).collect();
        let cave = game.zones[zone].place_ids().last().unwrap();
        let near = *places.iter().find(|&&place| place != cave && game.zone_index(place) == zone).unwrap();
        let far = *places.iter().find(|&&place| game.zone_index(place) != zone).unwrap();

        let mut put = |game: &mut Game, place| {
            game.occupancy.leave(game.characters[0].place, id_at(0));
            game.characters[0].place = place;
            game.occupancy.enter(place, id_at(0));
        };
        put(&mut game, near);
        let mut events = Vec::new();
        game.echo_fight(cave, &mut events);
        assert_eq!(events, [Event::Character { who: id_at(0), outcome: Outcome::HeardFighting { at: cave } }]);
        for place in [cave, far] {
            put(&mut game, place);
            let mut events = Vec::new();
            game.echo_fight(cave, &mut events);
            assert!(events.is_empty(), "not heard by the fighters, nor in another land");
        }
        // Above ground, nothing carries.
        game.zones[zone].biome = Some(Biome::Forest);
        put(&mut game, near);
        let mut events = Vec::new();
        game.echo_fight(cave, &mut events);
        assert!(events.is_empty());
    }
}
