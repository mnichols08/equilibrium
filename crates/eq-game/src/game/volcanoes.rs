//! Eruptions: the Volcanic Highlands answering too many deaths.
//!
//! When a volcanic land's corruption reaches `ERUPTION_AT`, its mountain
//! erupts, and then rests for `ERUPTION_REST` before it can again. Lava
//! pours over `ERUPTION_FLOWS` of its wild places, chosen by the world's
//! luck:
//!
//! - **Consequence.** Anyone living caught in a place the lava covers is
//!   burned for `ERUPTION_HARM` (never the last of their health), and no
//!   one living can enter it until the lava cools, `ERUPTION_COOLS` later.
//!   The ways through the land are changed until then.
//! - **Reward.** When the lava cools, whatever could be worked there lies
//!   fresh: full and pristine, which eases the pressure on the land.
//!
//! The corruption stays: the dead still weigh on the land, and only the
//! rites lift them.
//!
//! Spirits cross lava as they cross water. A land that is not volcanic
//! never erupts.

use alloc::vec::Vec;

use eq_clock::Tick;
use eq_world_graph::PlaceId;

use super::Game;
use crate::biome::Biome;
use crate::content::{ERUPTION_AT, ERUPTION_COOLS, ERUPTION_FLOWS, ERUPTION_HARM, ERUPTION_REST};
use crate::event::Event;
use crate::types::Safety;
use crate::zone::Chronicle;

impl Game {
    /// Whether lava covers `place` at `now`.
    pub fn is_lava(&self, place: PlaceId, now: Tick) -> bool {
        self.lava.iter().any(|&(covered, until)| covered == place && now < until)
    }

    /// Whether someone living could take `exit` at `now`: the way is clear
    /// of the tide, and where it leads is not under lava.
    pub fn way_is_clear(&self, exit: &eq_world_graph::Exit, now: Tick) -> bool {
        self.is_passable(&exit.passage, now) && !self.is_lava(exit.to, now)
    }

    /// Erupts every volcanic land whose corruption has come to a head, and
    /// cools whatever lava has had its time.
    pub(super) fn tend_volcanoes(&mut self, now: Tick, events: &mut Vec<Event>) {
        self.cool_lava(now, events);
        for zone in 0..self.zones.len() {
            let land = &self.zones[zone];
            let rested = land.erupted_at.is_none_or(|at| at + ERUPTION_REST <= now);
            if land.biome() == Some(Biome::Volcanic) && land.corruption() >= ERUPTION_AT && rested {
                self.erupt(zone, now, events);
            }
        }
    }

    fn erupt(&mut self, zone: usize, now: Tick, events: &mut Vec<Event>) {
        self.zones[zone].erupted_at = Some(now);
        let mut wild: Vec<PlaceId> = self.zones[zone]
            .place_ids()
            .filter(|&place| !self.is_lava(place, now))
            .filter(|&place| self.map.place(place).is_some_and(|data| data.safety != Safety::Haven))
            .collect();
        let mut covered = Vec::new();
        while covered.len() < ERUPTION_FLOWS && !wild.is_empty() {
            let pick = self.rng.below(wild.len() as u64) as usize;
            covered.push(wild.swap_remove(pick));
        }
        covered.sort_unstable();
        let anchor = self.zones[zone].anchor();
        self.zones[zone].record(now, Chronicle::Erupted);
        events.push(Event::Erupted { anchor, places: covered.clone() });
        for &place in &covered {
            self.lava.push((place, now + ERUPTION_COOLS));
            self.batter_at(place, ERUPTION_HARM, events);
        }
    }

    fn cool_lava(&mut self, now: Tick, events: &mut Vec<Event>) {
        let cooled: Vec<PlaceId> = self.lava.iter().filter(|&&(_, until)| until <= now).map(|&(place, _)| place).collect();
        self.lava.retain(|&(_, until)| now < until);
        for place in cooled {
            if let Some(deposit) = self.map.place_mut(place).and_then(|data| data.deposit.as_mut()) {
                deposit.node.renew();
            }
            events.push(Event::LavaCooled { place });
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;
    use eq_events::World;

    use crate::biome::Biome;
    use crate::command::Command;
    use crate::content::{CORRUPTION_PER_DEATH, ERUPTION_AT, ERUPTION_COOLS, ERUPTION_FLOWS, ERUPTION_HARM, ERUPTION_REST};
    use crate::event::{Event, Outcome};
    use crate::game::{id_at, Game};
    use crate::types::Safety;
    use crate::Solo;

    /// A founded world whose player's land is volcanic, and that land.
    fn volcanic() -> (Game, usize) {
        let mut game = Solo::founded(7, "Wren").game().clone();
        let zone = game.land_of(&game.characters[0]);
        game.zones[zone].biome = Some(Biome::Volcanic);
        (game, zone)
    }

    fn erupted(events: &[Event]) -> Option<&[eq_world_graph::PlaceId]> {
        events.iter().find_map(|event| match event {
            Event::Erupted { places, .. } => Some(places.as_slice()),
            _ => None,
        })
    }

    #[test]
    fn a_volcanic_land_erupts_when_its_corruption_comes_to_a_head_then_rests() {
        let (mut game, zone) = volcanic();
        let mut events = Vec::new();
        game.zones[zone].mourn(ERUPTION_AT - CORRUPTION_PER_DEATH);
        game.tend_volcanoes(Tick::new(1), &mut events);
        assert!(erupted(&events).is_none(), "not yet");
        game.zones[zone].mourn(CORRUPTION_PER_DEATH);
        game.tend_volcanoes(Tick::new(2), &mut events);
        let places = erupted(&events).expect("it erupts").to_vec();
        assert_eq!(places.len(), ERUPTION_FLOWS);
        for place in places {
            assert!(game.zones[zone].contains(place));
            assert_ne!(game.map.place(place).unwrap().safety, Safety::Haven, "never the haven");
            assert!(game.is_lava(place, Tick::new(2)));
        }
        // The dead still weigh on it, but the mountain rests.
        assert_eq!(game.zones[zone].corruption(), ERUPTION_AT);
        let mut again = Vec::new();
        game.tend_volcanoes(Tick::new(3), &mut again);
        assert!(erupted(&again).is_none(), "resting");
        game.tend_volcanoes(Tick::new(2) + ERUPTION_REST, &mut again);
        assert!(erupted(&again).is_some(), "rested");
        assert!(game.zones[zone].history().iter().any(|entry| entry.what == crate::zone::Chronicle::Erupted));
    }

    #[test]
    fn other_lands_never_erupt() {
        let (mut game, zone) = volcanic();
        game.zones[zone].biome = Some(Biome::Shoreline);
        game.zones[zone].mourn(ERUPTION_AT * 3);
        let mut events = Vec::new();
        game.tend_volcanoes(Tick::new(1), &mut events);
        assert!(erupted(&events).is_none());
    }

    #[test]
    fn lava_burns_whoever_it_covers_and_bars_the_living_until_it_cools_leaving_fresh_ground() {
        let (mut game, zone) = volcanic();
        // Wren stands in a wild place with a deposit, worked bare.
        let place = game.zones[zone]
            .place_ids()
            .find(|&id| game.map.place(id).is_some_and(|data| data.safety != Safety::Haven && data.deposit.is_some()))
            .unwrap();
        game.occupancy.leave(game.characters[0].place, id_at(0));
        game.characters[0].place = place;
        game.occupancy.enter(place, id_at(0));
        let node = &mut game.map.place_mut(place).unwrap().deposit.as_mut().unwrap().node;
        let full = node.stock();
        node.harvest(full);
        // Lava over just that place.
        let now = Tick::new(10);
        let mut events = Vec::new();
        let others: Vec<_> = game.zones[zone].place_ids().filter(|&id| id != place).collect();
        for other in others {
            game.lava.push((other, now + ERUPTION_COOLS));
        }
        let before = game.characters[0].health();
        game.zones[zone].mourn(ERUPTION_AT);
        game.tend_volcanoes(now, &mut events);
        assert_eq!(erupted(&events), Some([place].as_slice()));
        assert_eq!(game.characters[0].health(), before - ERUPTION_HARM);
        // Walk out, and the way back in is barred.
        let exit = game.map.exits(place).iter().find(|exit| !game.is_lava(exit.to, now)).cloned();
        if let Some(exit) = exit {
            let mut events = Vec::new();
            game.apply(&Command::go(id_at(0), &exit.label), now + eq_clock::Duration::minutes(1), &mut events);
            let back = game.map.exits(exit.to).iter().find(|way| way.to == place).unwrap().label.clone();
            let later = now + eq_clock::Duration::minutes(5);
            let mut events = Vec::new();
            game.characters[0].busy_until = Tick::ZERO;
            game.apply(&Command::go(id_at(0), &back), later, &mut events);
            assert!(events.iter().any(|event| matches!(event, Event::Character { outcome: Outcome::LavaBars { .. }, .. })));
        }
        // Cooled, the deposit there lies full and pristine.
        let mut events = Vec::new();
        game.tend_volcanoes(now + ERUPTION_COOLS, &mut events);
        assert!(!game.is_lava(place, now + ERUPTION_COOLS));
        assert!(events.contains(&Event::LavaCooled { place }));
        let node = &game.map.place(place).unwrap().deposit.as_ref().unwrap().node;
        assert_eq!(node.stock(), full);
        assert_eq!(node.quality(), eq_nodes::Quality::Pristine);
    }
}
