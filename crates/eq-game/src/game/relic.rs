//! The Six-Shard Relic: the monument, the three paths, the Full
//! Revelation and the Paradox State (design doc 7).
//!
//! Whoever holds a freed shard (see `guardians`) chooses what it is for:
//!
//! | Path | Where | Reward | Consequence |
//! | --- | --- | --- | --- |
//! | **Set** it | The monument on the Meeting Ground | A title for good, and a step toward the Full Revelation | It stays there until the Revelation has passed |
//! | **Dominion**: wring its power out | Anywhere | Strike half again as hard for `DOMINION_LASTS` | Its land takes `DOMINION_CORRUPTION`; the shard goes home to its guardian |
//! | **Harmony**: give it to its land | Its own land | The land's corruption is lifted, and its deposits renewed every hour for `HARMONY_LASTS` | The shard goes home to its guardian, which rises again |
//! | **Transcend**: become its protector | Anywhere | Your land's people take less in it, for good | This life ends, and the shard is bound to your spirit forever |
//!
//! When every shard in the world is set or bound, the **Full Revelation**
//! comes, and the world enters the **Paradox State** for `PARADOX_LASTS`:
//!
//! - **Reward.** Every haul yields double, and every blow struck lands
//!   half again as hard.
//! - **Consequence.** Nothing regrows, bodies lie three times as long, and
//!   every land's hazard is another biome's.
//!
//! The veil between the living and the dead is gone while it lasts: the
//! living can strike phantoms (each blow scatters as much of the phantom's
//! ectoplasm), and the dead can lay hands on the world and `take` what lies
//! there, carrying it into their next life.
//!
//! When it passes, the set shards go home and their guardians rise again,
//! for the next cycle. The keepers' titles stay.

use alloc::vec::Vec;

use eq_clock::Tick;

use super::{id_at, Game};
use crate::biome::Biome;
use crate::content::{
    DOMINION_CORRUPTION, DOMINION_LASTS, HARMONY_LASTS, PARADOX_LASTS, PARADOX_STRIKE_PERCENT, PROTECTOR_GUARD_PERCENT,
    SHARD_STRIKE_PERCENT,
};
use crate::creature::Creature;
use crate::event::{Event, Outcome};
use crate::shard::{ShardAt, ShardPath, ShardRefusal};
use crate::types::{Cause, Passing};
use crate::zone::Chronicle;

impl Game {
    /// Whether the world is in the Paradox State.
    pub const fn in_paradox(&self) -> bool {
        self.paradox_until.is_some()
    }

    /// Who set which shard into the monument, oldest first. Their titles
    /// outlast every cycle.
    pub fn keepers(&self) -> &[(crate::CharacterId, Biome)] {
        &self.keepers
    }

    /// The character at `index` takes their shard down `path`.
    pub(super) fn follow_path(&mut self, index: usize, path: ShardPath, now: Tick, outcomes: &mut Vec<Outcome>, events: &mut Vec<Event>) {
        let who = id_at(index);
        let Some(slot) = self.shards.iter().position(|shard| shard.at == ShardAt::Carried(who)) else {
            return outcomes.push(Outcome::CannotShard { why: ShardRefusal::NoShard });
        };
        let shard = self.shards[slot];
        let place = self.characters[index].place();
        let land = self.zone_index(shard.home);
        match path {
            ShardPath::Set => {
                if Some(place) != self.meeting_ground {
                    return outcomes.push(Outcome::CannotShard { why: ShardRefusal::NotAtMonument });
                }
                self.shards[slot].at = ShardAt::Set;
                self.keepers.push((who, shard.biome));
                self.encode(index, super::Deed::SetShard(shard.biome));
                outcomes.push(Outcome::Pathed { biome: shard.biome, path });
                self.reveal_if_whole(now, events);
            }
            ShardPath::Dominion => {
                self.empowered.retain(|&(holder, until)| holder != who && now < until);
                self.empowered.push((who, now + DOMINION_LASTS));
                self.zones[land].mourn(DOMINION_CORRUPTION);
                self.send_home(slot, now);
                outcomes.push(Outcome::Pathed { biome: shard.biome, path });
            }
            ShardPath::Harmony => {
                if self.zone_index(place) != land {
                    return outcomes.push(Outcome::CannotShard { why: ShardRefusal::NotItsLand });
                }
                self.zones[land].cleanse();
                self.zones[land].harmony_until = Some(now + HARMONY_LASTS);
                self.renew_land(land);
                self.send_home(slot, now);
                outcomes.push(Outcome::Pathed { biome: shard.biome, path });
            }
            ShardPath::Transcend => {
                self.shards[slot].at = ShardAt::Bound(who);
                self.encode(index, super::Deed::BoundShard(shard.biome));
                outcomes.push(Outcome::Pathed { biome: shard.biome, path });
                self.fell(index, Cause::Ascension, 0, now, events);
                self.relics.retain(|relic| !(relic.owner == who && relic.place == place));
                if let Some(death) = self.characters[index].death_mut() {
                    death.buried = true;
                    death.passing = Passing::Ascended;
                }
                self.reveal_if_whole(now, events);
            }
        }
    }

    /// Sends the shard in `slot` home, and its guardian rises over it again.
    fn send_home(&mut self, slot: usize, now: Tick) {
        let shard = self.shards[slot];
        self.shards[slot].at = ShardAt::Guarded(shard.home);
        let id = self.new_creature_id();
        self.creatures.push(Creature::native(shard.biome.guardian(), id, shard.home, now));
    }

    /// Renews every deposit in the land `zone`.
    pub(super) fn renew_land(&mut self, zone: usize) {
        let places: Vec<_> = self.zones[zone].place_ids().collect();
        for place in places {
            if let Some(deposit) = self.map.place_mut(place).and_then(|data| data.deposit.as_mut()) {
                deposit.node.renew();
            }
        }
    }

    /// The Full Revelation, if every shard is now set or bound.
    fn reveal_if_whole(&mut self, now: Tick, events: &mut Vec<Event>) {
        let whole = !self.shards.is_empty()
            && self.shards.iter().all(|shard| matches!(shard.at, ShardAt::Set | ShardAt::Bound(_)))
            && self.shards.iter().any(|shard| shard.at == ShardAt::Set);
        if !whole || self.in_paradox() {
            return;
        }
        self.paradox_until = Some(now + PARADOX_LASTS);
        for zone in &mut self.zones {
            if zone.founder().is_some() {
                zone.record(now, Chronicle::Revelation);
            }
        }
        events.push(Event::Revelation { began: true });
    }

    /// In the Paradox State, the living character at `index` strikes the
    /// phantom at `victim`: the blow scatters as much of its ectoplasm.
    pub(super) fn strike_phantom(
        &mut self,
        index: usize,
        victim: usize,
        now: Tick,
        outcomes: &mut Vec<Outcome>,
        events: &mut Vec<Event>,
    ) {
        let target = id_at(victim);
        let striker = &self.characters[index];
        let roll = self.rng.below(crate::content::DAMAGE_SPREAD) as u32;
        let blow = crate::combat::Blow {
            roll,
            vigor: striker.attribute(crate::types::Attribute::Vigor).level(),
            fighting: striker.skill(crate::types::SkillKind::Fighting).level(),
            taint: 0,
            resilience: 0,
        };
        let damage = self.landing(Some(index), None, blow.damage(), now);
        let (damage, _) = self.with_gear(Some(index), None, damage);
        // A phantom holds itself together by will: Willpower turns aside
        // part of the blow, half of it at 100.
        let will = u64::from(self.characters[victim].attribute(crate::types::Attribute::Willpower).level().min(100));
        let held = self.characters[victim].ectoplasm();
        let scattered = (u64::from(damage) * (200 - will) / 200).min(held);
        self.characters[victim].lose_ectoplasm(scattered);
        outcomes.push(Outcome::Struck { target, damage });
        events.push(Event::Character { who: target, outcome: Outcome::StormScattered { lost: scattered } });
    }

    /// Runs the relic's clocks: harmony renews its lands each hour, and the
    /// Paradox State passes when its time is up.
    pub(super) fn tend_relic(&mut self, now: Tick, events: &mut Vec<Event>) {
        if now.get().is_multiple_of(crate::content::MARKET_DRIFT_EVERY.as_ticks()) {
            for zone in 0..self.zones.len() {
                if self.zones[zone].harmony_until.is_some_and(|until| now < until) {
                    self.renew_land(zone);
                }
            }
        }
        if self.paradox_until.is_some_and(|until| until <= now) {
            self.paradox_until = None;
            for slot in 0..self.shards.len() {
                if self.shards[slot].at == ShardAt::Set {
                    self.send_home(slot, now);
                }
            }
            events.push(Event::Revelation { began: false });
        }
    }

    /// How much of a blow struck by the character at `index` lands, in
    /// percent, for the relic: a holder of Dominion strikes harder, and in
    /// the Paradox State everyone does.
    pub(super) fn relic_striking_percent(&self, index: usize, now: Tick) -> u32 {
        let who = id_at(index);
        let dominion = self.empowered.iter().any(|&(holder, until)| holder == who && now < until);
        let mut percent = 100;
        if dominion {
            percent = percent * SHARD_STRIKE_PERCENT / 100;
        }
        if self.in_paradox() {
            percent = percent * PARADOX_STRIKE_PERCENT / 100;
        }
        percent
    }

    /// How much of a blow landing on the character at `index` they take,
    /// in percent: in their own land, a protector bound to a shard stands
    /// over them.
    pub(super) fn relic_guard_percent(&self, index: usize) -> u32 {
        let character = &self.characters[index];
        let home = self.land_of(character);
        let here = self.zone_index(character.place());
        let protected = here == home
            && self.shards.iter().any(|shard| match shard.at {
                ShardAt::Bound(protector) => self.character(protector).is_some_and(|spirit| self.land_of(spirit) == home),
                _ => false,
            });
        if protected { PROTECTOR_GUARD_PERCENT } else { 100 }
    }

    /// The biome whose hazard a land of `biome` has: in the Paradox State
    /// every land's features shift to the next biome's.
    pub(super) fn shifted(&self, biome: Biome) -> Biome {
        if !self.in_paradox() {
            return biome;
        }
        let at = Biome::ALL.iter().position(|&other| other == biome).unwrap_or(0);
        Biome::ALL[(at + 1) % Biome::ALL.len()]
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;
    use eq_events::World;

    use crate::command::{Action, Command};
    use crate::content::{DOMINION_CORRUPTION, PARADOX_LASTS, PROTECTOR_GUARD_PERCENT};
    use crate::event::{Event, Outcome};
    use crate::game::{id_at, Game};
    use crate::shard::{ShardAt, ShardPath, ShardRefusal};
    use crate::Solo;

    /// A founded world where Wren carries her own land's shard.
    fn holding() -> Game {
        let mut game = Solo::founded(7, "Wren").game().clone();
        let mine = game.land_of(&game.characters[0]);
        let slot = game.shards.iter().position(|shard| game.zone_index(shard.home) == mine).unwrap();
        game.shards[slot].at = ShardAt::Carried(id_at(0));
        game
    }

    fn walk(game: &mut Game, place: eq_world_graph::PlaceId) {
        game.occupancy.leave(game.characters[0].place, id_at(0));
        game.characters[0].place = place;
        game.characters[0].busy_until = Tick::ZERO;
        game.occupancy.enter(place, id_at(0));
    }

    fn take(game: &mut Game, path: ShardPath, at: u64) -> Vec<Event> {
        let mut events = Vec::new();
        game.characters[0].busy_until = Tick::ZERO;
        game.apply(&Command { who: id_at(0), action: Action::Shard(path) }, Tick::new(at), &mut events);
        events
    }

    fn outcome(events: &[Event]) -> Option<&Outcome> {
        events.iter().find_map(|event| match event {
            Event::Character { who, outcome } if *who == id_at(0) => Some(outcome),
            _ => None,
        })
    }

    #[test]
    fn a_shard_is_set_only_at_the_monument_and_its_keeper_keeps_the_title() {
        let mut game = holding();
        let events = take(&mut game, ShardPath::Set, 1);
        assert_eq!(outcome(&events), Some(&Outcome::CannotShard { why: ShardRefusal::NotAtMonument }));
        let ground = game.meeting_ground.unwrap();
        walk(&mut game, ground);
        let events = take(&mut game, ShardPath::Set, 2);
        assert!(matches!(outcome(&events), Some(Outcome::Pathed { path: ShardPath::Set, .. })));
        assert_eq!(game.keepers().len(), 1);
        assert!(game.shard_of(id_at(0)).is_none());
        let events = take(&mut game, ShardPath::Set, 3);
        assert_eq!(outcome(&events), Some(&Outcome::CannotShard { why: ShardRefusal::NoShard }));
    }

    #[test]
    fn dominion_strikes_harder_but_its_land_pays_and_the_shard_goes_home() {
        let mut game = holding();
        let shard = game.shard_of(id_at(0)).unwrap();
        let land = game.zone_index(shard.home);
        let before = game.zones[land].corruption();
        take(&mut game, ShardPath::Dominion, 1);
        assert_eq!(game.zones[land].corruption(), before + DOMINION_CORRUPTION);
        assert!(game.relic_striking_percent(0, Tick::new(2)) > 100);
        assert!(game.shards.iter().any(|other| other.biome == shard.biome && other.at == ShardAt::Guarded(shard.home)));
        assert!(game.creatures_at(shard.home).any(|creature| creature.being.kind == shard.biome.guardian()));
    }

    #[test]
    fn harmony_is_given_in_its_own_land_and_lifts_its_corruption() {
        let mut game = holding();
        let shard = game.shard_of(id_at(0)).unwrap();
        let land = game.zone_index(shard.home);
        game.zones[land].mourn(20);
        let ground = game.meeting_ground.unwrap();
        walk(&mut game, ground);
        let events = take(&mut game, ShardPath::Harmony, 1);
        assert_eq!(outcome(&events), Some(&Outcome::CannotShard { why: ShardRefusal::NotItsLand }));
        let haven = game.zones[land].anchor();
        walk(&mut game, haven);
        take(&mut game, ShardPath::Harmony, 2);
        assert_eq!(game.zones[land].corruption(), 0);
        assert!(game.zones[land].harmony_until.is_some());
    }

    #[test]
    fn transcending_ends_the_life_binds_the_shard_and_shelters_the_land_for_good() {
        let mut game = holding();
        take(&mut game, ShardPath::Transcend, 1);
        assert!(game.characters[0].is_spirit());
        assert!(game.shards.iter().any(|shard| shard.at == ShardAt::Bound(id_at(0))));
        // Bryn, of another land, is unsheltered; someone of Wren's land at home is.
        let mine = game.land_of(&game.characters[0]);
        let kin = (1..game.characters.len()).find(|&index| {
            game.land_of(&game.characters[index]) == mine && game.zone_index(game.characters[index].place()) == mine
        });
        if let Some(kin) = kin {
            assert_eq!(game.relic_guard_percent(kin), PROTECTOR_GUARD_PERCENT);
        }
        let stranger = (1..game.characters.len()).find(|&index| game.land_of(&game.characters[index]) != mine).unwrap();
        assert_eq!(game.relic_guard_percent(stranger), 100);
    }

    #[test]
    fn every_shard_set_or_bound_brings_the_revelation_and_the_paradox_passes_and_guardians_rise_again() {
        let mut game = holding();
        let ground = game.meeting_ground.unwrap();
        // Every other shard is set already.
        for shard in &mut game.shards {
            if shard.at != ShardAt::Carried(id_at(0)) {
                shard.at = ShardAt::Set;
            }
        }
        walk(&mut game, ground);
        let events = take(&mut game, ShardPath::Set, 1);
        assert!(events.contains(&Event::Revelation { began: true }));
        assert!(game.in_paradox());
        assert!(game.relic_striking_percent(0, Tick::new(2)) > 100);
        let biome = game.zones.iter().find_map(|zone| zone.biome()).unwrap();
        assert_ne!(game.shifted(biome), biome);
        // It passes, and the shards go home under their guardians.
        let mut events = Vec::new();
        game.tend_relic(Tick::new(1) + PARADOX_LASTS, &mut events);
        assert!(events.contains(&Event::Revelation { began: false }));
        assert!(!game.in_paradox());
        assert!(game.shards.iter().all(|shard| shard.at == ShardAt::Guarded(shard.home)));
        for shard in game.shards.clone() {
            assert!(game.creatures_at(shard.home).any(|creature| creature.being.kind == shard.biome.guardian()));
        }
        assert_eq!(game.keepers().len(), 1, "the title stays");
    }

    #[test]
    fn in_the_paradox_the_living_strike_phantoms_and_the_dead_take_what_lies_there() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        let mut events = Vec::new();
        game.fell(1, crate::types::Cause::LongSleep, 0, Tick::new(1), &mut events);
        game.characters[1].gain_ectoplasm(500);
        let here = game.map.places().find(|(_, data)| data.safety != crate::types::Safety::Haven && data.lair.is_none()).unwrap().0;
        for who in 0..2 {
            game.occupancy.leave(game.characters[who].place, id_at(who));
            game.characters[who].place = here;
            game.occupancy.enter(here, id_at(who));
        }
        assert_eq!(game.can_attack(id_at(0), id_at(1)), Err(crate::combat::Refusal::NotHere));
        game.paradox_until = Some(Tick::new(1_000_000));
        assert_eq!(game.can_attack(id_at(0), id_at(1)), Ok(()));
        let mut events = Vec::new();
        game.apply(&Command::attack(id_at(0), id_at(1)), Tick::new(10), &mut events);
        assert!(game.characters[1].ectoplasm() < 500);
        assert!(game.characters[1].is_spirit(), "a phantom is scattered, not killed");
        // The dead lay hands on the world.
        let mut pile = [0; crate::types::Resource::ALL.len()];
        pile[0] = 30;
        game.relics.extend(crate::creature::Relic::new(crate::faction::NOBODY, here, pile, Tick::new(10)));
        let mut events = Vec::new();
        game.apply(&Command::take(id_at(1)), Tick::new(20), &mut events);
        assert_eq!(game.characters[1].carried(crate::types::Resource::Ore), 30);
    }

    #[test]
    fn a_strong_willed_phantom_loses_less_to_the_same_blow() {
        let scattered = |will: u32| {
            let mut game = Game::new(1, &["Ash", "Bryn"]);
            let mut events = Vec::new();
            game.fell(1, crate::types::Cause::LongSleep, 0, Tick::new(1), &mut events);
            game.characters[1].gain_ectoplasm(500);
            game.characters[1].strengthen(crate::types::Attribute::Willpower, will);
            game.characters[0].strengthen(crate::types::Attribute::Vigor, 100);
            let (mut outcomes, mut events) = (Vec::new(), Vec::new());
            game.strike_phantom(0, 1, Tick::new(10), &mut outcomes, &mut events);
            500 - game.characters[1].ectoplasm()
        };
        let (weak, strong) = (scattered(0), scattered(100));
        assert!(weak > 0 && strong * 2 <= weak + 1, "{weak} vs {strong}");
    }
}
