//! Two more kinds of contract (design doc 9.3): supply orders and
//! cleansing contracts.
//!
//! **Supply orders.** At a board, someone sworn to a formed faction puts
//! up an order for refined goods (iron, planks or rope) to be brought to
//! their faction's keep, and what it pays. The pay leaves their pack at
//! once and is held until the goods are physically delivered: whoever
//! brings them to the keep (`supply <number>`) puts them in the vault and
//! is paid on the spot.
//!
//! **Cleansing contracts.** At a land's board, anyone may put up a reward
//! for lifting that land's corruption. It is paid, in equal shares, to
//! everyone whose Ancestral Rite lifts it.
//!
//! - **Reward.** Gatherers and traders are paid for carrying what a
//!   faction needs, and for mending a land nobody of their own may care
//!   about.
//! - **Consequence.** What is put up is locked away until the work is
//!   done. Like any contract, an order or a cleansing nobody takes up
//!   comes down after `CONTRACT_LASTS`, and what it held waits at its
//!   board for the one who put it up.

use alloc::vec::Vec;

use eq_clock::Tick;

use super::{id_at, Game};
use crate::board::{Cleansing, ContractId, Lot, Order, TradeRefusal};
use crate::content::{BOARD_TIME, CONTRACT_LASTS};
use crate::event::{Event, Outcome};

impl Game {
    /// Every supply order open, oldest first.
    pub fn orders(&self) -> &[Order] {
        &self.orders
    }

    /// Every cleansing contract open, oldest first.
    pub fn cleansings(&self) -> &[Cleansing] {
        &self.cleansings
    }

    fn next_order_id(&mut self) -> ContractId {
        self.next_order += 1;
        ContractId::new(self.next_order)
    }

    /// The character at `index` orders `want` brought to their faction's
    /// keep, for `pay`.
    pub(super) fn order(&mut self, index: usize, want: Lot, pay: Lot, now: Tick, outcomes: &mut Vec<Outcome>) {
        let who = id_at(index);
        let checked = self.at_the_board(index).and_then(|()| {
            let faction = self.factions.of(who).filter(|faction| faction.is_formed()).ok_or(TradeRefusal::NoFaction)?;
            if !want.resource.is_refined() {
                return Err(TradeRefusal::NotRefined);
            }
            if want.amount == 0 || pay.amount == 0 {
                return Err(TradeRefusal::Empty);
            }
            if self.orders.iter().filter(|order| order.by == who).count() >= crate::content::MOST_CONTRACTS_EACH {
                return Err(TradeRefusal::TooMany);
            }
            Ok(faction.keep)
        });
        let keep = match checked {
            Ok(keep) => keep,
            Err(why) => return outcomes.push(Outcome::CannotTrade { why }),
        };
        if !self.characters[index].spend(pay.resource, pay.amount) {
            return outcomes.push(Outcome::CannotTrade { why: TradeRefusal::CannotPay });
        }
        self.characters[index].busy_until = now + BOARD_TIME;
        let id = self.next_order_id();
        let board = self.characters[index].place();
        self.orders.push(Order { id, by: who, keep, board, want, pay, until: now + CONTRACT_LASTS });
        outcomes.push(Outcome::Ordered { id, want, pay });
    }

    /// The character at `index` delivers order `id` at the keep it is for.
    pub(super) fn supply(&mut self, index: usize, id: ContractId, now: Tick, outcomes: &mut Vec<Outcome>) {
        let who = id_at(index);
        let Some(slot) = self.orders.iter().position(|order| order.id == id) else {
            return outcomes.push(Outcome::CannotTrade { why: TradeRefusal::NoSuchContract });
        };
        let order = self.orders[slot];
        let checked = if order.by == who {
            Err(TradeRefusal::YourOwn)
        } else if self.characters[index].place() != order.keep {
            Err(TradeRefusal::NotAtKeep)
        } else if self.characters[index].carried(order.want.resource) < order.want.amount {
            Err(TradeRefusal::CannotPay)
        } else {
            Ok(())
        };
        if let Err(why) = checked {
            return outcomes.push(Outcome::CannotTrade { why });
        }
        let Some(faction) = self.factions.holding_keep_mut(order.keep) else {
            return outcomes.push(Outcome::CannotTrade { why: TradeRefusal::NoFaction });
        };
        faction.vault[order.want.resource.index()] += order.want.amount;
        self.orders.remove(slot);
        let supplier = &mut self.characters[index];
        supplier.spend(order.want.resource, order.want.amount);
        supplier.stow(order.pay.resource, order.pay.amount);
        supplier.busy_until = now + BOARD_TIME;
        outcomes.push(Outcome::Supplied { id, gave: order.want, paid: order.pay });
    }

    /// The character at `index` puts up `reward` for lifting the corruption
    /// of the land whose board they stand at.
    pub(super) fn post_cleansing(&mut self, index: usize, reward: Lot, now: Tick, outcomes: &mut Vec<Outcome>) {
        let who = id_at(index);
        let land = self.characters[index].place();
        let checked = self.at_the_board(index).and_then(|()| {
            if reward.amount == 0 {
                Err(TradeRefusal::Empty)
            } else if self.zone_at(land).corruption() == 0 {
                Err(TradeRefusal::NothingToCleanse)
            } else {
                Ok(())
            }
        });
        if let Err(why) = checked {
            return outcomes.push(Outcome::CannotTrade { why });
        }
        if !self.characters[index].spend(reward.resource, reward.amount) {
            return outcomes.push(Outcome::CannotTrade { why: TradeRefusal::CannotPay });
        }
        self.characters[index].busy_until = now + BOARD_TIME;
        let id = self.next_order_id();
        self.cleansings.push(Cleansing { id, by: who, land, reward, until: now + CONTRACT_LASTS });
        outcomes.push(Outcome::CleansingPosted { id, reward });
    }

    /// The corruption of the land with haven `land` has been lifted by
    /// `voices`: every cleansing contract on it pays them, in equal shares,
    /// at its board. Whatever does not divide evenly goes to the first.
    pub(super) fn pay_cleansings(&mut self, land: eq_world_graph::PlaceId, voices: &[crate::CharacterId], events: &mut Vec<Event>) {
        if voices.is_empty() {
            return;
        }
        let (paid, kept): (Vec<Cleansing>, Vec<Cleansing>) = self.cleansings.iter().partition(|cleansing| cleansing.land == land);
        self.cleansings = kept;
        let zone = self.zone_index(land);
        for cleansing in paid {
            let share = cleansing.reward.amount / voices.len() as u64;
            let rest = cleansing.reward.amount - share * voices.len() as u64;
            for (n, &voice) in voices.iter().enumerate() {
                let amount = share + if n == 0 { rest } else { 0 };
                let lot = Lot { resource: cleansing.reward.resource, amount };
                self.zones[zone].board.hold_for(voice, lot);
                events.push(Event::Character { who: voice, outcome: Outcome::CleansingPaid { reward: lot } });
            }
        }
    }

    /// Orders and cleansings nobody took up come down; what they held
    /// waits at their board.
    pub(super) fn expire_orders(&mut self, now: Tick, events: &mut Vec<Event>) {
        let (gone, open): (Vec<Order>, Vec<Order>) = self.orders.iter().partition(|order| order.until <= now);
        self.orders = open;
        for order in gone {
            let zone = self.zone_index(order.board);
            self.zones[zone].board.hold_for(order.by, order.pay);
            events.push(Event::Character { who: order.by, outcome: Outcome::ContractExpired { id: order.id, give: order.pay, at: order.board } });
        }
        let (gone, open): (Vec<Cleansing>, Vec<Cleansing>) = self.cleansings.iter().partition(|cleansing| cleansing.until <= now);
        self.cleansings = open;
        for cleansing in gone {
            let zone = self.zone_index(cleansing.land);
            self.zones[zone].board.hold_for(cleansing.by, cleansing.reward);
            let outcome = Outcome::ContractExpired { id: cleansing.id, give: cleansing.reward, at: cleansing.land };
            events.push(Event::Character { who: cleansing.by, outcome });
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;
    use eq_events::World;

    use crate::board::{Lot, TradeRefusal};
    use crate::command::{Action, Command};
    use crate::event::{Event, Outcome};
    use crate::game::{id_at, Game};
    use crate::types::Resource;
    use crate::Solo;

    fn act(game: &mut Game, who: usize, action: Action, at: u64) -> Option<Outcome> {
        let mut events = Vec::new();
        game.characters[who].busy_until = Tick::ZERO;
        game.apply(&Command { who: id_at(who), action }, Tick::new(at), &mut events);
        events.iter().find_map(|event| match event {
            Event::Character { who: actor, outcome } if *actor == id_at(who) => Some(outcome.clone()),
            _ => None,
        })
    }

    #[test]
    fn an_order_is_only_for_refined_goods_by_someone_sworn() {
        let mut game = Solo::founded(7, "Wren").game().clone();
        game.characters[0].stow(Resource::Ore, 100);
        let iron = Lot { resource: Resource::Iron, amount: 5 };
        let ore = Lot { resource: Resource::Ore, amount: 60 };
        assert_eq!(act(&mut game, 0, Action::Order { want: iron, pay: ore }, 1), Some(Outcome::CannotTrade { why: TradeRefusal::NoFaction }));
    }

    #[test]
    fn a_cleansing_is_paid_in_shares_to_those_whose_rite_lifts_the_corruption() {
        let mut game = Solo::founded(7, "Wren").game().clone();
        let land = game.characters[0].place();
        let zone = game.zone_index(land);
        let ore = Lot { resource: Resource::Ore, amount: 31 };
        game.characters[0].stow(Resource::Ore, 31);
        assert_eq!(act(&mut game, 0, Action::Cleansing(ore), 1), Some(Outcome::CannotTrade { why: TradeRefusal::NothingToCleanse }));
        game.zones[zone].mourn(10);
        assert!(matches!(act(&mut game, 0, Action::Cleansing(ore), 2), Some(Outcome::CleansingPosted { .. })));
        assert_eq!(game.characters[0].carried(Resource::Ore), 0);
        let voices = [id_at(1), id_at(2), id_at(3)];
        let mut events = Vec::new();
        game.pay_cleansings(land, &voices, &mut events);
        assert!(game.cleansings().is_empty());
        let owed: Vec<u64> = voices.iter().map(|&voice| game.zones[zone].board.owed_to(voice)[Resource::Ore.index()]).collect();
        assert_eq!(owed, [11, 10, 10]);
    }

    #[test]
    fn what_nobody_took_up_comes_down_and_waits_at_its_board() {
        let mut game = Solo::founded(7, "Wren").game().clone();
        let land = game.characters[0].place();
        let zone = game.zone_index(land);
        game.zones[zone].mourn(10);
        game.characters[0].stow(Resource::Ore, 20);
        act(&mut game, 0, Action::Cleansing(Lot { resource: Resource::Ore, amount: 20 }), 1);
        let mut events = Vec::new();
        game.expire_orders(Tick::new(1) + crate::content::CONTRACT_LASTS, &mut events);
        assert!(game.cleansings().is_empty());
        assert_eq!(game.zones[zone].board.owed_to(id_at(0))[Resource::Ore.index()], 20);
    }

    #[test]
    fn a_headhunt_is_paid_not_for_the_death_but_to_whoever_takes_the_soul_relic() {
        let mut game = Game::new(1, &["Ash", "Bryn", "Cole"]);
        let amount = crate::content::LEAST_BOUNTY_ON_NEWCOMER;
        game.characters[0].stow(Resource::Ore, amount);
        game.characters[1].stow(Resource::Ore, 10);
        let price = Lot { resource: Resource::Ore, amount };
        assert!(matches!(act(&mut game, 0, Action::Headhunt { on: id_at(1), reward: price }, 1), Some(Outcome::BountyPosted { .. })));
        // Cole kills Bryn: no pay for the death.
        let mut events = Vec::new();
        game.fell(1, crate::types::Cause::Character(id_at(2)), 0, Tick::new(2), &mut events);
        assert!(!events.iter().any(|event| matches!(event, Event::Character { outcome: Outcome::BountyEarned { .. }, .. })));
        // Ash takes Bryn's Soul Relic, and is paid.
        let took = act(&mut game, 0, Action::Take, 3);
        assert!(matches!(took, Some(Outcome::BountyEarned { reward, .. }) if reward == price), "{took:?}");
        assert_eq!(game.zones[0].board.owed_to(id_at(0))[Resource::Ore.index()], amount);
    }
}
