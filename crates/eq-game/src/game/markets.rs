//! Bartering at a land's market (see `crate::market`).

use alloc::vec::Vec;

use eq_clock::Tick;

use super::Game;
use crate::board::Lot;
use crate::content::{BARTER_TIME, MARKET_DRIFT_EVERY};
use crate::event::Outcome;
use crate::market::{BarterRefusal, Market};
use crate::types::Resource;

impl Game {
    /// The market of the land at `place`, as it stands. A market nobody has
    /// traded at yet stands at its usual stock.
    pub fn market_at(&self, place: eq_world_graph::PlaceId) -> Market {
        let zone = self.zone_index(place);
        self.zones[zone].market.clone().unwrap_or_else(|| self.usual_market(zone))
    }

    /// The market of the land `zone`, at its usual stock: it yields what
    /// can be gathered in the land.
    fn usual_market(&self, zone: usize) -> Market {
        let mut natives: Vec<Resource> = self.zones[zone]
            .place_ids()
            .filter_map(|place| self.map.place(place)?.deposit.as_ref().map(|deposit| deposit.resource))
            .collect();
        // What working them turns up there is the land's own too.
        if let Some(biome) = self.zones[zone].biome() {
            let found: Vec<Resource> = natives.iter().filter_map(|&resource| biome.byproduct(resource)).collect();
            natives.extend(found);
        }
        natives.sort_unstable_by_key(|resource| resource.index());
        natives.dedup();
        Market::for_land(&natives)
    }

    /// Sells `give` at the market where the character at `index` stands, for
    /// as much of `want` as it pays for.
    pub(super) fn barter(&mut self, index: usize, give: Lot, want: Resource, now: Tick, outcomes: &mut Vec<Outcome>) {
        let place = self.characters[index].place();
        let zone = self.zone_index(place);
        // Every haven has a market, but the dead trade nothing at the river.
        if place != self.zones[zone].anchor() || Some(place) == self.river {
            return outcomes.push(Outcome::CannotBarter { why: BarterRefusal::NoMarket });
        }
        if self.characters[index].carried(give.resource) < give.amount {
            return outcomes.push(Outcome::CannotBarter { why: BarterRefusal::DoNotHave });
        }
        let mut market = self.market_at(place);
        match market.barter(give.resource, give.amount, want) {
            Err(why) => outcomes.push(Outcome::CannotBarter { why }),
            Ok(barter) => {
                self.zones[zone].market = Some(market);
                let mut delivery = Vec::new();
                let got = self.deliver(index, zone, barter.got, now, &mut delivery);
                let character = &mut self.characters[index];
                character.spend(give.resource, give.amount);
                character.stow(want, got);
                character.busy_until = now + BARTER_TIME;
                outcomes.push(Outcome::Bartered { gave: give, got: Lot { resource: want, amount: got } });
                outcomes.extend(delivery);
            }
        }
    }

    /// Every market drifts back toward its usual stock.
    pub(super) fn drift_markets(&mut self, now: Tick) {
        if !now.get().is_multiple_of(MARKET_DRIFT_EVERY.as_ticks()) {
            return;
        }
        for zone in &mut self.zones {
            if let Some(market) = zone.market.as_mut() {
                market.drift();
            }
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
    use crate::event::{Event, Outcome};
    use crate::game::{id_at, Game};
    use crate::market::BarterRefusal;
    use crate::types::Resource;
    use crate::Solo;

    fn outcome(events: &[Event]) -> Option<&Outcome> {
        events.iter().find_map(|event| match event {
            Event::Character { who, outcome } if *who == id_at(0) => Some(outcome),
            _ => None,
        })
    }

    fn barter(game: &mut Game, give: Lot, want: Resource, at: u64) -> Option<Outcome> {
        let mut events = Vec::new();
        game.apply(&Command { who: id_at(0), action: Action::Barter { give, want } }, Tick::new(at), &mut events);
        outcome(&events).cloned()
    }

    #[test]
    fn at_the_haven_a_lot_is_bartered_for_what_the_market_pays_and_nowhere_else() {
        let mut game = Solo::founded(7, "Wren").game().clone();
        let haven = game.characters[0].place();
        assert_eq!(haven, game.zone_at(haven).anchor());
        game.characters[0].stow(Resource::Ore, 100);
        let ore = Lot { resource: Resource::Ore, amount: 100 };
        let Some(Outcome::Bartered { gave, got }) = barter(&mut game, ore, Resource::Iron, 1) else { panic!("bartered") };
        assert_eq!(gave, ore);
        assert_eq!(got.resource, Resource::Iron);
        assert!(got.amount > 0);
        assert_eq!(game.characters[0].carried(Resource::Ore), 0);
        assert_eq!(game.characters[0].carried(Resource::Iron), got.amount);
        assert_eq!(game.market_at(haven).stock(Resource::Ore), crate::market::Market::for_land(&[Resource::Ore]).stock(Resource::Ore) + 100);
        // Not what you do not carry.
        assert_eq!(barter(&mut game, ore, Resource::Iron, 100), Some(Outcome::CannotBarter { why: BarterRefusal::DoNotHave }));
        // Not away from the haven.
        let out = game.map.exits(haven)[0].label.clone();
        let mut events = Vec::new();
        game.apply(&Command::go(id_at(0), &out), Tick::new(200), &mut events);
        game.characters[0].stow(Resource::Ore, 10);
        game.characters[0].busy_until = Tick::ZERO;
        let some = Lot { resource: Resource::Ore, amount: 10 };
        assert_eq!(barter(&mut game, some, Resource::Iron, 400), Some(Outcome::CannotBarter { why: BarterRefusal::NoMarket }));
    }

    #[test]
    fn markets_drift_back_to_usual() {
        let mut game = Solo::founded(7, "Wren").game().clone();
        let haven = game.characters[0].place();
        let usual = game.market_at(haven);
        game.characters[0].stow(Resource::Ore, 300);
        barter(&mut game, Lot { resource: Resource::Ore, amount: 300 }, Resource::Iron, 1);
        assert_ne!(game.market_at(haven), usual);
        for hour in 1..=40 {
            game.drift_markets(Tick::new(crate::content::MARKET_DRIFT_EVERY.as_ticks() * hour));
        }
        assert_eq!(game.market_at(haven), usual);
    }
}
