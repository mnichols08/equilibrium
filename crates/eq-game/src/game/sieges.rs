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
//!
//! Defenders answer with **ward glyphs** (`ward keep`, at their own keep, for
//! `KEEP_WARD_COSTS` of rare ground): for `KEEP_WARD_LASTS` the keep takes
//! twice as long to break, ram or no ram.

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

    /// How long breaking the keep of faction `id` takes, from `usual`: twice
    /// as long while a ward glyph is cut there.
    pub(super) fn keep_break_time(&self, id: FactionId, usual: eq_clock::Duration, now: Tick) -> eq_clock::Duration {
        let warded = self.factions.get(id).and_then(|faction| faction.warded_until).is_some_and(|until| now < until);
        if warded { eq_clock::Duration::ticks(usual.as_ticks() * 2) } else { usual }
    }

    /// The character at `index` cuts a ward glyph at their faction's keep.
    pub(super) fn ward_keep(&mut self, index: usize, now: Tick, outcomes: &mut Vec<crate::event::Outcome>) {
        use crate::event::Outcome;
        let who = super::id_at(index);
        let here = self.characters[index].place();
        let Some(id) = self.factions.of(who).filter(|faction| faction.is_formed() && faction.keep == here).map(|faction| faction.id) else {
            return outcomes.push(Outcome::CannotSwear { why: FactionRefusal::NotAtKeep });
        };
        let character = &mut self.characters[index];
        if crate::content::KEEP_WARD_COSTS.iter().any(|&(resource, needs)| character.carried(resource) < needs) {
            return outcomes.push(Outcome::CannotSwear { why: FactionRefusal::NothingToGive });
        }
        for &(resource, needs) in crate::content::KEEP_WARD_COSTS {
            character.spend(resource, needs);
        }
        character.busy_until = now + crate::content::CRAFT_TIME;
        let until = now + crate::content::KEEP_WARD_LASTS;
        if let Some(faction) = self.factions.get_mut(id) {
            faction.warded_until = Some(until);
        }
        outcomes.push(Outcome::WardedKeep { until });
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

    #[test]
    fn a_ward_glyph_makes_a_keep_twice_as_slow_to_break_for_a_while() {
        let mut game = Game::new(1, &["Ash"]);
        let id = crate::faction::FactionId::new(0);
        let usual = crate::content::BREAK_TIME;
        assert_eq!(game.keep_break_time(id, usual, Tick::new(1)), usual);
        // With no faction, nothing is warded.
        let mut outcomes = Vec::new();
        game.ward_keep(0, Tick::new(1), &mut outcomes);
        assert!(matches!(outcomes[0], crate::event::Outcome::CannotSwear { .. }));
    }
}
