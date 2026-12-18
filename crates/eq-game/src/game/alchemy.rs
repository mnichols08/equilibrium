//! The rules for Alchemy and Runeforging (see `crate::alchemy`).

use alloc::vec::Vec;

use eq_clock::Tick;

use super::Game;
use crate::alchemy::{AlchemyRefusal, Brew, Glyph, ALCHEMY_TRAINS, PROFESSION_TIER, RUNEFORGING_TRAINS};
use crate::content::{CLEANSER_LIFTS, CRAFT_TIME, DRAUGHT_MENDS, MOST_BREWS, POWDER_TAINT};
use crate::crafting::Gear;
use crate::event::{Event, Outcome};

impl Game {
    /// Takes what `recipe` needs from the character at `index`, at a fire,
    /// or says why not.
    fn spend_recipe(&mut self, index: usize, recipe: &[(crate::Resource, u64)]) -> Result<(), AlchemyRefusal> {
        if !self.at_a_fire(index) {
            return Err(AlchemyRefusal::NoFire);
        }
        let character = &mut self.characters[index];
        if let Some(&(resource, needs)) = recipe.iter().find(|&&(resource, needs)| character.carried(resource) < needs) {
            return Err(AlchemyRefusal::TooLittle { resource, needs });
        }
        for &(resource, needs) in recipe {
            character.spend(resource, needs);
        }
        Ok(())
    }

    /// The character at `index` brews `brew`.
    pub(super) fn brew(&mut self, index: usize, brew: Brew, now: Tick, outcomes: &mut Vec<Outcome>) {
        if self.characters[index].brews.len() >= MOST_BREWS {
            return outcomes.push(Outcome::CannotBrew { why: AlchemyRefusal::PackFull });
        }
        if let Err(why) = self.spend_recipe(index, brew.recipe()) {
            return outcomes.push(Outcome::CannotBrew { why });
        }
        let character = &mut self.characters[index];
        character.brews.push(brew);
        character.busy_until = now + CRAFT_TIME;
        outcomes.push(Outcome::Brewed { brew });
        let units = brew.recipe().iter().map(|&(_, needs)| needs).sum::<u64>();
        character.train_attributes(&ALCHEMY_TRAINS, units * 10, PROFESSION_TIER, outcomes);
        character.train_craft(crate::types::SkillKind::Alchemy, units * 10, outcomes);
    }

    /// The character at `index` drinks or uses a `brew` they carry.
    pub(super) fn use_brew(&mut self, index: usize, brew: Brew, now: Tick, outcomes: &mut Vec<Outcome>, events: &mut Vec<Event>) {
        let Some(slot) = self.characters[index].brews.iter().position(|&carried| carried == brew) else {
            return outcomes.push(Outcome::CannotBrew { why: AlchemyRefusal::NoneCarried });
        };
        let place = self.characters[index].place();
        match brew {
            Brew::Draught => {
                let character = &mut self.characters[index];
                if character.health() >= character.max_health() {
                    return outcomes.push(Outcome::CannotBrew { why: AlchemyRefusal::Whole });
                }
                character.brews.remove(slot);
                character.mend(DRAUGHT_MENDS);
                outcomes.push(Outcome::UsedBrew { brew, gained: 0 });
            }
            Brew::Cleanser => {
                let Some(deposit) = self.map.place_mut(place).and_then(|data| data.deposit.as_mut()) else {
                    return outcomes.push(Outcome::CannotBrew { why: AlchemyRefusal::NoDeposit });
                };
                deposit.node.mend(100);
                let zone = self.zone_index(place);
                self.zones[zone].mourn(-CLEANSER_LIFTS);
                self.characters[index].brews.remove(slot);
                outcomes.push(Outcome::UsedBrew { brew, gained: 0 });
            }
            Brew::Powder => {
                let Some(deposit) = self.map.place_mut(place).and_then(|data| data.deposit.as_mut()) else {
                    return outcomes.push(Outcome::CannotBrew { why: AlchemyRefusal::NoDeposit });
                };
                let (resource, from) = (deposit.resource, deposit.node.quality());
                let everything = deposit.node.stock();
                deposit.node.harvest(everything);
                deposit.node.harvest(0);
                let to = deposit.node.quality();
                if from != to {
                    events.push(Event::DepositChanged { place, resource, from, to });
                }
                let character = &mut self.characters[index];
                character.brews.remove(slot);
                character.stow(resource, u64::from(everything));
                character.busy_until = now + CRAFT_TIME;
                outcomes.push(Outcome::UsedBrew { brew, gained: u64::from(everything) });
                outcomes.extend(character.shift_taint(POWDER_TAINT));
            }
        }
    }

    /// The character at `index` cuts a glyph into their `gear`.
    pub(super) fn inscribe(&mut self, index: usize, gear: Gear, now: Tick, outcomes: &mut Vec<Outcome>) {
        let Some(glyph) = Glyph::for_gear(gear) else {
            return outcomes.push(Outcome::CannotBrew { why: AlchemyRefusal::NoGear });
        };
        let Some(slot) = self.characters[index].kit.iter().position(|worn| worn.gear == gear) else {
            return outcomes.push(Outcome::CannotBrew { why: AlchemyRefusal::NoGear });
        };
        if self.characters[index].kit[slot].glyph {
            return outcomes.push(Outcome::CannotBrew { why: AlchemyRefusal::AlreadyCut });
        }
        if let Err(why) = self.spend_recipe(index, glyph.recipe()) {
            return outcomes.push(Outcome::CannotBrew { why });
        }
        let character = &mut self.characters[index];
        character.kit[slot].glyph = true;
        character.busy_until = now + CRAFT_TIME;
        outcomes.push(Outcome::Inscribed { gear });
        let units = glyph.recipe().iter().map(|&(_, needs)| needs).sum::<u64>();
        character.train_attributes(&RUNEFORGING_TRAINS, units * 10, PROFESSION_TIER, outcomes);
        character.train_craft(crate::types::SkillKind::Runeforging, units * 10, outcomes);
        let here = character.place();
        self.kindle(here);
    }

    /// Whether the character at `index` carries `gear` with a glyph cut in.
    pub(super) fn has_glyph(&self, index: usize, gear: Gear) -> bool {
        self.characters[index].kit.iter().any(|worn| worn.gear == gear && worn.glyph)
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;
    use eq_events::World;

    use crate::alchemy::{AlchemyRefusal, Brew};
    use crate::command::{Action, Command};
    use crate::content::{BLADE_DAMAGE, BLADE_GLYPH_DAMAGE, MAIL_WARD_PERCENT};
    use crate::crafting::{Gear, Worn};
    use crate::event::{Event, Outcome};
    use crate::game::{id_at, Game};
    use crate::types::{Resource, Safety};

    fn act(game: &mut Game, action: Action, at: u64) -> Vec<Outcome> {
        let mut events = Vec::new();
        game.characters[0].busy_until = Tick::ZERO;
        game.apply(&Command { who: id_at(0), action }, Tick::new(at), &mut events);
        events
            .into_iter()
            .filter_map(|event| match event {
                Event::Character { who, outcome } if who == id_at(0) => Some(outcome),
                _ => None,
            })
            .collect()
    }

    fn at_a_deposit(game: &mut Game) {
        let place = game.map.places().find(|(_, data)| data.deposit.is_some() && data.safety != Safety::Haven).unwrap().0;
        game.occupancy.leave(game.characters[0].place, id_at(0));
        game.characters[0].place = place;
        game.occupancy.enter(place, id_at(0));
    }

    #[test]
    fn a_draught_is_brewed_at_a_fire_from_what_its_recipe_takes_and_mends_when_drunk() {
        let mut game = Game::new(1, &["Ash"]);
        let refused = act(&mut game, Action::Brew(Brew::Draught), 1);
        assert_eq!(refused, [Outcome::CannotBrew { why: AlchemyRefusal::TooLittle { resource: Resource::Kelp, needs: 20 } }]);
        game.characters[0].stow(Resource::Kelp, 20);
        game.characters[0].stow(Resource::Heartwood, 2);
        let brewed = act(&mut game, Action::Brew(Brew::Draught), 2);
        assert_eq!(brewed[0], Outcome::Brewed { brew: Brew::Draught });
        assert_eq!(game.characters[0].carried(Resource::Heartwood), 0);
        assert_eq!(act(&mut game, Action::UseBrew(Brew::Draught), 3), [Outcome::CannotBrew { why: AlchemyRefusal::Whole }]);
        game.characters[0].hurt(60);
        act(&mut game, Action::UseBrew(Brew::Draught), 4);
        assert_eq!(game.characters[0].health(), 40 + crate::content::DRAUGHT_MENDS as u32);
        assert!(game.characters[0].brews.is_empty());
    }

    #[test]
    fn powder_blasts_out_a_deposit_whole_but_strips_it_and_taints_the_blaster() {
        let mut game = Game::new(1, &["Ash"]);
        game.characters[0].brews.push(Brew::Powder);
        at_a_deposit(&mut game);
        let place = game.characters[0].place();
        let deposit = game.map.place(place).unwrap().deposit.unwrap();
        let stock = u64::from(deposit.node.stock());
        let used = act(&mut game, Action::UseBrew(Brew::Powder), 1);
        assert_eq!(used[0], Outcome::UsedBrew { brew: Brew::Powder, gained: stock });
        assert_eq!(game.characters[0].carried(deposit.resource), stock);
        assert_eq!(game.map.place(place).unwrap().deposit.unwrap().node.stock(), 0);
        assert!(game.characters[0].taint() > 0);
    }

    #[test]
    fn a_cleanser_mends_the_deposit_and_eases_the_land() {
        let mut game = Game::new(1, &["Ash"]);
        game.characters[0].brews.push(Brew::Cleanser);
        at_a_deposit(&mut game);
        let place = game.characters[0].place();
        game.map.place_mut(place).unwrap().deposit.as_mut().unwrap().node.harvest(1_000);
        game.zones[0].mourn(10);
        act(&mut game, Action::UseBrew(Brew::Cleanser), 1);
        assert_eq!(game.zones[0].corruption(), 10 - crate::content::CLEANSER_LIFTS);
        assert_eq!(game.map.place(place).unwrap().deposit.unwrap().node.quality(), eq_nodes::Quality::Pristine);
    }

    #[test]
    fn glyphs_make_a_blade_strike_harder_and_mail_take_less() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        game.characters[0].kit.push(Worn { gear: Gear::Blade, left: 50, tuned: false, glyph: false });
        game.characters[1].kit.push(Worn { gear: Gear::Mail, left: 50, tuned: false, glyph: false });
        for (resource, amount) in [(Resource::Lumincrystal, 3), (Resource::Tideglass, 2)] {
            game.characters[0].stow(resource, amount);
        }
        assert_eq!(act(&mut game, Action::Inscribe(Gear::Blade), 1), [Outcome::Inscribed { gear: Gear::Blade }]);
        assert_eq!(act(&mut game, Action::Inscribe(Gear::Blade), 2), [Outcome::CannotBrew { why: AlchemyRefusal::AlreadyCut }]);
        game.characters[1].kit[0].glyph = true;
        let (damage, _) = game.with_gear(Some(0), Some(1), 20);
        assert_eq!(damage, (20 + BLADE_DAMAGE + BLADE_GLYPH_DAMAGE) * MAIL_WARD_PERCENT / 100);
    }
}
