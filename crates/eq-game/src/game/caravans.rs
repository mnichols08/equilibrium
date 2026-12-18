//! Caravans (design doc 8): goods carried between markets, worth more
//! for the risk of the road.
//!
//! At their own land's haven, anyone carrying at least [`CARAVAN_LOAD`]
//! can set out as a caravan.
//!
//! - **Reward.** The first barter they make at another land's market pays
//!   [`CARAVAN_PERCENT`] of what it would, and the caravan is delivered.
//! - **Consequence.** Until then everyone can see what they are: anyone may
//!   strike them outside a haven without Infamy, and their death ends it.

use alloc::vec::Vec;

use super::Game;
use crate::content::{CARAVAN_LOAD, CARAVAN_PERCENT};
use crate::event::{CaravanRefusal, Outcome};
use eq_clock::Tick;

impl crate::character::Character {
    /// Whether they are a caravan on the road.
    pub const fn is_caravan(&self) -> bool {
        self.caravan.is_some()
    }
}

impl Game {
    /// Sets the character at `index` out as a caravan from their land's haven.
    pub(super) fn set_out(&mut self, index: usize, outcomes: &mut Vec<Outcome>) {
        let character = &self.characters[index];
        let home = self.zones[self.land_of(character)].anchor();
        let why = if character.caravan.is_some() {
            Some(CaravanRefusal::AlreadyOnTheRoad)
        } else if character.place() != home {
            Some(CaravanRefusal::NotAtHome)
        } else if character.carried_total() < CARAVAN_LOAD {
            Some(CaravanRefusal::TooLight)
        } else {
            None
        };
        if let Some(why) = why {
            return outcomes.push(Outcome::CannotCaravan { why });
        }
        let land = self.land_of(&self.characters[index]);
        let load = self.characters[index].carried_total();
        self.characters[index].caravan = Some(land);
        outcomes.push(Outcome::SetOut { load });
    }

    /// What a caravan's barter at `zone`'s market `got` comes to: more,
    /// and the caravan is delivered, if it is another land's market.
    pub(super) fn deliver(&mut self, index: usize, zone: usize, got: u64, _now: Tick, outcomes: &mut Vec<Outcome>) -> u64 {
        match self.characters[index].caravan {
            Some(from) if from != zone => {
                self.characters[index].caravan = None;
                let paid = got * CARAVAN_PERCENT / 100;
                outcomes.push(Outcome::Delivered { bonus: paid - got });
                paid
            }
            _ => got,
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;
    use eq_events::World;

    use crate::board::Lot;
    use crate::command::{Action, Command};
    use crate::content::{CARAVAN_LOAD, CARAVAN_PERCENT};
    use crate::event::{CaravanRefusal, Event, Outcome};
    use crate::game::{id_at, Game};
    use crate::types::Resource;

    fn act(game: &mut Game, who: usize, action: Action, at: u64) -> Vec<Outcome> {
        let mut events = Vec::new();
        game.apply(&Command { who: id_at(who), action }, Tick::new(at), &mut events);
        events
            .into_iter()
            .filter_map(|event| match event {
                Event::Character { who: actor, outcome } if actor == id_at(who) => Some(outcome),
                _ => None,
            })
            .collect()
    }

    fn move_to(game: &mut Game, who: usize, place: eq_world_graph::PlaceId) {
        game.occupancy.leave(game.characters[who].place, id_at(who));
        game.characters[who].place = place;
        game.occupancy.enter(place, id_at(who));
        game.characters[who].busy_until = Tick::ZERO;
    }

    #[test]
    fn a_caravan_is_paid_more_at_another_lands_market_and_is_fair_game_on_the_road() {
        let mut game = Game::new_world(7, 2, &[]);
        let mut events = Vec::new();
        game.apply(&Command::join(id_at(0), "Ash"), Tick::ZERO, &mut events);
        game.apply(&Command::join(id_at(1), "Bryn"), Tick::ZERO, &mut events);
        let haven_of = |game: &Game, who: usize| game.zone_at(game.characters[who].home()).anchor();
        let (ash_home, bryn_home) = (haven_of(&game, 0), haven_of(&game, 1));
        assert_ne!(ash_home, bryn_home);
        assert_eq!(game.characters[0].place(), ash_home);

        // Too light to bother with, and only from home.
        assert_eq!(act(&mut game, 0, Action::Caravan, 1), [Outcome::CannotCaravan { why: CaravanRefusal::TooLight }]);
        game.characters[0].stow(Resource::Ore, CARAVAN_LOAD);
        move_to(&mut game, 0, bryn_home);
        assert_eq!(act(&mut game, 0, Action::Caravan, 2), [Outcome::CannotCaravan { why: CaravanRefusal::NotAtHome }]);
        move_to(&mut game, 0, ash_home);
        assert_eq!(act(&mut game, 0, Action::Caravan, 3), [Outcome::SetOut { load: CARAVAN_LOAD }]);
        assert!(game.characters[0].is_caravan() && game.is_fair_game(id_at(1), id_at(0)), "a caravan is fair game");

        // What the same lot fetches at Bryn's market, caravan or not.
        let lot = Lot { resource: Resource::Ore, amount: 50 };
        let mut plain = game.clone();
        plain.characters[0].caravan = None;
        move_to(&mut plain, 0, bryn_home);
        let Some(Outcome::Bartered { got: usual, .. }) = act(&mut plain, 0, Action::Barter { give: lot, want: Resource::Iron }, 10).pop() else {
            panic!("bartered")
        };
        move_to(&mut game, 0, bryn_home);
        let outcomes = act(&mut game, 0, Action::Barter { give: lot, want: Resource::Iron }, 10);
        let got = outcomes.iter().find_map(|outcome| match outcome {
            Outcome::Bartered { got, .. } => Some(got.amount),
            _ => None,
        });
        assert_eq!(got, Some(usual.amount * CARAVAN_PERCENT / 100));
        assert!(outcomes.iter().any(|outcome| matches!(outcome, Outcome::Delivered { .. })));
        assert!(!game.characters[0].is_caravan(), "delivered");
    }
}
