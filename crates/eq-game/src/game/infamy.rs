//! Infamy: what striking the blameless in the wilderness earns.
//!
//! Anyone may be struck anywhere but a haven or their own roof. A blow is
//! fair if the one struck was fair game anyway: marked by the land, priced,
//! at war with the striker, sworn against them, abroad in a hard era, on
//! contested ground, or infamous themselves (so the struck can strike back,
//! and others can step in). Any other blow earns the striker infamy, and a
//! killing earns far more.
//!
//! Enough infamy makes an outlaw. That is the cost: no haven shelters an
//! outlaw (the people there turn on them), and hunting one earns no infamy
//! and takes no stain from the bounty. It is also the reward: an outlaw is
//! past the law, and robbing no longer marks them. Infamy fades slowly, and
//! death pays it off, as it pays off taint.

use alloc::vec::Vec;

use eq_clock::Tick;

use super::{id_at, Game};
use crate::character::{Character, CharacterId};
use crate::content::{INFAMY_FADES_EVERY, INFAMY_FOR_KILLING, INFAMY_PER_BLOW};
use crate::event::{Event, Outcome};
use crate::pact::Pact;
use crate::types::{Safety, Standing};

impl Game {
    /// Whether striking `target` is fair for `attacker`: it earns no infamy.
    pub fn is_fair_game(&self, attacker: CharacterId, target: CharacterId) -> bool {
        let (Some(aggressor), Some(victim)) = (self.character(attacker), self.character(target)) else { return false };
        victim.standing() == Standing::Marked
            || victim.infamy() > 0
            || self.safety_for(victim) == Safety::Contested
            || self.pact_between(aggressor, victim) == Some(Pact::War)
            || self.is_hunted(target)
            || self.factions.wronged(target, attacker)
            || (self.era.borders_open() && self.is_abroad(victim))
            || victim.caravan.is_some()
    }

    /// What a blow struck by the character at `index` at someone who was
    /// not fair game earns them, and more if it killed.
    pub(super) fn earn_infamy(&mut self, index: usize, killed: bool, outcomes: &mut Vec<Outcome>) {
        let earned = INFAMY_PER_BLOW + if killed { INFAMY_FOR_KILLING } else { 0 };
        let character = &mut self.characters[index];
        let outlawed = character.shift_infamy(i64::from(earned));
        outcomes.push(Outcome::Infamy { infamy: character.infamy() });
        outcomes.extend(outlawed);
    }

    /// Infamy fades, slowly.
    pub(super) fn fade_infamy(&mut self, now: Tick, events: &mut Vec<Event>) {
        if !now.get().is_multiple_of(INFAMY_FADES_EVERY.as_ticks()) {
            return;
        }
        for (index, character) in self.characters.iter_mut().enumerate() {
            if let Some(outcome) = character.shift_infamy(-1) {
                events.push(Event::Character { who: id_at(index), outcome });
            }
        }
    }

    /// Whether the havens have turned against `character`.
    pub(super) fn haven_refuses(character: &Character) -> bool {
        character.is_outlaw()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::Refusal;
    use crate::content::{MOST_INFAMY, OUTLAW_AT, TAINT_FOR_ROBBING};
    use crate::Command;
    use eq_events::World;

    const ASH: CharacterId = CharacterId::new(0);
    const BRYN: CharacterId = CharacterId::new(1);

    #[test]
    fn enough_infamy_makes_an_outlaw_whom_no_haven_shelters() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        assert_eq!(game.can_attack(BRYN, ASH), Err(Refusal::Haven));
        let became = game.characters[0].shift_infamy(i64::from(OUTLAW_AT));
        assert_eq!(became, Some(Outcome::Outlawed));
        assert_eq!(game.can_attack(BRYN, ASH), Ok(()), "the camp turns on an outlaw");
        assert!(game.is_fair_game(BRYN, ASH), "and hunting one is no crime");
        assert_eq!(game.can_attack(ASH, BRYN), Err(Refusal::Haven), "the camp still shelters everyone else");
    }

    #[test]
    fn infamy_fades_slowly_and_is_capped() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        game.characters[0].shift_infamy(i64::from(MOST_INFAMY) * 2);
        assert_eq!(game.characters[0].infamy(), MOST_INFAMY);
        game.characters[0].infamy = OUTLAW_AT;
        let mut events = Vec::new();
        game.fade_infamy(Tick::new(INFAMY_FADES_EVERY.as_ticks()), &mut events);
        assert_eq!(events, [Event::Character { who: ASH, outcome: Outcome::Pardoned }]);
        game.fade_infamy(Tick::new(INFAMY_FADES_EVERY.as_ticks() + 1), &mut events);
        assert_eq!(game.characters[0].infamy(), OUTLAW_AT - 1, "only on the beat");
    }

    #[test]
    fn an_outlaw_robs_without_a_further_mark() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        let mut events = Vec::new();
        for who in [ASH, BRYN] {
            game.apply(&Command::go(who, "north"), Tick::new(0), &mut events);
        }
        game.apply(&Command::gather(BRYN), Tick::new(30), &mut events);
        game.apply(&Command::rest(BRYN), Tick::new(60), &mut events);
        for tick in 61..200 {
            game.tick(Tick::new(tick), &mut events);
        }
        game.characters[0].infamy = OUTLAW_AT;
        game.apply(&Command::rob(ASH, BRYN), Tick::new(200), &mut events);
        assert!(game.characters[0].carried_total() > 0, "Ash took Bryn's haul");
        assert!(game.characters[0].taint() < TAINT_FOR_ROBBING as u32, "but the land does not mark an outlaw for it");
    }

    #[test]
    fn death_pays_off_infamy() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        game.characters[0].infamy = OUTLAW_AT;
        let body = game.characters[0].place();
        let death = crate::character::Death {
            body,
            by: crate::types::Cause::Character(BRYN),
            passing: crate::types::Passing::Severed,
            lost_at: Tick::new(600),
            risen: false,
            buried: false,
            disturbed: false,
        };
        game.characters[0].die(death);
        assert_eq!(game.characters[0].infamy(), 0);
    }
}
