//! Vigor's body: health and carrying (design doc 2.1, Vigor "increases
//! maximum health and carrying capacity").
//!
//! - **Reward.** Every [`VIGOR_PER_HEALTH`] Vigor adds one to the most
//!   health a body can hold (120 at Vigor 100), and every point of Vigor
//!   lets them carry [`CARRY_PER_VIGOR`] more than [`CARRY_BASE`] without strain.
//! - **Consequence.** Carrying more than that is a burden: every way out of
//!   the wild costs twice the Stamina, so a haul worth having needs rests on
//!   the road home, where it is easier to catch.

use crate::character::Character;
use crate::content::{CARRY_BASE, CARRY_PER_VIGOR, MAX_HEALTH, VIGOR_PER_HEALTH};
use crate::types::Attribute;

impl Character {
    fn vigor(&self) -> u64 {
        u64::from(self.attribute(Attribute::Vigor).level().min(100))
    }

    /// How much they can carry before it is a burden.
    pub fn capacity(&self) -> u64 {
        CARRY_BASE + self.vigor() * CARRY_PER_VIGOR
    }

    /// Whether they carry more than they can without strain.
    pub fn is_burdened(&self) -> bool {
        self.carried_total() > self.capacity()
    }

    /// The most health their Vigor gives a body.
    pub(crate) fn body_health(&self) -> i64 {
        MAX_HEALTH + (self.vigor() / VIGOR_PER_HEALTH) as i64
    }

    /// Grows (or shrinks) the body to their Vigor.
    pub(crate) fn fit_body(&mut self) {
        let most = self.body_health();
        self.health.set_max(most);
    }
}

#[cfg(test)]
mod tests {
    use crate::content::CARRY_BASE;
    use crate::game::Game;
    use crate::types::{Attribute, Resource};

    #[test]
    fn vigor_grows_the_body_and_what_it_carries_while_a_heavy_pack_tires_it() {
        let mut game = Game::new(1, &["Ash"]);
        let ash = &mut game.characters[0];
        assert_eq!(ash.max_health(), 100);
        ash.stow(Resource::Ore, CARRY_BASE);
        assert!(!ash.is_burdened());
        ash.stow(Resource::Ore, 1);
        assert!(ash.is_burdened());
        let wild = game.map.places().find(|(_, data)| data.safety != crate::types::Safety::Haven).unwrap().0;
        game.spend_stamina(0, wild);
        let burdened_cost = 100 - game.characters[0].stamina();

        let ash = &mut game.characters[0];
        ash.strengthen(Attribute::Vigor, 100);
        ash.fit_body();
        assert_eq!(ash.max_health(), 120);
        assert!(!ash.is_burdened());
        ash.stamina = 100;
        game.spend_stamina(0, wild);
        assert!(100 - game.characters[0].stamina() < burdened_cost);
    }
}
