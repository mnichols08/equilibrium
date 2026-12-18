//! Refining and making gear, and what gear does.
//!
//! At a fire (a haven, or under your own roof) a batch of ore becomes iron,
//! driftwood planks, kelp rope. From those come a pick and a hatchet, which
//! make every haul of their kind a quarter bigger; a blade, which adds to
//! every blow; and mail, which takes the edge off the blows that land. Each
//! use wears gear down until it breaks, and gear stays on the body at death,
//! lost to its owner. Refining and making both train the attributes the
//! design doc's professions name, more for the harder recipes.

use alloc::vec::Vec;

use eq_clock::Tick;

use super::Game;
use crate::board::Lot;
use crate::combat::CraftRefusal;
use crate::content::{BLADE_DAMAGE, CRAFT_TIME, MAIL_PERCENT, TOOL_YIELD_PERCENT};
use crate::crafting::{refining, Gear, Worn};
use crate::event::Outcome;
use crate::types::{Resource, Safety};

impl Game {
    /// Whether the character at `index` stands by a fire: in a haven, or
    /// under their own roof.
    pub(super) fn at_a_fire(&self, index: usize) -> bool {
        let character = &self.characters[index];
        self.is_sheltered(character)
            || self.at_own_keep(super::id_at(index))
            || self.map.place(character.place()).is_some_and(|place| place.safety == Safety::Haven)
    }

    /// What making `gear` takes the character at `index`: a member at their
    /// own faction's keep needs less of each part.
    pub fn recipe_for(&self, who: crate::character::CharacterId, gear: Gear) -> Vec<(Resource, u64)> {
        let saving = if self.at_own_keep(who) { crate::content::KEEP_CRAFT_SAVES } else { 0 };
        gear.recipe().iter().map(|&(part, needs)| (part, needs.saturating_sub(saving).max(1))).collect()
    }

    /// Refines one batch of `raw`.
    pub(super) fn refine(&mut self, index: usize, raw: Resource, now: Tick, outcomes: &mut Vec<Outcome>) {
        let Some((takes, into, gives)) = refining(raw) else {
            return outcomes.push(Outcome::CannotCraft { why: CraftRefusal::NotRefined });
        };
        if !self.at_a_fire(index) {
            return outcomes.push(Outcome::CannotCraft { why: CraftRefusal::NoFire });
        }
        let character = &mut self.characters[index];
        let craft = crate::crafting::refined_by(into);
        let takes = character.craft_takes(craft, character.refining_takes(takes)).max(1);
        if !character.spend(raw, takes) {
            return outcomes.push(Outcome::CannotCraft { why: CraftRefusal::TooLittle { resource: raw, needs: takes } });
        }
        character.stow(into, gives);
        character.busy_until = now + CRAFT_TIME;
        outcomes.push(Outcome::Refined { used: Lot { resource: raw, amount: takes }, made: Lot { resource: into, amount: gives } });
        // The work teaches what refining it does, as a haul of that size would.
        character.train(into, u32::try_from(takes).unwrap_or(u32::MAX), outcomes);
        character.train_craft(craft, takes, outcomes);
    }

    /// Makes a piece of `gear`.
    pub(super) fn craft(&mut self, index: usize, gear: Gear, now: Tick, outcomes: &mut Vec<Outcome>) {
        if !self.at_a_fire(index) {
            return outcomes.push(Outcome::CannotCraft { why: CraftRefusal::NoFire });
        }
        let recipe = self.recipe_for(super::id_at(index), gear);
        let character = &mut self.characters[index];
        if character.has(gear) {
            return outcomes.push(Outcome::CannotCraft { why: CraftRefusal::AlreadyHave });
        }
        if let Some(&(resource, needs)) = recipe.iter().find(|(resource, needs)| character.carried(*resource) < *needs) {
            return outcomes.push(Outcome::CannotCraft { why: CraftRefusal::TooLittle { resource, needs } });
        }
        for &(resource, needs) in &recipe {
            character.spend(resource, needs);
        }
        character.kit.push(Worn { gear, left: gear.uses(), tuned: false, glyph: false });
        character.busy_until = now + CRAFT_TIME;
        outcomes.push(Outcome::Crafted { gear });
        // Harder recipes teach more: base × (1 + tier / 10).
        let (main, amount) = gear.recipe()[0];
        let units = amount * 10 * (10 + gear.tier()) / 10;
        character.train(main, u32::try_from(units).unwrap_or(u32::MAX), outcomes);
        character.train_craft(gear.craft(), units, outcomes);
    }

    /// Binds a piece of gear the character at `index` carries to their
    /// soul, for ectoplasm. Only one piece is bound at a time.
    pub(super) fn tune(&mut self, index: usize, gear: Gear, outcomes: &mut Vec<Outcome>) {
        if !self.at_a_fire(index) {
            return outcomes.push(Outcome::CannotCraft { why: CraftRefusal::NoFire });
        }
        let character = &mut self.characters[index];
        let Some(slot) = character.kit.iter().position(|worn| worn.gear == gear) else {
            return outcomes.push(Outcome::CannotCraft { why: CraftRefusal::NotCarried });
        };
        if character.kit.iter().any(|worn| worn.tuned) {
            return outcomes.push(Outcome::CannotCraft { why: CraftRefusal::AlreadyTuned });
        }
        if character.ectoplasm_held() < crate::content::TUNING_COST {
            return outcomes.push(Outcome::CannotCraft { why: CraftRefusal::TooLittleEctoplasm { needs: crate::content::TUNING_COST } });
        }
        character.spend_ectoplasm(crate::content::TUNING_COST);
        character.kit[slot].tuned = true;
        outcomes.push(Outcome::Tuned { gear });
    }

    /// How big a haul of `resource` the character at `index` gets with
    /// their tools, in percent, wearing the tool that helped.
    pub(super) fn tool_yield_percent(&mut self, index: usize, resource: Resource, outcomes: &mut Vec<Outcome>) -> u64 {
        let skill = resource.skill();
        let Some(tool) = Gear::ALL.into_iter().find(|gear| gear.for_skill() == Some(skill) && self.characters[index].has(*gear)) else {
            return 100;
        };
        if self.characters[index].wear(tool) {
            outcomes.push(Outcome::GearBroke { gear: tool });
        }
        TOOL_YIELD_PERCENT
    }

    /// A blow of `damage` from the character at `striker` (if any) to the
    /// one at `struck` (if any), with their gear, wearing what was used.
    /// Returns the damage and any gear broken, by whom.
    pub(super) fn with_gear(&mut self, striker: Option<usize>, struck: Option<usize>, damage: u32) -> (u32, Vec<(usize, Gear)>) {
        let mut damage = damage;
        let mut broke = Vec::new();
        if let Some(index) = striker.filter(|&index| self.characters[index].has(Gear::Blade)) {
            damage += BLADE_DAMAGE;
            if self.has_glyph(index, Gear::Blade) {
                damage += crate::content::BLADE_GLYPH_DAMAGE;
            }
            if self.characters[index].wear(Gear::Blade) {
                broke.push((index, Gear::Blade));
            }
        }
        if let Some(index) = struck.filter(|&index| self.characters[index].has(Gear::Mail)) {
            let warded = self.has_glyph(index, Gear::Mail);
            damage = damage * if warded { crate::content::MAIL_WARD_PERCENT } else { MAIL_PERCENT } / 100;
            if self.characters[index].wear(Gear::Mail) {
                broke.push((index, Gear::Mail));
            }
        }
        (damage, broke)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::CharacterId;
    use crate::Command;
    use eq_events::World;

    const ASH: CharacterId = CharacterId::new(0);

    fn act(game: &mut Game, action: crate::Action, at: u64) -> Vec<Outcome> {
        let mut events = Vec::new();
        game.apply(&Command { who: ASH, action }, Tick::new(at), &mut events);
        events
            .into_iter()
            .filter_map(|event| match event {
                crate::Event::Character { who, outcome } if who == ASH => Some(outcome),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn ore_and_wood_become_a_pick_at_the_fire_and_the_pick_digs_deeper_until_it_breaks() {
        let mut game = Game::new(1, &["Ash"]);
        game.characters[0].stow(Resource::Ore, 30);
        game.characters[0].stow(Resource::Driftwood, 10);
        for (at, ore) in [(0, Resource::Ore), (30, Resource::Ore), (60, Resource::Ore)] {
            assert!(act(&mut game, crate::Action::Refine(ore), at).iter().any(|outcome| matches!(outcome, Outcome::Refined { .. })));
        }
        act(&mut game, crate::Action::Refine(Resource::Driftwood), 90);
        assert_eq!((game.characters[0].carried(Resource::Iron), game.characters[0].carried(Resource::Planks)), (3, 2));
        assert!(act(&mut game, crate::Action::Craft(Gear::Pick), 120).contains(&Outcome::Crafted { gear: Gear::Pick }));
        assert_eq!(game.characters[0].carried(Resource::Iron), 0);
        let again = act(&mut game, crate::Action::Craft(Gear::Pick), 150);
        assert_eq!(again, [Outcome::CannotCraft { why: CraftRefusal::AlreadyHave }]);

        let mut outcomes = Vec::new();
        assert_eq!(game.tool_yield_percent(0, Resource::Ore, &mut outcomes), TOOL_YIELD_PERCENT);
        assert_eq!(game.tool_yield_percent(0, Resource::Kelp, &mut outcomes), 100, "a pick does nothing for kelp");
        for _ in 1..Gear::Pick.uses() {
            game.tool_yield_percent(0, Resource::Ore, &mut outcomes);
        }
        assert!(outcomes.contains(&Outcome::GearBroke { gear: Gear::Pick }));
        assert!(!game.characters[0].has(Gear::Pick));
    }

    #[test]
    fn nothing_is_made_away_from_a_fire_or_from_too_little() {
        let mut game = Game::new(1, &["Ash"]);
        assert_eq!(
            act(&mut game, crate::Action::Refine(Resource::Ore), 0),
            [Outcome::CannotCraft { why: CraftRefusal::TooLittle { resource: Resource::Ore, needs: 10 } }]
        );
        assert_eq!(act(&mut game, crate::Action::Refine(Resource::Iron), 30), [Outcome::CannotCraft { why: CraftRefusal::NotRefined }]);
        let mut events = Vec::new();
        game.apply(&Command::go(ASH, "north"), Tick::new(60), &mut events);
        game.characters[0].stow(Resource::Ore, 10);
        assert_eq!(act(&mut game, crate::Action::Refine(Resource::Ore), 120), [Outcome::CannotCraft { why: CraftRefusal::NoFire }]);
    }

    #[test]
    fn a_blade_strikes_harder_and_mail_takes_the_edge_off() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        game.characters[0].kit.push(Worn { gear: Gear::Blade, left: 1, tuned: false, glyph: false });
        game.characters[1].kit.push(Worn { gear: Gear::Mail, left: 5, tuned: false, glyph: false });
        let (damage, broke) = game.with_gear(Some(0), Some(1), 20);
        assert_eq!(damage, (20 + BLADE_DAMAGE) * MAIL_PERCENT / 100);
        assert_eq!(broke, [(0, Gear::Blade)]);
    }

    #[test]
    fn a_piece_bound_to_the_soul_survives_death_and_the_rest_is_lost() {
        let mut game = Game::new(1, &["Ash"]);
        game.characters[0].kit.push(Worn { gear: Gear::Pick, left: 50, tuned: false, glyph: false });
        game.characters[0].kit.push(Worn { gear: Gear::Blade, left: 50, tuned: false, glyph: false });
        assert_eq!(
            act(&mut game, crate::Action::Tune(Gear::Pick), 0),
            [Outcome::CannotCraft { why: CraftRefusal::TooLittleEctoplasm { needs: crate::content::TUNING_COST } }]
        );
        game.characters[0].ectoplasm_for_test(crate::content::TUNING_COST);
        assert_eq!(act(&mut game, crate::Action::Tune(Gear::Pick), 30), [Outcome::Tuned { gear: Gear::Pick }]);
        assert_eq!(act(&mut game, crate::Action::Tune(Gear::Blade), 60), [Outcome::CannotCraft { why: CraftRefusal::AlreadyTuned }]);
        let mut events = Vec::new();
        game.fell(0, crate::types::Cause::LongSleep, 0, Tick::new(90), &mut events);
        assert!(game.characters[0].has(Gear::Pick), "the bound pick comes with them");
        assert!(!game.characters[0].has(Gear::Blade), "the blade stays on the body");
    }

}
