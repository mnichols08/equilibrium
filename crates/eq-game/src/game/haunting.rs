//! What the dead can do to the living, as they rise through the tiers.
//!
//! A Wandering Phantom can leave a sign where it stands, which the living
//! who pass will notice. A Spirit Sentinel can shield someone living from
//! the next blows to land on them. An Ancestral Aspect can take a body for
//! a moment, once a day, and strike. Each is paid for in ectoplasm, and
//! ectoplasm spent is not there to buy back the old life at rebirth. A blow
//! struck from beyond is judged like any other: if the one struck was not
//! fair game, it earns infamy.

use alloc::vec::Vec;

use eq_clock::Tick;

use super::{id_at, Game};
use crate::character::CharacterId;
use crate::content::{
    BECKON_COST, BECKON_LASTS, CORRUPTION_PER_DEATH, MANIFEST_COST, MANIFEST_EVERY, MANIFEST_STRIKES, SHIELD_ABSORBS,
    SHIELD_COST, SHIELD_LASTS,
};
use crate::event::{Event, Outcome};
use crate::spirit::{HauntRefusal, SpiritTier};
use crate::types::Cause;
use eq_world_graph::PlaceId;

impl Game {
    /// Whether the spirit at `index` has come far enough and holds enough
    /// ectoplasm; if so, spends it.
    fn pay_to_haunt(&mut self, index: usize, needs: SpiritTier, cost: u64) -> Result<(), HauntRefusal> {
        let spirit = &mut self.characters[index];
        if spirit.spirit_tier() < needs {
            return Err(HauntRefusal::TooFaint { needs });
        }
        if spirit.ectoplasm_held() < cost {
            return Err(HauntRefusal::TooLittle { needs: cost });
        }
        spirit.spend_ectoplasm(cost);
        Ok(())
    }

    /// The living character `target` standing with the spirit at `index`.
    fn living_here(&self, index: usize, target: CharacterId) -> Result<usize, HauntRefusal> {
        let here = self.characters[index].place();
        self.index_of(target)
            .filter(|&at| at != index && !self.characters[at].is_spirit() && self.characters[at].place() == here)
            .ok_or(HauntRefusal::NotHere)
    }

    /// A Wandering Phantom leaves a sign where it stands.
    pub(super) fn beckon(&mut self, index: usize, now: Tick, outcomes: &mut Vec<Outcome>) {
        if let Err(why) = self.pay_to_haunt(index, SpiritTier::WanderingPhantom, BECKON_COST) {
            return outcomes.push(Outcome::CannotHaunt { why });
        }
        let place = self.characters[index].place();
        self.signs.retain(|(at, until)| *at != place && *until > now);
        self.signs.push((place, now + BECKON_LASTS));
        outcomes.push(Outcome::Beckoned);
    }

    /// Whether a sign left by the dead is at `place` at `now`.
    pub fn sign_at(&self, place: PlaceId, now: Tick) -> bool {
        self.signs.iter().any(|(at, until)| *at == place && *until > now)
    }

    /// A Spirit Sentinel shields someone living here.
    pub(super) fn shield(&mut self, index: usize, target: CharacterId, now: Tick, outcomes: &mut Vec<Outcome>, events: &mut Vec<Event>) {
        let covered = match self.living_here(index, target) {
            Ok(at) => at,
            Err(why) => return outcomes.push(Outcome::CannotHaunt { why }),
        };
        if let Err(why) = self.pay_to_haunt(index, SpiritTier::SpiritSentinel, SHIELD_COST) {
            return outcomes.push(Outcome::CannotHaunt { why });
        }
        self.characters[covered].shield = Some((SHIELD_ABSORBS, now + SHIELD_LASTS));
        outcomes.push(Outcome::Shielded { target });
        events.push(Event::Character { who: target, outcome: Outcome::ShieldedBy { by: id_at(index) } });
    }

    /// An Ancestral Aspect takes a body for a moment and strikes someone
    /// living here.
    pub(super) fn manifest(&mut self, index: usize, target: CharacterId, now: Tick, outcomes: &mut Vec<Outcome>, events: &mut Vec<Event>) {
        let struck = match self.living_here(index, target) {
            Ok(at) => at,
            Err(why) => return outcomes.push(Outcome::CannotHaunt { why }),
        };
        if self.characters[index].manifested_at.is_some_and(|last| now.since(last) < MANIFEST_EVERY) {
            return outcomes.push(Outcome::CannotHaunt { why: HauntRefusal::TooSoon });
        }
        if let Err(why) = self.pay_to_haunt(index, SpiritTier::AncestralAspect, MANIFEST_COST) {
            return outcomes.push(Outcome::CannotHaunt { why });
        }
        let striker = id_at(index);
        let unjust = !self.is_fair_game(striker, target);
        self.characters[index].manifested_at = Some(now);
        let health = self.characters[struck].hurt(MANIFEST_STRIKES);
        outcomes.push(Outcome::Manifested { target, damage: MANIFEST_STRIKES });
        events.push(Event::Character { who: target, outcome: Outcome::Hurt { by: striker, damage: MANIFEST_STRIKES, health } });
        self.rouse(struck, now, events);
        if unjust {
            self.earn_infamy(index, health == 0, outcomes);
        }
        if health == 0 {
            self.fell(struck, Cause::Character(striker), CORRUPTION_PER_DEATH, now, events);
        }
    }

    /// Shields that have run their time fall away.
    pub(super) fn lapse_shields(&mut self, now: Tick) {
        for character in &mut self.characters {
            if character.shield.is_some_and(|(_, until)| until <= now) {
                character.shield = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{SPIRIT_TIER_AT, TAINT_FADES_EVERY};
    use crate::Command;
    use eq_events::World;

    const ASH: CharacterId = CharacterId::new(0);
    const BRYN: CharacterId = CharacterId::new(1);

    /// Ash dead at the ledge as a spirit of the tier `drawn` buys, holding
    /// `ectoplasm`; Bryn alive beside the spirit.
    fn haunted(drawn: u64, ectoplasm: u64) -> Game {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        let mut events = Vec::new();
        for who in [ASH, BRYN] {
            game.apply(&Command::go(who, "north"), Tick::new(0), &mut events);
        }
        game.fell(0, Cause::Character(BRYN), 0, Tick::new(10), &mut events);
        // The dead are carried to the camp; bring Ash back to Bryn.
        let ledge = game.characters[1].place();
        game.occupancy.leave(game.characters[0].place, ASH);
        game.characters[0].place = ledge;
        game.occupancy.enter(ledge, ASH);
        game.characters[0].drawn_for_test(drawn);
        game.characters[0].ectoplasm_for_test(ectoplasm);
        game
    }

    fn act(game: &mut Game, action: crate::Action, at: u64) -> Vec<Event> {
        let mut events = Vec::new();
        game.apply(&Command { who: ASH, action }, Tick::new(at), &mut events);
        events
    }

    fn told(events: &[Event], who: CharacterId) -> Vec<Outcome> {
        events
            .iter()
            .filter_map(|event| match event {
                Event::Character { who: id, outcome } if *id == who => Some(outcome.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_phantom_leaves_a_sign_the_living_notice_and_a_shade_cannot() {
        let mut game = haunted(0, 50);
        let refused = act(&mut game, crate::Action::Beckon, 100);
        assert_eq!(told(&refused, ASH), [Outcome::CannotHaunt { why: HauntRefusal::TooFaint { needs: SpiritTier::WanderingPhantom } }]);
        game.characters[0].drawn_for_test(SPIRIT_TIER_AT[1]);
        act(&mut game, crate::Action::Beckon, 100);
        let ledge = game.characters[1].place();
        assert!(game.sign_at(ledge, Tick::new(101)));
        assert!(!game.sign_at(ledge, Tick::new(100 + BECKON_LASTS.as_ticks())));
        assert_eq!(game.characters[0].ectoplasm_held(), 50 - BECKON_COST);
        assert!(crate::narrate::place(&game, BRYN, Tick::new(101)).contains("The dead want you to notice"));
    }

    #[test]
    fn a_sentinel_shields_the_living_from_the_next_blows() {
        let mut game = haunted(SPIRIT_TIER_AT[2], 50);
        let events = act(&mut game, crate::Action::Shield(BRYN), 100);
        assert!(told(&events, BRYN).contains(&Outcome::ShieldedBy { by: ASH }));
        assert_eq!(game.characters[1].hurt(10), 100, "the shield takes it");
        assert_eq!(game.characters[1].hurt(30), 85, "until it is spent");
        assert_eq!(game.characters[0].ectoplasm_held(), 50 - SHIELD_COST);
        let lapsing = haunted(SPIRIT_TIER_AT[2], 50);
        let mut game = lapsing;
        act(&mut game, crate::Action::Shield(BRYN), 100);
        game.lapse_shields(Tick::new(100 + SHIELD_LASTS.as_ticks()));
        assert_eq!(game.characters[1].hurt(10), 90, "and it does not last");
    }

    #[test]
    fn an_aspect_strikes_once_a_day_and_an_unfair_blow_earns_infamy() {
        let mut game = haunted(SPIRIT_TIER_AT[3], 250);
        let _ = TAINT_FADES_EVERY;
        let events = act(&mut game, crate::Action::Manifest(BRYN), 100);
        assert_eq!(game.characters[1].health(), 100 - MANIFEST_STRIKES);
        assert!(told(&events, ASH).contains(&Outcome::Infamy { infamy: crate::content::INFAMY_PER_BLOW }));
        let again = act(&mut game, crate::Action::Manifest(BRYN), 200);
        assert_eq!(told(&again, ASH), [Outcome::CannotHaunt { why: HauntRefusal::TooSoon }]);
        assert_eq!(game.characters[0].ectoplasm_held(), 250 - MANIFEST_COST);
    }

    #[test]
    fn the_living_cannot_haunt() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        let events = act(&mut game, crate::Action::Beckon, 10);
        assert_eq!(told(&events, ASH), [Outcome::CannotHaunt { why: HauntRefusal::Alive }]);
    }
}
