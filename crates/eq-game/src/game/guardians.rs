//! The shard guardians: the Tectonic Colossus, the Leviathan of the Deep
//! and the Fungal Overmind.
//!
//! Every founded land holds a shard of the Six-Shard Relic, of its biome,
//! in its rare ground, and a guardian stands over it (`Biome::guardian`).
//! A guardian leaves alone whoever leaves it alone. Bringing one down
//! takes the three bloodlines of its roles (`CreatureKind::roles`): a blow
//! lands for a third for each of them that has struck it lately, and for
//! a tenth while none has. Each guardian fights in its own way:
//!
//! | Guardian | While whole | Below half health |
//! | --- | --- | --- |
//! | Colossus | Basalt walls: none it fights can leave | Lava waves: each blow falls on everyone there, halved if a Covenant has struck lately |
//! | Leviathan | Whirlpool: whoever it strikes is held a while | Flood: each blow falls on everyone there |
//! | Overmind | Spore haze: unless a Lunar has struck lately, one blow in three lands on someone else there | Its blows fall on everyone there |
//!
//! - **Reward.** The shard is freed and lies where it was guarded for
//!   anyone living to take, beside a hoard of the land's rare ground.
//! - **Consequence.** Whoever carries a shard drops it where they fall, and
//!   the whole world hears who took it up.

use alloc::vec::Vec;

use eq_clock::Tick;
use eq_world_graph::PlaceId;

use super::Game;
use crate::bloodline::Bloodline;
use crate::content::{BLOODLINE_WINDOW, GUARDIAN_HOARD, SPORE_MISS_EVERY, WHIRLPOOL_HOLDS};
use crate::creature::{Creature, CreatureKind, Relic};
use crate::event::{Event, Outcome};
use crate::faction::NOBODY;
use crate::shard::{Shard, ShardAt, ShardNews};
use crate::types::{Resource, Safety};

impl Game {
    /// Every shard in the world, in the order their lands were founded.
    pub fn shards(&self) -> &[Shard] {
        &self.shards
    }

    /// The shard `who` carries, if any.
    pub fn shard_of(&self, who: crate::CharacterId) -> Option<Shard> {
        self.shards.iter().copied().find(|shard| shard.at == ShardAt::Carried(who))
    }

    /// The shards lying at `place`.
    pub fn shards_at(&self, place: PlaceId) -> impl Iterator<Item = &Shard> {
        self.shards.iter().filter(move |shard| shard.at == ShardAt::Lying(place))
    }

    /// Lays the shard of the newly founded land `zone` in its rare ground,
    /// with its guardian over it.
    pub(super) fn guard_shard(&mut self, zone: usize, now: Tick) {
        let Some(biome) = self.zones[zone].biome() else { return };
        let rare = self.zones[zone].place_ids().find(|&place| {
            self.map.place(place).is_some_and(|data| data.deposit.is_some_and(|deposit| deposit.resource == biome.rare()))
        });
        let wild = self.zones[zone].place_ids().find(|&place| {
            self.map.place(place).is_some_and(|data| data.safety != Safety::Haven && data.lair.is_none())
        });
        let Some(place) = rare.or(wild) else { return };
        let id = self.new_creature_id();
        self.creatures.push(Creature::native(biome.guardian(), id, place, now));
        self.shards.push(Shard { biome, home: place, at: ShardAt::Guarded(place) });
    }

    /// How much of a blow at the guardian in `slot`, struck by someone of
    /// `blood`, lands, in percent.
    pub(super) fn guardian_landing(&mut self, slot: usize, blood: Bloodline, now: Tick) -> u32 {
        let creature = &mut self.creatures[slot];
        creature.share_landing(blood, now);
        let roles = creature.being.kind.roles();
        let struck = roles.iter().filter(|&&role| creature.blows_by_blood.iter().any(|&(seen, _)| seen == role)).count();
        if struck == 0 { 10 } else { (struck as u32 * 100 / roles.len() as u32).min(100) }
    }

    /// Whether a bloodline has struck the creature in `slot` within the
    /// window, as of `now`.
    fn struck_lately(&self, slot: usize, blood: Bloodline, now: Tick) -> bool {
        self.creatures[slot].blows_by_blood.iter().any(|&(seen, at)| seen == blood && now < at + BLOODLINE_WINDOW)
    }

    /// The Overmind's spore haze: whether the blow the character at
    /// `index` strikes at the creature in `slot` goes astray, and whom it
    /// lands on instead.
    pub(super) fn spores_turn(&mut self, index: usize, slot: usize, now: Tick) -> Option<usize> {
        if self.creatures[slot].being.kind != CreatureKind::Overmind || self.enraged(slot) {
            return None;
        }
        if self.characters[index].clear_headed() || self.struck_lately(slot, Bloodline::Lunar, now) || self.rng.below(SPORE_MISS_EVERY) != 0 {
            return None;
        }
        let here = self.characters[index].place();
        self.occupants(here)
            .iter()
            .filter_map(|&other| self.index_of(other))
            .find(|&other| other != index && !self.characters[other].is_spirit())
    }

    /// Whether the guardian in `slot` is below half its health.
    pub(super) fn enraged(&self, slot: usize) -> bool {
        let creature = &self.creatures[slot];
        creature.being.kind.is_guardian() && creature.health() * 2 < creature.max_health()
    }

    /// Whether the Colossus's walls hold the character at `index` where
    /// they stand: one it is fighting stands there with it.
    pub(super) fn walled_in(&self, index: usize) -> bool {
        let who = super::id_at(index);
        let here = self.characters[index].place();
        self.creatures.iter().any(|creature| {
            creature.being.kind == CreatureKind::Colossus && creature.place == here && creature.foes.contains(&who)
        })
    }

    /// Everyone else a guardian's blow falls on, and the share of it, in
    /// percent: below half health, everyone living there.
    pub(super) fn guardian_sweep(&self, slot: usize, victim: usize, now: Tick) -> (Vec<usize>, u32) {
        if !self.enraged(slot) {
            return (Vec::new(), 0);
        }
        let creature = &self.creatures[slot];
        let others: Vec<usize> = self
            .occupants(creature.place)
            .iter()
            .filter_map(|&other| self.index_of(other))
            .filter(|&other| other != victim && !self.characters[other].is_spirit())
            .collect();
        let barrier = creature.being.kind == CreatureKind::Colossus && self.struck_lately(slot, Bloodline::Covenant, now);
        (others, if barrier { 50 } else { 100 })
    }

    /// After the Leviathan's blow lands on the character at `index`: the
    /// whirlpool holds them.
    pub(super) fn whirlpool(&mut self, slot: usize, index: usize, now: Tick) {
        if self.creatures[slot].being.kind == CreatureKind::Leviathan && !self.enraged(slot) {
            let character = &mut self.characters[index];
            let held = eq_clock::Duration::ticks(character.held_for(WHIRLPOOL_HOLDS.as_ticks()));
            character.busy_until = character.busy_until.max(now) + held;
        }
    }

    /// A guardian has fallen at `place`: its shard lies there, freed, with
    /// a hoard of its land's rare ground beside it.
    pub(super) fn guardian_fell(&mut self, place: PlaceId, now: Tick, events: &mut Vec<Event>) {
        let Some(shard) = self.shards.iter_mut().find(|shard| shard.at == ShardAt::Guarded(place)) else { return };
        shard.at = ShardAt::Lying(place);
        let biome = shard.biome;
        let mut hoard = [0; Resource::ALL.len()];
        hoard[biome.rare().index()] = GUARDIAN_HOARD;
        self.relics.extend(Relic::new(NOBODY, place, hoard, now));
        events.push(Event::Shard { biome, place, news: ShardNews::Freed });
    }

    /// The character at `index` takes up every shard lying where they stand.
    pub(super) fn take_shards(&mut self, index: usize, outcomes: &mut Vec<Outcome>, events: &mut Vec<Event>) {
        let who = super::id_at(index);
        let here = self.characters[index].place();
        if self.characters[index].is_spirit() {
            return;
        }
        for shard in self.shards.iter_mut().filter(|shard| shard.at == ShardAt::Lying(here)) {
            shard.at = ShardAt::Carried(who);
            outcomes.push(Outcome::TookShard { biome: shard.biome });
            events.push(Event::Shard { biome: shard.biome, place: here, news: ShardNews::Taken(who) });
        }
    }

    /// The character at `index` has fallen at `body`: whatever shard they
    /// carried lies there.
    pub(super) fn drop_shards(&mut self, index: usize, body: PlaceId, events: &mut Vec<Event>) {
        let who = super::id_at(index);
        for shard in self.shards.iter_mut().filter(|shard| shard.at == ShardAt::Carried(who)) {
            shard.at = ShardAt::Lying(body);
            events.push(Event::Shard { biome: shard.biome, place: body, news: ShardNews::Dropped });
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;
    use eq_events::World;

    use crate::bloodline::Bloodline;
    use crate::command::Command;
    use crate::creature::CreatureKind;
    use crate::event::{Event, Outcome};
    use crate::game::{id_at, Game};
    use crate::shard::{ShardAt, ShardNews};
    use crate::types::{Attribute, Resource};
    use crate::Solo;

    /// A founded world, and the player's land's guardian and where it stands.
    fn guarded() -> (Game, usize, eq_world_graph::PlaceId) {
        let game = Solo::founded(7, "Wren").game().clone();
        let zone = game.land_of(&game.characters[0]);
        let slot = game
            .creatures
            .iter()
            .position(|creature| creature.being.kind.is_guardian() && game.zones[zone].contains(creature.place))
            .expect("a guardian in every founded land");
        let place = game.creatures[slot].place;
        (game, slot, place)
    }

    fn put(game: &mut Game, index: usize, place: eq_world_graph::PlaceId) {
        game.occupancy.leave(game.characters[index].place, id_at(index));
        game.characters[index].place = place;
        game.characters[index].busy_until = Tick::ZERO;
        game.occupancy.enter(place, id_at(index));
    }

    #[test]
    fn every_founded_land_has_its_shard_under_its_guardian_in_its_rare_ground() {
        let game = Solo::founded(7, "Wren").game().clone();
        let founded: Vec<usize> = (0..game.zones.len()).filter(|&zone| game.zones[zone].founder().is_some()).collect();
        assert_eq!(game.shards().len(), founded.len());
        for (shard, &zone) in game.shards().iter().zip(&founded) {
            let biome = game.zones[zone].biome().unwrap();
            assert_eq!(shard.biome, biome);
            let ShardAt::Guarded(place) = shard.at else { panic!("guarded") };
            assert_eq!(game.map.place(place).unwrap().deposit.unwrap().resource, biome.rare());
            let guardian = game.creatures_at(place).find(|creature| creature.being.kind.is_guardian()).unwrap();
            assert_eq!(guardian.being.kind, biome.guardian());
        }
    }

    #[test]
    fn a_blow_lands_for_a_third_for_each_role_struck_lately_and_a_tenth_with_none() {
        let (mut game, slot, _) = guarded();
        let roles = game.creatures[slot].being.kind.roles().to_vec();
        let outsider = Bloodline::ALL.into_iter().find(|blood| !roles.contains(blood)).unwrap();
        let now = Tick::new(5);
        assert_eq!(game.guardian_landing(slot, outsider, now), 10);
        assert_eq!(game.guardian_landing(slot, roles[0], now), 33);
        assert_eq!(game.guardian_landing(slot, roles[1], now), 66);
        assert_eq!(game.guardian_landing(slot, roles[2], now), 100);
    }

    #[test]
    fn a_guardian_leaves_alone_whoever_leaves_it_alone() {
        let (mut game, _, place) = guarded();
        put(&mut game, 0, place);
        let before = game.characters[0].health();
        let mut events = Vec::new();
        for tick in 1..120 {
            game.tick(Tick::new(tick), &mut events);
        }
        assert!(game.characters[0].health() >= before);
    }

    #[test]
    fn felling_a_guardian_frees_its_shard_and_whoever_carries_it_drops_it_where_they_fall() {
        let (mut game, slot, place) = guarded();
        let biome = game.shards()[0].biome;
        put(&mut game, 0, place);
        let roles = game.creatures[slot].being.kind.roles().to_vec();
        for role in roles {
            game.guardian_landing(slot, role, Tick::new(1));
        }
        game.characters[0].strengthen(Attribute::Vigor, 99);
        let id = game.creatures[slot].id;
        let mut events = Vec::new();
        let mut now = 2;
        while game.creatures.iter().any(|creature| creature.id == id) {
            game.characters[0].busy_until = Tick::ZERO;
            game.characters[0].health_for_test(100);
            game.apply(&Command::fight(id_at(0), id), Tick::new(now), &mut events);
            now += 1;
        }
        assert!(events.contains(&Event::Shard { biome, place, news: ShardNews::Freed }));
        assert_eq!(game.shards_at(place).count(), 1);
        assert!(game.relics_at(place).any(|relic| relic.contents[biome.rare().index()] > 0));
        // Wren takes it up, and the world hears.
        let mut events = Vec::new();
        game.characters[0].busy_until = Tick::ZERO;
        game.apply(&Command::take(id_at(0)), Tick::new(now), &mut events);
        assert!(events.iter().any(|event| matches!(event, Event::Character { outcome: Outcome::TookShard { .. }, .. })));
        assert_eq!(game.shard_of(id_at(0)).map(|shard| shard.biome), Some(biome));
        assert!(game.audience(&Event::Shard { biome, place, news: ShardNews::Taken(id_at(0)) }).len() > 1);
        // Felled, Wren drops it.
        let mut events = Vec::new();
        game.fell(0, crate::types::Cause::LongSleep, 0, Tick::new(now + 1), &mut events);
        assert!(game.shard_of(id_at(0)).is_none());
        assert_eq!(game.shards_at(place).count(), 1);
        let _ = Resource::Ore;
    }

    #[test]
    fn the_colossus_walls_in_whoever_it_fights() {
        let (mut game, slot, place) = guarded();
        game.creatures[slot].being.kind = CreatureKind::Colossus;
        put(&mut game, 0, place);
        let id = game.creatures[slot].id;
        let mut events = Vec::new();
        game.apply(&Command::fight(id_at(0), id), Tick::new(1), &mut events);
        let out = game.map.exits(place)[0].label.clone();
        game.characters[0].busy_until = Tick::ZERO;
        let mut events = Vec::new();
        game.apply(&Command::go(id_at(0), &out), Tick::new(2), &mut events);
        assert!(events.iter().any(|event| matches!(event, Event::Character { outcome: Outcome::Walled, .. })));
    }

    #[test]
    fn below_half_health_a_guardians_blows_fall_on_everyone_there() {
        let (mut game, slot, place) = guarded();
        game.creatures[slot].being.kind = CreatureKind::Leviathan;
        put(&mut game, 0, place);
        put(&mut game, 1, place);
        game.creatures[slot].provoke(id_at(0));
        let most = game.creatures[slot].max_health() * 3 / 4;
        game.creatures[slot].hurt(most);
        assert!(game.enraged(slot));
        let (bryn, wren) = (game.characters[1].health(), game.characters[0].health());
        let mut events = Vec::new();
        let at = game.creatures[slot].next_blow;
        game.creatures_strike(at, &mut events);
        assert!(game.characters[0].health() < wren);
        assert!(game.characters[1].health() < bryn, "Bryn was swept up in it");
    }
}
