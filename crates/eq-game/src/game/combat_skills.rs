//! The combat skills (design doc 2.2 and 2.3; decided by Mikey,
//! 2026-12-18: "yes add the combat skills").
//!
//! Each is trained by use, as every skill is, and all of them together are
//! held under the combat cap of `COMBAT_SKILL_CAP` points:
//!
//! | Skill | Trained by | Reward, at 100 |
//! | --- | --- | --- |
//! | Heavy Arms | Blows struck with a blade | Those blows land 20% harder |
//! | Heavy Armor | Blows taken in mail | Mail stops 20% more |
//! | Defense | Blows taken | Blows land 10% softer |
//! | Finesse Arms | Blows struck without a blade | 5 points more chance of a critical, without a blade |
//! | Stealth | Ways walked out of the wild | Half the Stamina for each |
//! | Tracking | Blows struck at beasts | Those blows land 20% harder |
//! | Essence | Practices worked | Practices cost 20% less Essence |
//! | Elemental | Leylines tapped | 2 more Essence back at every mending |
//! | Focus | Lore deciphered, voices raised in the rites | Deciphering takes half as long |
//!
//! The consequence is the cap: a body cannot be everything. A Vanguard's
//! points are not a Stalker's, and both together leave little for Fighting.

use alloc::vec::Vec;

use super::{id_at, Game};
use crate::character::Character;
use crate::content::FIGHTING_XP_PER_BLOW;
use crate::crafting::Gear;
use crate::event::{Event, Outcome};
use crate::types::SkillKind;

impl Character {
    /// `amount`, raised by up to `most` percent for `skill`.
    pub(crate) fn skilled_up(&self, skill: SkillKind, amount: u64, most: u64) -> u64 {
        let level = u64::from(self.skill(skill).level().min(100));
        amount * (100 + level * most / 100) / 100
    }

    /// `amount`, cut by up to `most` percent for `skill`.
    pub(crate) fn skilled_down(&self, skill: SkillKind, amount: u64, most: u64) -> u64 {
        let level = u64::from(self.skill(skill).level().min(100));
        amount * (100 - level * most / 100) / 100
    }

    /// Practises a combat skill by one use.
    pub(crate) fn drill(&mut self, skill: SkillKind, outcomes: &mut Vec<Outcome>) {
        self.learn(skill, FIGHTING_XP_PER_BLOW, outcomes);
    }
}

impl Game {
    /// What a blow from `striker` to `struck` comes to for their combat
    /// skills, and what it teaches each of them.
    pub(super) fn skilled_blow(&mut self, striker: usize, struck: usize, damage: u32, events: &mut Vec<Event>) -> u32 {
        let bladed = self.characters[striker].has(Gear::Blade);
        let mailed = self.characters[struck].has(Gear::Mail);
        let mut damage = u64::from(damage);
        if bladed {
            damage = self.characters[striker].skilled_up(SkillKind::HeavyWeapons, damage, 20);
        }
        damage = self.characters[struck].skilled_down(SkillKind::Defense, damage, 10);
        if mailed {
            damage = self.characters[struck].skilled_down(SkillKind::HeavyArmor, damage, 20);
        }
        let mut learned = Vec::new();
        self.characters[striker].drill(if bladed { SkillKind::HeavyWeapons } else { SkillKind::DualFinesse }, &mut learned);
        events.extend(learned.drain(..).map(|outcome| Event::Character { who: id_at(striker), outcome }));
        self.characters[struck].drill(SkillKind::Defense, &mut learned);
        if mailed {
            self.characters[struck].drill(SkillKind::HeavyArmor, &mut learned);
        }
        events.extend(learned.into_iter().map(|outcome| Event::Character { who: id_at(struck), outcome }));
        u32::try_from(damage).unwrap_or(u32::MAX)
    }

    /// The extra chance, in percent, of a critical that Finesse Arms gives
    /// someone striking without a blade.
    pub(super) fn finesse_arms_chance(&self, striker: usize) -> u64 {
        let character = &self.characters[striker];
        if character.has(Gear::Blade) { 0 } else { u64::from(character.skill(SkillKind::DualFinesse).level().min(100)) / 20 }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use crate::crafting::{Gear, Worn};
    use crate::game::Game;
    use crate::types::SkillKind;

    fn wear(game: &mut Game, who: usize, gear: Gear) {
        game.characters[who].kit.push(Worn { gear, left: 100, tuned: false, glyph: false });
    }

    #[test]
    fn blades_mail_and_defense_each_train_and_tell() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        let mut events = Vec::new();
        assert_eq!(game.skilled_blow(0, 1, 100, &mut events), 100, "the untrained change nothing");
        assert!(game.characters[0].skill(SkillKind::DualFinesse).level() + game.characters[1].skill(SkillKind::Defense).level() <= 2);
        wear(&mut game, 0, Gear::Blade);
        wear(&mut game, 1, Gear::Mail);
        game.characters[0].improve(SkillKind::HeavyWeapons, 100);
        for skill in [SkillKind::Defense, SkillKind::HeavyArmor] {
            game.characters[1].improve(skill, 100);
        }
        // 100 × 1.2 × 0.9 × 0.8
        assert_eq!(game.skilled_blow(0, 1, 100, &mut events), 86);
        assert_eq!(game.finesse_arms_chance(0), 0, "with a blade, finesse arms give nothing");
        game.characters[1].improve(SkillKind::DualFinesse, 100);
        assert_eq!(game.finesse_arms_chance(1), 5);
    }

    #[test]
    fn the_combat_cap_holds_across_every_combat_skill() {
        let mut game = Game::new(1, &["Ash"]);
        for skill in [SkillKind::Fighting, SkillKind::HeavyWeapons, SkillKind::HeavyArmor] {
            game.characters[0].improve(skill, 100);
        }
        let mut outcomes = Vec::new();
        for _ in 0..1_000 {
            game.characters[0].drill(SkillKind::Stealth, &mut outcomes);
        }
        assert_eq!(game.characters[0].skill(SkillKind::Stealth).level(), 0);
        assert_eq!(game.characters[0].skill_points().0, 300);
    }
}
