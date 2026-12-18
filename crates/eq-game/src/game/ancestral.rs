//! Ancestral Rites: several bloodlines together lay a land's dead to rest.
//!
//! What the dead cost a land (its corruption) otherwise fades only with
//! time; a Restoration Rite mends ground, not death. At a land's shrine, in
//! its haven, the living may `commune`. Each voice waits a few minutes for
//! the rest. Once enough different bloodlines have joined, everything the
//! dead have cost the land is lifted at once, and every voice pays for it:
//! health (never the last of it), all their rest, and half their ectoplasm.
//! (Decided by Mikey, 2026-12-17: "yes, at a cost".)
//!
//! **Unsealing the ancestral vault** (design doc 3.8: rites "unseal ancient
//! vaults"). A land whose dead are already at rest has nothing to lift, but
//! its shrine keeps a vault sealed since the land was young. The same rite,
//! held there, unseals it once: every voice is given
//! [`ANCESTRAL_VAULT_SHARE`] of the land's rare ground, and pays the
//! same price.

use alloc::vec::Vec;

use eq_clock::Tick;

use super::{id_at, Game};
use crate::combat::RiteRefusal;
use crate::content::{
    ANCESTRAL_BLOODLINES, ANCESTRAL_ECTOPLASM_PERCENT, ANCESTRAL_HEALTH_COST, ANCESTRAL_VAULT_SHARE, ANCESTRAL_WAIT, RITE_TIME,
};
use crate::event::{Event, Outcome};
use crate::types::Standing;

impl Game {
    /// The character at `index` adds their voice to the Ancestral Rite at
    /// the shrine where they stand.
    pub(super) fn commune(&mut self, index: usize, now: Tick, outcomes: &mut Vec<Outcome>, events: &mut Vec<Event>) {
        let who = id_at(index);
        let character = &self.characters[index];
        let place = character.place();
        let zone = self.zone_index(place);
        let land = &self.zones[zone];
        let refusal = if land.anchor() != place || (land.founder.is_none() && land.biome().is_none()) {
            Some(RiteRefusal::NotAtShrine)
        } else if character.standing() == Standing::Marked {
            Some(RiteRefusal::Marked)
        } else if character.is_seventh() {
            Some(RiteRefusal::Unheard)
        } else if land.corruption() == 0 && land.ancestral_vault_opened {
            Some(RiteRefusal::NothingToMend)
        } else if land.communing.iter().any(|(voice, _, joined)| *voice == who && now.since(*joined) < ANCESTRAL_WAIT) {
            Some(RiteRefusal::AlreadyJoined)
        } else {
            None
        };
        if let Some(why) = refusal {
            return outcomes.push(Outcome::CannotRite { why });
        }
        let blood = character.bloodline();
        self.characters[index].busy_until = now + RITE_TIME;
        self.characters[index].drill(crate::types::SkillKind::AttunementFocus, outcomes);
        let land = &mut self.zones[zone];
        land.communing.retain(|(voice, _, joined)| *voice != who && now.since(*joined) < ANCESTRAL_WAIT);
        land.communing.push((who, blood, now));
        let mut bloods: Vec<_> = land.communing.iter().map(|(_, blood, _)| *blood).collect();
        bloods.sort_by_key(|blood| blood.index());
        bloods.dedup();
        if bloods.len() < ANCESTRAL_BLOODLINES {
            return outcomes.push(Outcome::Communed { bloodlines: bloods.len() });
        }

        let lifted = land.corruption();
        // A land at rest with its dead has its vault unsealed instead.
        let unsealing = lifted == 0;
        let share = crate::board::Lot { resource: land.biome().unwrap_or_default().rare(), amount: ANCESTRAL_VAULT_SHARE };
        if unsealing {
            land.ancestral_vault_opened = true;
        }
        land.cleanse();
        let voices: Vec<_> = core::mem::take(&mut land.communing).into_iter().map(|(voice, _, _)| voice).collect();
        // The rite reaches the land's deposits too: everything in it is
        // renewed (decided by Mikey, 2026-12-18: rites "affect resources,
        // which can in turn affect the weather"; see `game::abundance`).
        self.renew_land(zone);
        let haven = self.zones[zone].anchor();
        self.pay_cleansings(haven, &voices, events);
        for voice in voices {
            let Some(at) = self.index_of(voice) else { continue };
            let paying = &mut self.characters[at];
            let harm = ANCESTRAL_HEALTH_COST.min(paying.health().saturating_sub(1));
            paying.mend(-i64::from(harm));
            paying.exhaust();
            paying.scatter_ectoplasm(ANCESTRAL_ECTOPLASM_PERCENT);
            let done = if unsealing {
                paying.stow(share.resource, share.amount);
                Outcome::VaultUnsealed { share }
            } else {
                Outcome::AncestralDone { lifted }
            };
            if voice == who {
                outcomes.push(done);
            } else {
                events.push(Event::Character { who: voice, outcome: done });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bloodline::Bloodline;
    use crate::character::CharacterId;
    use crate::Command;
    use eq_events::World;

    /// Three at the shoreline's camp, of three bloodlines, with the land
    /// sickened by deaths.
    fn mourning() -> Game {
        let mut game = Game::new(1, &["Ash", "Bryn", "Cole"]);
        for (index, blood) in [Bloodline::Tidal, Bloodline::Ash, Bloodline::Stone].into_iter().enumerate() {
            game.characters[index].bloodline = blood;
        }
        game.zones[0].mourn(20);
        game
    }

    fn commune(game: &mut Game, who: u64, at: u64) -> Vec<Event> {
        let mut events = Vec::new();
        game.apply(&Command { who: CharacterId::new(who), action: crate::Action::Commune }, Tick::new(at), &mut events);
        events
    }

    fn told(events: &[Event], who: u64) -> Vec<&Outcome> {
        events
            .iter()
            .filter_map(|event| match event {
                Event::Character { who: id, outcome } if id.get() == who => Some(outcome),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn three_bloodlines_together_lay_the_dead_to_rest_and_each_pays() {
        let mut game = mourning();
        assert_eq!(told(&commune(&mut game, 0, 0), 0), [&Outcome::Communed { bloodlines: 1 }]);
        assert_eq!(told(&commune(&mut game, 1, 30), 1), [&Outcome::Communed { bloodlines: 2 }]);
        assert_eq!(game.zones[0].corruption(), 20, "two are not enough");
        let done = commune(&mut game, 2, 60);
        assert_eq!(game.zones[0].corruption(), 0);
        for who in 0..3 {
            assert!(told(&done, who).contains(&&Outcome::AncestralDone { lifted: 20 }), "{who}");
            assert_eq!(game.characters[who as usize].health(), 100 - ANCESTRAL_HEALTH_COST);
            assert_eq!(game.characters[who as usize].rested(), 0);
        }
    }

    #[test]
    fn one_blood_twice_counts_once_and_a_voice_does_not_wait_forever() {
        let mut game = mourning();
        game.characters[1].bloodline = Bloodline::Tidal;
        commune(&mut game, 0, 0);
        assert_eq!(told(&commune(&mut game, 1, 30), 1), [&Outcome::Communed { bloodlines: 1 }]);
        let late = ANCESTRAL_WAIT.as_ticks() + 100;
        assert_eq!(told(&commune(&mut game, 2, late), 2), [&Outcome::Communed { bloodlines: 1 }], "the others gave up waiting");
        assert_eq!(game.zones[0].corruption(), 20);
    }

    #[test]
    fn a_rite_is_held_at_the_shrine_by_the_unmarked_for_a_land_that_needs_it() {
        let mut fresh = Game::new(1, &["Ash"]);
        fresh.zones[0].ancestral_vault_opened = true;
        let mut game = fresh;
        assert_eq!(told(&commune(&mut game, 0, 0), 0), [&Outcome::CannotRite { why: RiteRefusal::NothingToMend }]);
        game.zones[0].mourn(5);
        commune(&mut game, 0, 0);
        assert_eq!(told(&commune(&mut game, 0, 30), 0), [&Outcome::CannotRite { why: RiteRefusal::AlreadyJoined }]);
        let mut events = Vec::new();
        game.apply(&Command::go(CharacterId::new(0), "north"), Tick::new(100), &mut events);
        assert_eq!(told(&commune(&mut game, 0, 200), 0), [&Outcome::CannotRite { why: RiteRefusal::NotAtShrine }]);
    }

    #[test]
    fn a_land_at_rest_with_its_dead_has_its_vault_unsealed_once() {
        let mut game = mourning();
        game.zones[0].cleanse();
        let rare = game.zones[0].biome().unwrap_or_default().rare();
        commune(&mut game, 0, 0);
        commune(&mut game, 1, 30);
        let done = commune(&mut game, 2, 60);
        assert!(game.zones[0].ancestral_vault_opened);
        for who in 0..3 {
            assert!(told(&done, who).iter().any(|outcome| matches!(outcome, Outcome::VaultUnsealed { .. })), "{who}");
            assert_eq!(game.characters[who as usize].carried(rare), ANCESTRAL_VAULT_SHARE);
            assert_eq!(game.characters[who as usize].rested(), 0, "and they pay for it");
        }
        assert_eq!(told(&commune(&mut game, 0, 10_000), 0), [&Outcome::CannotRite { why: RiteRefusal::NothingToMend }], "once only");
    }

    #[test]
    fn careful_bots_of_three_bloodlines_at_a_mourning_shrine_lay_its_dead_to_rest() {
        use crate::bots::{Bots, Plan, Policy};
        let game = mourning();
        let mut session = eq_events::Session::new(game);
        let crew = [0, 1, 2].map(|who| (CharacterId::new(who), Plan::camp(Policy::Careful, &[])));
        let mut bots = Bots::new(crew);
        let events = bots.run(&mut session, Tick::new(3_600)).unwrap();
        let laid = events.iter().any(|stamped| matches!(&stamped.value, Event::Character { outcome: Outcome::AncestralDone { .. }, .. }));
        assert!(laid, "the bots never held the rite");
        assert_eq!(session.world().zones[0].corruption(), 0);
    }
}
