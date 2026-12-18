//! Essence and Resolve, the living's two other pools (design doc 2.1;
//! decided by Mikey, 2026-12-18: "come up with something logical").
//!
//! **Essence** is what the living work their bloodline's practices with
//! (the doc's "Essence abilities"). It holds up to [`ESSENCE_BASE`] plus
//! half their Attunement (the doc: Attunement "increases Essence
//! capacity"). It comes back by [`ESSENCE_MENDS`], and one more for every
//! [`ATTUNEMENT_PER_ESSENCE`] Attunement, at every mending, and a leyline
//! tapped restores as much as it draws (the doc: Leyline Harnessing
//! "restores Essence").
//!
//! - **Reward.** Practices are open to everyone living, refilling with time.
//! - **Consequence.** A practice spends `PRACTICE_COST` of it; the
//!   unattuned run dry quickly and wait.
//!
//! **Resolve** is the fighting spirit. Every blow struck or taken raises
//! it by [`RESOLVE_PER_BLOW`], and a blow taken by a point more for every
//! [`WILLPOWER_PER_RESOLVE`] Willpower (the doc: Willpower "increases
//! Resolve regeneration"); it fades by one at every mending, up to 100.
//!
//! - **Reward.** A blow that leaves someone at a quarter of their health or
//!   less, with [`RALLY_COST`] Resolve or more, makes them rally: they spend
//!   it and mend [`RALLY_MENDS`] on the spot.
//! - **Consequence.** Only those who have been fighting have any, and it
//!   fades: a rally is earned in the fight it saves.

use alloc::vec::Vec;

use super::Game;
use crate::content::{
    ATTUNEMENT_PER_ESSENCE, ESSENCE_BASE, ESSENCE_MENDS, RALLY_COST, RALLY_MENDS, RESOLVE_PER_BLOW, WILLPOWER_PER_RESOLVE,
};
use crate::character::Character;
use crate::event::{Event, Outcome};
use crate::types::Attribute;

impl Character {
    fn level_of(&self, attribute: Attribute) -> u64 {
        u64::from(self.attribute(attribute).level().min(100))
    }

    /// The most Essence they can hold.
    pub fn essence_capacity(&self) -> u64 {
        ESSENCE_BASE + self.level_of(Attribute::Attunement) / 2
    }

    /// Their Essence.
    pub fn essence(&self) -> u64 {
        self.essence.min(self.essence_capacity())
    }

    /// Their Resolve, from 0 to 100.
    pub const fn resolve(&self) -> u64 {
        self.resolve
    }

    /// Spends `amount` Essence, if they have it.
    pub(crate) fn spend_essence(&mut self, amount: u64) -> bool {
        let held = self.essence();
        if held < amount {
            return false;
        }
        self.essence = held - amount;
        true
    }

    /// Restores `amount` Essence, up to what they can hold.
    pub(crate) fn restore_essence(&mut self, amount: u64) {
        self.essence = (self.essence() + amount).min(self.essence_capacity());
    }

    /// Steadies their Resolve after a blow: struck it, or taken it.
    pub(crate) fn steel(&mut self, taken: bool) {
        let more = if taken { self.level_of(Attribute::Willpower) / WILLPOWER_PER_RESOLVE } else { 0 };
        self.resolve = (self.resolve + RESOLVE_PER_BLOW + more).min(100);
    }
}

impl Game {
    /// At every mending, Essence comes back and Resolve fades.
    pub(super) fn tend_pools(&mut self, index: usize) {
        let character = &mut self.characters[index];
        let elemental = u64::from(character.skill(crate::types::SkillKind::ElementalWeaving).level().min(100)) / 50;
        let back = ESSENCE_MENDS + character.level_of(Attribute::Attunement) / ATTUNEMENT_PER_ESSENCE + elemental;
        character.restore_essence(back);
        character.resolve = character.resolve.saturating_sub(1);
    }

    /// After a blow between the characters at `striker` and `struck`: both
    /// steel themselves, and the struck may rally.
    pub(super) fn after_exchange(&mut self, striker: usize, struck: usize, events: &mut Vec<Event>) {
        self.characters[striker].steel(false);
        let character = &mut self.characters[struck];
        character.steel(true);
        let health = character.health();
        if health > 0 && health * 4 <= character.max_health() && character.resolve >= RALLY_COST {
            character.resolve -= RALLY_COST;
            character.mend(i64::from(RALLY_MENDS));
            events.push(Event::Character { who: super::id_at(struck), outcome: Outcome::Rallied { mended: RALLY_MENDS } });
        }
    }

    /// Whether the character at `index` has the Essence a practice costs.
    pub(super) fn has_essence_for_practice(&self, index: usize) -> bool {
        self.characters[index].essence() >= self.practice_cost(index)
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use crate::content::{ESSENCE_BASE, RALLY_COST, RALLY_MENDS, RESOLVE_PER_BLOW};
    use crate::event::{Event, Outcome};
    use crate::game::{id_at, Game};
    use crate::types::Attribute;

    #[test]
    fn attunement_deepens_essence_and_mending_refills_it() {
        let mut game = Game::new(1, &["Ash"]);
        assert_eq!(game.characters[0].essence(), ESSENCE_BASE, "a body is born with its essence whole");
        game.characters[0].strengthen(Attribute::Attunement, 100);
        assert_eq!(game.characters[0].essence_capacity(), ESSENCE_BASE + 50);
        assert!(game.characters[0].spend_essence(40));
        assert!(!game.characters[0].spend_essence(1_000));
        let before = game.characters[0].essence();
        game.tend_pools(0);
        assert!(game.characters[0].essence() > before);
    }

    #[test]
    fn blows_steel_the_resolve_and_a_steeled_fighter_rallies_when_beaten_down() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        let mut events = Vec::new();
        game.after_exchange(0, 1, &mut events);
        assert_eq!(game.characters[0].resolve(), RESOLVE_PER_BLOW);
        assert!(events.is_empty(), "nobody is beaten down yet");
        game.characters[1].resolve = RALLY_COST;
        game.characters[1].mend(-80);
        let mut events = Vec::new();
        game.after_exchange(0, 1, &mut events);
        assert_eq!(events, [Event::Character { who: id_at(1), outcome: Outcome::Rallied { mended: RALLY_MENDS } }]);
        assert_eq!(game.characters[1].health(), 20 + RALLY_MENDS);
        assert_eq!(game.characters[1].resolve(), RESOLVE_PER_BLOW);
        game.tend_pools(1);
        assert_eq!(game.characters[1].resolve(), RESOLVE_PER_BLOW - 1, "it fades");
    }
}
