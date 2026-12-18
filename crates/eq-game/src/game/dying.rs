//! The Dying World, and Mythological Encoding (design doc 4.8).
//!
//! **The Dying World.** A land where `DYING_DEATHS` die within
//! `DYING_WINDOW` suffers an Ecosystem Decay Event for `DECAY_LASTS`:
//!
//! - **Consequence.** Nothing in it regrows; its water turns toxic, so no one
//!   mends in the open there; and wraiths cross from the Spirit Layer onto
//!   `DECAY_WRAITHS` of its open places, going for anyone living they find,
//!   until the decay ends.
//! - **Reward.** None for the land: the reward is for the lands that keep
//!   their dead few, which never decay. (Low deaths already let a land
//!   flourish: corruption fades and vitality rises.)
//!
//! **Mythological Encoding.** Whoever does a legendary deed (brings down the
//! Behemoth or a shard guardian, sets a shard into the monument, binds
//! one, or gives their life to bless a land) is written into the world's
//! legends for good, and their land's shrine keeps their constellation.

use alloc::vec::Vec;

use eq_clock::Tick;
use eq_world_graph::PlaceId;

use super::Game;
use crate::content::{DECAY_LASTS, DECAY_WRAITHS, DYING_DEATHS, DYING_WINDOW};
use crate::creature::{Creature, CreatureKind};
use crate::event::Event;
use crate::types::Safety;

/// A legendary deed.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    /// Struck the last blow at the Behemoth.
    SlewBehemoth,
    /// Struck the last blow at a shard guardian.
    SlewGuardian(crate::biome::Biome),
    /// Set a shard into the monument.
    SetShard(crate::biome::Biome),
    /// Bound themselves to a shard.
    BoundShard(crate::biome::Biome),
    /// Gave their life to bless a land.
    Ascended,
}

impl Game {
    /// Every legend, oldest first: who, what, and the haven of their land.
    pub fn legends(&self) -> &[(crate::CharacterId, Deed, PlaceId)] {
        &self.legends
    }

    /// Writes `deed` by the character at `index` into the world's legends.
    pub(super) fn encode(&mut self, index: usize, deed: Deed) {
        let who = super::id_at(index);
        let land = self.zones[self.land_of(&self.characters[index])].anchor();
        self.legends.push((who, deed, land));
    }

    /// Whether the land `zone` is decaying at `now`.
    pub fn is_decaying(&self, zone: usize, now: Tick) -> bool {
        self.zones[zone].decay_until.is_some_and(|until| now < until)
    }

    /// Counts a death in the land `zone`; enough of them in the window and
    /// the land begins to die.
    pub(super) fn count_death(&mut self, zone: usize, now: Tick, events: &mut Vec<Event>) {
        let land = &mut self.zones[zone];
        land.recent_deaths.retain(|&at| now < at + DYING_WINDOW);
        land.recent_deaths.push(now);
        if land.recent_deaths.len() < DYING_DEATHS || land.founder().is_none() || self.is_decaying(zone, now) {
            return;
        }
        let until = now + DECAY_LASTS;
        self.zones[zone].decay_until = Some(until);
        self.zones[zone].recent_deaths.clear();
        let open: Vec<PlaceId> = self.zones[zone]
            .place_ids()
            .filter(|&place| self.map.place(place).is_some_and(|data| data.safety != Safety::Haven && data.lair.is_none()))
            .take(DECAY_WRAITHS)
            .collect();
        for place in open {
            let id = self.new_creature_id();
            let mut wraith = Creature::native(CreatureKind::Lurker, id, place, now);
            wraith.gone_at = Some(until);
            events.push(Event::CreatureAppeared { place, being: wraith.being });
            self.creatures.push(wraith);
        }
        events.push(Event::Decay { anchor: self.zones[zone].anchor(), began: true });
    }

    /// Tells a land when its decay ends.
    pub(super) fn tend_decay(&mut self, now: Tick, events: &mut Vec<Event>) {
        for zone in &mut self.zones {
            if zone.decay_until == Some(now) {
                events.push(Event::Decay { anchor: zone.anchor(), began: false });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;

    use super::Deed;
    use crate::content::{DECAY_LASTS, DYING_DEATHS};
    use crate::event::Event;
    use crate::game::Game;
    use crate::Solo;

    #[test]
    fn a_land_where_too_many_die_too_fast_decays_and_wraiths_cross_over() {
        let mut game = Solo::founded(7, "Wren").game().clone();
        let zone = game.land_of(&game.characters[0]);
        let creatures = game.creatures.len();
        let mut events = Vec::new();
        for n in 0..DYING_DEATHS as u64 - 1 {
            game.count_death(zone, Tick::new(n), &mut events);
        }
        assert!(!game.is_decaying(zone, Tick::new(100)));
        game.count_death(zone, Tick::new(100), &mut events);
        assert!(game.is_decaying(zone, Tick::new(101)));
        assert!(events.contains(&Event::Decay { anchor: game.zones[zone].anchor(), began: true }));
        assert!(game.creatures.len() > creatures, "wraiths crossed over");
        // Its water is toxic: nobody mends in the open there.
        let mut events = Vec::new();
        game.tend_decay(Tick::new(100) + DECAY_LASTS, &mut events);
        assert!(events.contains(&Event::Decay { anchor: game.zones[zone].anchor(), began: false }));
        assert!(!game.is_decaying(zone, Tick::new(100) + DECAY_LASTS));
    }

    #[test]
    fn legendary_deeds_are_written_into_the_worlds_legends() {
        let mut game = Game::new(1, &["Ash"]);
        game.encode(0, Deed::Ascended);
        assert_eq!(game.legends().len(), 1);
        assert_eq!(game.legends()[0].1, Deed::Ascended);
    }

    #[test]
    fn a_lands_shrine_keeps_the_constellations_of_its_legends() {
        let mut game = Game::new(1, &["Ash"]);
        game.encode(0, Deed::Ascended);
        let told = crate::narrate::place(&game, crate::game::id_at(0), Tick::ZERO);
        assert!(told.contains("Ash, who gave their life to bless the land"), "{told}");
    }
}
