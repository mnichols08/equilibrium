//! Frontier Convergence: the first time two founded lands' people meet.
//!
//! Each land begins alone. The first time living people of two founded
//! lands stand in the same place (on the Meeting Ground, or one abroad in
//! the other's land), the whole world is told, and both lands write it in
//! their histories. It happens once for each pair of lands.

use alloc::vec::Vec;

use eq_clock::Tick;

use super::Game;
use crate::event::Event;
use crate::zone::Chronicle;

impl Game {
    /// After the character at `index` has arrived somewhere: whether they
    /// have met someone of a land theirs never met before.
    pub(super) fn converge(&mut self, index: usize, now: Tick, events: &mut Vec<Event>) {
        let arrived = &self.characters[index];
        if arrived.is_spirit() {
            return;
        }
        let place = arrived.place();
        let mine = self.land_of(arrived);
        if self.zones[mine].founder.is_none() {
            return;
        }
        let mut theirs: Vec<usize> = self
            .occupants(place)
            .iter()
            .filter_map(|&other| self.index_of(other))
            .filter(|&other| other != index && !self.characters[other].is_spirit())
            .map(|other| self.land_of(&self.characters[other]))
            .filter(|&land| land != mine && self.zones[land].founder.is_some())
            .collect();
        theirs.sort_unstable();
        theirs.dedup();
        for land in theirs {
            let pair = (mine.min(land), mine.max(land));
            if self.met.contains(&pair) {
                continue;
            }
            self.met.push(pair);
            let (first, second) = (self.zones[mine].anchor(), self.zones[land].anchor());
            self.zones[mine].record(now, Chronicle::Met { other: second });
            self.zones[land].record(now, Chronicle::Met { other: first });
            events.push(Event::Converged { first, second, place });
        }
    }

    /// Whether the people of the lands with these havens have met.
    pub fn have_met(&self, first: eq_world_graph::PlaceId, second: eq_world_graph::PlaceId) -> bool {
        let (a, b) = (self.zone_index(first), self.zone_index(second));
        self.met.contains(&(a.min(b), a.max(b)))
    }
}

#[cfg(test)]
mod tests {
    use crate::Solo;

    #[test]
    fn the_first_meeting_of_two_lands_is_told_to_the_world_once_and_written_in_both_histories() {
        let mut solo = Solo::founded(7, "Wren");
        let mut game = solo.game().clone();
        let (me, bryn) = (0usize, 1usize);
        let (mine, theirs) = (game.land_of(&game.characters[me]), game.land_of(&game.characters[bryn]));
        // Carry Bryn to Wren's haven, and have Wren walk out and back in.
        let haven = game.zones[mine].anchor();
        game.occupancy.leave(game.characters[bryn].place, crate::game::id_at(bryn));
        game.characters[bryn].place = haven;
        game.occupancy.enter(haven, crate::game::id_at(bryn));
        let mut events = alloc::vec::Vec::new();
        game.converge(me, eq_clock::Tick::new(5), &mut events);
        assert!(matches!(events.as_slice(), [crate::Event::Converged { .. }]));
        assert!(game.have_met(game.zones[mine].anchor(), game.zones[theirs].anchor()));
        events.clear();
        game.converge(me, eq_clock::Tick::new(6), &mut events);
        assert!(events.is_empty(), "only the first time");
        let met = |zone: usize| game.zones[zone].history().iter().any(|entry| matches!(entry.what, crate::zone::Chronicle::Met { .. }));
        assert!(met(mine) && met(theirs));
        let _ = &mut solo;
    }
}
