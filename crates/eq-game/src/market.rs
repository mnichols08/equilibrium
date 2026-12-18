//! A land's market: barter at its haven, priced by what is scarce there.
//!
//! There is no coin. Each haven's market holds a stock of every good and
//! values each unit by how scarce that good is there: a good at its usual
//! stock is worth its `value`, one that has run out is worth twice that,
//! and one piled high is worth little. What a land yields itself is cheap
//! there; what it never yields is dear, rare goods from far away dearest.
//!
//! To barter is to sell a lot to the market and buy as much of another
//! good as it pays for, one unit at a time, the price moving with each
//! unit. So:
//!
//! - **Reward.** Carrying a good to a land that lacks it pays far better
//!   than selling it at home: caravans are worth the road.
//! - **Consequence.** The market keeps `MARKET_CUT` percent of what it pays,
//!   keeps any change too small for a whole unit, and every unit sold
//!   lowers the price of the next, so dumping a load pays less and less.
//!
//! Left alone, each market's stock drifts back toward its usual stock: what
//! was sold there is carried off by its people, and what was bought
//! comes in again on the roads.

use crate::types::Resource;

/// Percent of each sale the market keeps.
pub const MARKET_CUT: u64 = 10;

/// How far a market's stock drifts back toward usual, in percent of the
/// difference, each time it drifts.
pub const MARKET_DRIFT_PERCENT: u64 = 25;

/// The usual stock of a common good a land yields.
const NATIVE_COMMON: u64 = 200;
/// The usual stock of a rare good a land yields.
const NATIVE_RARE: u64 = 40;
/// The usual stock of anything a land does not yield.
const FOREIGN: u64 = 10;

/// What a unit of `resource` is worth at its usual stock in a land that
/// yields it, in hundredths.
pub const fn value(resource: Resource) -> u64 {
    match resource {
        Resource::Driftwood | Resource::Kelp => 100,
        Resource::Ore => 200,
        Resource::Planks | Resource::Rope => 600,
        Resource::Iron => 2_500,
        Resource::Meat | Resource::Salt => 100,
        Resource::Resin | Resource::Sulphur => 300,
        Resource::Obsidian => 400,
        Resource::BogIron => 350,
        Resource::Hide => 150,
        Resource::Leather => 700,
        Resource::Tideglass
        | Resource::Pyregem
        | Resource::Lumincrystal
        | Resource::Mirrorsand
        | Resource::Fossil
        | Resource::Heartwood => 2_000,
    }
}

const fn is_refined(resource: Resource) -> bool {
    resource.is_refined()
}

const fn is_rare(resource: Resource) -> bool {
    matches!(
        resource,
        Resource::Tideglass | Resource::Pyregem | Resource::Lumincrystal | Resource::Mirrorsand | Resource::Fossil | Resource::Heartwood
    )
}

/// Why a barter was refused.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarterRefusal {
    /// There is no market where they stand: only a land's haven has one.
    NoMarket,
    /// They do not carry what they offered.
    DoNotHave,
    /// They offered a good for itself, or nothing at all.
    Pointless,
    /// What they offered would not pay for one unit of what they wanted,
    /// or the market has none of it.
    NotEnough,
}

/// A land's market.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Market {
    #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::padded::array"))]
    stock: [u64; Resource::ALL.len()],
    #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::padded::array"))]
    usual: [u64; Resource::ALL.len()],
    #[cfg_attr(feature = "serde", serde(deserialize_with = "crate::padded::array"))]
    native: [bool; Resource::ALL.len()],
}

/// What a barter came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Barter {
    /// How many units of the wanted good the market gave.
    pub got: u64,
    /// What the market kept, in hundredths: its cut and the change.
    pub kept: u64,
}

impl Market {
    /// The market of a land that yields `natives`, at its usual stock.
    pub fn for_land(natives: &[Resource]) -> Self {
        let mut usual = [FOREIGN; Resource::ALL.len()];
        let mut native = [false; Resource::ALL.len()];
        for &resource in natives {
            native[resource.index()] = true;
            usual[resource.index()] = if is_rare(resource) { NATIVE_RARE } else { NATIVE_COMMON };
        }
        Self { stock: usual, usual, native }
    }

    /// How many units of `resource` the market holds.
    pub const fn stock(&self, resource: Resource) -> u64 {
        self.stock[resource.index()]
    }

    /// Whether the land yields `resource` itself.
    pub const fn yields(&self, resource: Resource) -> bool {
        self.native[resource.index()]
    }

    /// What the next unit of `resource` is worth here, in hundredths.
    pub const fn price(&self, resource: Resource) -> u64 {
        self.price_at(resource, self.stock(resource))
    }

    const fn price_at(&self, resource: Resource, stock: u64) -> u64 {
        let premium = if self.yields(resource) {
            100
        } else if is_refined(resource) {
            150
        } else if is_rare(resource) {
            300
        } else {
            200
        };
        let usual = self.usual[resource.index()];
        value(resource) * premium / 100 * 2 * usual / (usual + stock)
    }

    /// What selling `amount` of `give` for `want` would come to, without
    /// doing it.
    pub fn quote(&self, give: Resource, amount: u64, want: Resource) -> Result<Barter, BarterRefusal> {
        self.clone().barter(give, amount, want)
    }

    /// Sells `amount` of `give` to the market and buys as much of `want`
    /// as that pays for. Nothing changes if it would not buy one unit.
    pub fn barter(&mut self, give: Resource, amount: u64, want: Resource) -> Result<Barter, BarterRefusal> {
        if amount == 0 || give == want {
            return Err(BarterRefusal::Pointless);
        }
        let before = self.clone();
        let mut worth = 0;
        let mut kept = 0;
        for _ in 0..amount {
            let price = self.price(give);
            let cut = price * MARKET_CUT / 100;
            worth += price - cut;
            kept += cut;
            self.stock[give.index()] += 1;
        }
        let mut got = 0;
        while self.stock(want) > 0 {
            let price = self.price(want).max(1);
            if worth < price {
                break;
            }
            worth -= price;
            self.stock[want.index()] -= 1;
            got += 1;
        }
        if got == 0 {
            *self = before;
            return Err(BarterRefusal::NotEnough);
        }
        Ok(Barter { got, kept: kept + worth })
    }

    /// Moves every stock part of the way back toward usual.
    pub fn drift(&mut self) {
        for index in 0..self.stock.len() {
            let (stock, usual) = (self.stock[index], self.usual[index]);
            let step = (stock.abs_diff(usual) * MARKET_DRIFT_PERCENT / 100).max(1).min(stock.abs_diff(usual));
            self.stock[index] = if stock > usual { stock - step } else { stock + step };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shore() -> Market {
        Market::for_land(&[Resource::Ore, Resource::Driftwood, Resource::Kelp, Resource::Tideglass])
    }

    fn forest() -> Market {
        Market::for_land(&[Resource::Ore, Resource::Driftwood, Resource::Heartwood])
    }

    #[test]
    fn what_a_land_yields_is_cheap_there_and_what_it_never_yields_is_dear() {
        let (shore, forest) = (shore(), forest());
        assert_eq!(shore.price(Resource::Tideglass), value(Resource::Tideglass));
        assert_eq!(forest.price(Resource::Tideglass), value(Resource::Tideglass) * 3);
        assert_eq!(forest.price(Resource::Kelp), value(Resource::Kelp) * 2);
    }

    #[test]
    fn carrying_a_good_to_where_it_is_scarce_pays_better_than_selling_it_at_home() {
        let at_home = shore().barter(Resource::Tideglass, 10, Resource::Ore).unwrap();
        let abroad = forest().barter(Resource::Tideglass, 10, Resource::Ore).unwrap();
        assert!(abroad.got > at_home.got * 2, "{} at home, {} abroad", at_home.got, abroad.got);
    }

    #[test]
    fn every_unit_sold_lowers_the_price_of_the_next_so_dumping_pays_less_each_time() {
        let mut market = shore();
        let first = market.barter(Resource::Ore, 100, Resource::Iron).unwrap();
        let second = market.barter(Resource::Ore, 100, Resource::Iron).unwrap();
        assert!(second.got < first.got, "{} then {}", first.got, second.got);
        assert!(market.price(Resource::Ore) < value(Resource::Ore));
    }

    #[test]
    fn the_market_keeps_its_cut_and_the_change() {
        let barter = shore().barter(Resource::Kelp, 30, Resource::Rope).unwrap();
        assert!(barter.got > 0);
        assert!(barter.kept >= 30 * 100 * MARKET_CUT / 100 / 2, "kept {}", barter.kept);
    }

    #[test]
    fn a_barter_that_would_not_buy_one_unit_changes_nothing() {
        let mut market = shore();
        let before = market.clone();
        assert_eq!(market.barter(Resource::Kelp, 1, Resource::Iron), Err(BarterRefusal::NotEnough));
        assert_eq!(market, before);
        assert_eq!(market.barter(Resource::Kelp, 5, Resource::Kelp), Err(BarterRefusal::Pointless));
        assert_eq!(market.barter(Resource::Kelp, 0, Resource::Ore), Err(BarterRefusal::Pointless));
    }

    #[test]
    fn buying_a_market_short_makes_what_is_left_dear_and_it_drifts_back_to_usual() {
        let mut market = forest();
        let before = market.price(Resource::Rope);
        // Buy up rope until the ore offered no longer pays for any.
        while market.barter(Resource::Heartwood, 5, Resource::Rope).is_ok() {}
        assert!(market.stock(Resource::Rope) < FOREIGN);
        assert!(market.price(Resource::Rope) > before);
        for _ in 0..30 {
            market.drift();
        }
        assert_eq!(market, forest(), "back to usual");
    }
}
