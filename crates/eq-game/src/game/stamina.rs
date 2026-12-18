//! Stamina, for long roads (design doc 2.1: Resilience "reduces stamina
//! drain during long-distance travel and extreme weather").
//!
//! Everyone living has Stamina, from 0 to 100. Every way walked out of a
//! wild place costs `STAMINA_PER_WAY`, less for Resilience (half at 100),
//! and twice as much while the world's mood brings storms. At every mending it comes
//! back by `STAMINA_MENDS` in a haven, under one's own roof or asleep, and by
//! half that anywhere else for whoever has stood still since the last.
//!
//! - **Consequence.** Spent (below `SPENT_BELOW`), every way takes twice as
//!   long: long marches through the wild need rests along them.
//! - **Dehydration.** Each way an outsider walks out of the Salt Flats'
//!   open dries them `DEHYDRATES` more, up to `MOST_THIRST`, and their
//!   Stamina cannot rise above 100 less their thirst until they drink at a
//!   haven (design doc 5.4).
//! - **Heat.** In the Volcanic Highlands an outsider in the open gets no
//!   rest at all: the heat drains `HEAT_DRAINS` at every mending instead.
//! - **Reward.** Resilience carries you further; and havens and houses on
//!   the way are worth more for the rest they give.

use super::Game;
use crate::content::{DEHYDRATES, MOST_THIRST, SPENT_BELOW, STAMINA_MENDS, STAMINA_PER_WAY};
use crate::types::{Attribute, Safety};

impl Game {
    /// What leaving `from` costs the living character at `index` in Stamina.
    pub(super) fn spend_stamina(&mut self, index: usize, from: eq_world_graph::PlaceId) {
        if self.map.place(from).is_none_or(|place| place.safety == Safety::Haven) {
            return;
        }
        // A world stormy enough to batter its people is hard going.
        let storming = self.balance.mood().storm_percent() > 0;
        // The Salt Flats dry out the outsider who crosses them.
        let drying = self.hazard_for(&self.characters[index]) == Some(crate::biome::Biome::SaltFlats);
        let character = &mut self.characters[index];
        let resilience = u64::from(character.attribute(Attribute::Resilience).level().min(100));
        let mut cost = character.skilled_down(crate::types::SkillKind::Stealth, STAMINA_PER_WAY * (200 - resilience) / 200, 50);
        if storming {
            cost *= 2;
        }
        if character.is_burdened() {
            cost *= 2;
        }
        if drying {
            character.thirst = (character.thirst + DEHYDRATES).min(MOST_THIRST);
        }
        character.stamina = character.stamina.saturating_sub(cost).min(100 - character.thirst);
        character.drill(crate::types::SkillKind::Stealth, &mut alloc::vec::Vec::new());
    }

    /// Stamina comes back to the living character at `index` where they rest.
    pub(super) fn rest_stamina(&mut self, index: usize, now: eq_clock::Tick) {
        let character = &self.characters[index];
        // Volcanic heat stress (design doc 5.2) drains outsiders in the open.
        if self.hazard_for(character) == Some(crate::biome::Biome::Volcanic) {
            let character = &mut self.characters[index];
            character.stamina = character.stamina.saturating_sub(crate::content::HEAT_DRAINS);
            return;
        }
        let in_haven = self.map.place(character.place()).is_some_and(|place| place.safety == Safety::Haven);
        // A haven has water: the thirsty drink their fill.
        if in_haven {
            self.characters[index].thirst = 0;
        }
        let character = &self.characters[index];
        let still = now.since(character.arrived_at) >= crate::content::HEALTH_MENDS_EVERY;
        let back = if in_haven || self.is_sheltered(character) || character.is_asleep(now) {
            STAMINA_MENDS
        } else if still {
            STAMINA_MENDS / 2
        } else {
            0
        };
        let character = &mut self.characters[index];
        character.stamina = (character.stamina + back).min(100 - character.thirst);
    }

    /// How much longer a way takes the character at `index`, in percent:
    /// twice as long when they are spent.
    pub(super) fn stamina_travel_percent(&self, index: usize) -> u64 {
        if self.characters[index].stamina < SPENT_BELOW { 200 } else { 100 }
    }
}

#[cfg(test)]
mod tests {
    use crate::content::{SPENT_BELOW, STAMINA_PER_WAY};
    use crate::game::{id_at, Game};
    use crate::types::{Attribute, Safety};

    #[test]
    fn the_wild_tires_the_weak_faster_and_a_haven_rests_them() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        let wild = game.map.places().find(|(_, data)| data.safety != Safety::Haven).unwrap().0;
        game.characters[1].strengthen(Attribute::Resilience, 100);
        game.spend_stamina(0, wild);
        game.spend_stamina(1, wild);
        assert_eq!(game.characters[0].stamina(), 100 - STAMINA_PER_WAY);
        assert_eq!(game.characters[1].stamina(), 100 - STAMINA_PER_WAY / 2);
        while game.characters[0].stamina() >= SPENT_BELOW {
            game.spend_stamina(0, wild);
        }
        assert_eq!(game.stamina_travel_percent(0), 200);
        // Ash stands in the haven: rest brings them back.
        for _ in 0..20 {
            game.rest_stamina(0, eq_clock::Tick::ZERO);
        }
        assert_eq!(game.stamina_travel_percent(0), 100);
        let _ = id_at(0);
    }
}
