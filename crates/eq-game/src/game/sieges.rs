//! Sieges: how a faction's keep falls (design doc 11, "Territory Sieges").
//!
//! A faction's markers can be broken by anyone at any time, but its keep
//! (the house its charter was opened at, whose fall ends the faction) holds
//! except in the world's siege window: the last `SIEGE_WINDOW` of every
//! `SIEGE_CYCLE` (each day's last two hours). Even then, breaking it takes besiegers of at least
//! `SIEGE_BLOODLINES` bloodlines standing at it together, none of them
//! sworn to it.
//!
//! - **Reward.** A keep that falls ends its faction, and half its vault
//!   spills there for the taking. A siege engine, a ram, carried into the
//!   siege breaks the keep in `RAM_BREAK_TIME` instead of the usual time,
//!   and is spent.
//! - **Consequence.** While the window is open the keep shelters nobody:
//!   defenders and besiegers alike may be struck there. Breaking still
//!   taints the breaker, as breaking any marker does.

use alloc::vec::Vec;

use eq_clock::Tick;
use eq_world_graph::PlaceId;

use super::Game;
use crate::bloodline::Bloodline;
use crate::content::{SIEGE_BLOODLINES, SIEGE_CYCLE, SIEGE_WINDOW};
use crate::event::Event;
use crate::faction::{FactionId, FactionRefusal};

impl Game {
    /// Whether the world's siege window is open at `now`.
    pub fn siege_window(now: Tick) -> bool {
        let into = now.get() % SIEGE_CYCLE.as_ticks();
        into >= SIEGE_CYCLE.as_ticks() - SIEGE_WINDOW.as_ticks()
    }

    /// Whether the siege window is open: keeps shelter nobody.
    pub const fn under_siege(&self) -> bool {
        self.siege_open
    }

    /// Tells the world when the siege window opens and when it shuts.
    pub(super) fn tend_sieges(&mut self, now: Tick, events: &mut Vec<Event>) {
        let open = Self::siege_window(now);
        if open != self.siege_open {
            self.siege_open = open;
            events.push(Event::SiegeWindow { open });
        }
    }

    /// Whether someone standing at `keep`, the keep of faction `id`, may
    /// begin to break it now.
    pub(super) fn may_besiege(&self, id: FactionId, keep: PlaceId) -> Result<(), FactionRefusal> {
        if !self.siege_open {
            return Err(FactionRefusal::KeepHolds);
        }
        let Some(faction) = self.factions.get(id) else { return Err(FactionRefusal::NothingToBreak) };
        let mut bloods: Vec<Bloodline> = Vec::new();
        for &who in self.occupants(keep) {
            let Some(character) = self.character(who) else { continue };
            if !character.is_spirit() && !faction.has(who) && !bloods.contains(&character.bloodline()) {
                bloods.push(character.bloodline());
            }
        }
        if bloods.len() < SIEGE_BLOODLINES {
            return Err(FactionRefusal::TooFewBesiegers);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;

    use crate::content::{SIEGE_CYCLE, SIEGE_WINDOW};
    use crate::event::Event;
    use crate::game::Game;

    #[test]
    fn the_siege_window_opens_for_the_end_of_each_day_and_the_world_hears() {
        let mut game = Game::new(1, &["Ash"]);
        let mut events = Vec::new();
        game.tend_sieges(Tick::ZERO, &mut events);
        assert!(events.is_empty() && !game.under_siege());
        let opens = SIEGE_CYCLE.as_ticks() - SIEGE_WINDOW.as_ticks();
        game.tend_sieges(Tick::new(opens - 1), &mut events);
        assert!(events.is_empty());
        game.tend_sieges(Tick::new(opens), &mut events);
        assert_eq!(events, [Event::SiegeWindow { open: true }]);
        assert!(game.under_siege());
        events.clear();
        game.tend_sieges(Tick::new(SIEGE_CYCLE.as_ticks()), &mut events);
        assert_eq!(events, [Event::SiegeWindow { open: false }]);
    }
}
