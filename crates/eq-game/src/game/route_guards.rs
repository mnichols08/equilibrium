//! Safe trade routes in the Era of Rebuilding (design doc 6; decided by
//! Mikey, 2026-12-18: "safe trade routes are protected by guards but
//! anyone can still attack or be attacked on meeting grounds").
//!
//! While the world rebuilds, the Meeting Ground is watched by the route
//! guards. Anyone may still strike anyone there; but whoever strikes
//! someone who was not fair game is struck in turn by the guards for
//! [`ROUTE_GUARD_HARM`] (never the last of their health).
//!
//! - **Reward.** Traders and travellers on the Meeting Ground are safe
//!   enough to trade: an ambush there costs the ambusher dear.
//! - **Consequence.** The guards keep the peace only in good times: in
//!   the Eras of Conflict and the Void, the Meeting Ground is as open as
//!   anywhere. And they punish, they do not prevent.

use alloc::vec::Vec;

use super::Game;
use crate::content::ROUTE_GUARD_HARM;
use crate::era::Era;
use crate::event::Outcome;

impl Game {
    /// Whether the route guards watch over where the character at `index` stands.
    pub(crate) fn guarded_route(&self, index: usize) -> bool {
        self.era == Era::Rebuilding && Some(self.characters[index].place()) == self.meeting_ground()
    }

    /// The route guards answer an unjust blow struck by the character at `index`.
    pub(super) fn route_guards_answer(&mut self, index: usize, outcomes: &mut Vec<Outcome>) {
        if !self.guarded_route(index) {
            return;
        }
        let character = &mut self.characters[index];
        let harm = ROUTE_GUARD_HARM.min(character.health().saturating_sub(1));
        character.mend(-i64::from(harm));
        outcomes.push(Outcome::RouteGuardsStruck { harm });
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use crate::content::ROUTE_GUARD_HARM;
    use crate::era::Era;
    use crate::event::Outcome;
    use crate::game::{id_at, Game};

    #[test]
    fn the_route_guards_answer_an_unjust_blow_on_the_meeting_ground_in_good_times() {
        let mut game = Game::new_world(7, 2, &[]);
        let ground = game.meeting_ground().expect("a meeting ground");
        let mut events = Vec::new();
        eq_events::World::apply(&mut game, &crate::command::Command::join(id_at(0), "Ash"), eq_clock::Tick::ZERO, &mut events);
        game.occupancy.leave(game.characters[0].place, id_at(0));
        game.characters[0].place = ground;
        game.occupancy.enter(ground, id_at(0));
        assert!(game.guarded_route(0));
        let mut outcomes = Vec::new();
        game.route_guards_answer(0, &mut outcomes);
        assert_eq!(outcomes, [Outcome::RouteGuardsStruck { harm: ROUTE_GUARD_HARM }]);
        assert_eq!(game.characters[0].health(), 100 - ROUTE_GUARD_HARM);
        game.era = Era::Conflict;
        assert!(!game.guarded_route(0), "in hard times nobody keeps the routes");
    }
}
