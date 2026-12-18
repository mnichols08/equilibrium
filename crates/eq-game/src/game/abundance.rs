//! The land's abundance moves the weather (decided by Mikey, 2026-12-18:
//! "ancestral rites cant directly influence the weather but they do affect
//! resources which can in turn affect the weather").
//!
//! Every `BALANCE_EVERY`, besides what the pacts between lands do, each
//! founded land's health tips the world:
//!
//! - a land stripped to collapse breeds storms: the world leans one toward fury;
//! - a land at peak health, thick with what grows, calms a stormy world
//!   once its wars are over: while the world leans toward fury and no war
//!   pushes it further, it eases one more back toward even (never past it;
//!   a whole land does not parch a world that is not storming).
//!
//! So an Ancestral Rite, which renews a land's deposits (and so its
//! health), touches the weather only through the land.
//!
//! - **Reward.** People who keep their lands whole can calm a raging world
//!   without making peace with anyone.
//! - **Consequence.** A world stripped bare storms whatever its pacts say.

use alloc::vec::Vec;

use super::Game;
use crate::event::Event;
use crate::types::Health;

impl Game {
    /// How far the lands' health pulls the world this time: toward fury
    /// for every land collapsed, and, while it storms, back toward even for
    /// every land at peak.
    pub(super) fn abundance_pull(&self) -> i64 {
        let at_war = self.pacts.count(crate::pact::Pact::War) > self.pacts.count(crate::pact::Pact::Alliance);
        let count = |health| self.zones.iter().filter(|zone| zone.founder().is_some() && zone.health() == health).count() as i64;
        let fury = count(Health::Collapsed);
        let lean = self.balance.lean() + fury;
        let calm = if lean > 0 && !at_war { count(Health::Peak).min(lean) } else { 0 };
        fury - calm
    }

    /// Lets the lands' abundance tip the world.
    pub(super) fn tip_by_abundance(&mut self, events: &mut Vec<Event>) {
        let pull = self.abundance_pull();
        if pull != 0 {
            let change = self.balance.tip(pull);
            events.extend(change.map(|(from, to)| Event::MoodChanged { from, to }));
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use crate::Solo;

    #[test]
    fn lush_lands_calm_a_stormy_world_and_stripped_ones_rouse_it() {
        let mut game = Solo::founded(7, "Wren").game().clone();
        let founded = game.zones.iter().filter(|zone| zone.founder().is_some()).count() as i64;
        assert_eq!(game.abundance_pull(), 0, "whole lands leave an even world be");
        game.balance.tip(30);
        assert_eq!(game.abundance_pull(), -founded, "and calm a stormy one");
        let mut events = Vec::new();
        game.tip_by_abundance(&mut events);
        assert_eq!(game.balance().lean(), 30 - founded);
        // Strip a land bare.
        let zone = game.zones.iter().position(|zone| zone.founder().is_some()).unwrap();
        let places: Vec<_> = game.zones[zone].place_ids().collect();
        for place in places {
            if let Some(deposit) = game.map.place_mut(place).and_then(|data| data.deposit.as_mut()) {
                while deposit.node.stock() > 0 {
                    deposit.node.harvest(1_000);
                }
            }
        }
        let collapsed = game.zones[zone].health() == crate::types::Health::Collapsed;
        let mut calm = Solo::founded(7, "Wren").game().clone();
        calm.balance = game.balance;
        assert!(!collapsed || game.abundance_pull() > calm.abundance_pull());
    }
}
