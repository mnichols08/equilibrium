//! A zone: one territory of the world, with its own ecology, its own
//! anchor and its own name.
//!
//! The world has one map. A zone is a run of that map's places: the
//! ones that were added together when the territory was made. Zones do
//! not share deposits, vitality, a board or a shrine.

use alloc::string::String;
use alloc::vec::Vec;

use eq_clock::Tick;
use eq_meter::Meter;
use eq_world_graph::{Graph, PlaceId};

use crate::biome::Biome;
use crate::bloodline::Bloodline;
use crate::board::Board;
use crate::character::CharacterId;
use crate::content::{CORRUPTION_FADES_EVERY, VITALITY_BANDS};
use crate::event::Event;
use crate::haul::pressure_percent;
use crate::types::{Health, Place};

/// A name cut in a shrine's stones: someone who faded.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Epitaph {
    /// Who they were.
    pub name: String,
    /// Which of their lives ended this way.
    pub life: u32,
    /// When they faded.
    pub at: Tick,
}

/// Something worth remembering in a land's history.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chronicle {
    /// Its house was raised, by its founder.
    Raised,
    /// Its house fell to ruin, nobody of the land having set foot in it
    /// for too long.
    Ruined,
    /// Someone was born into the land: a first life, or a new one.
    Born {
        /// Who.
        who: CharacterId,
        /// Which life.
        life: u32,
    },
    /// One of its people died.
    Died {
        /// Who.
        who: CharacterId,
        /// What killed them.
        by: crate::types::Cause,
    },
    /// Its people met another land's for the first time.
    Met {
        /// The haven of the land its people met.
        other: PlaceId,
    },
    /// One of its people faded, unredeemed.
    Faded {
        /// Who.
        who: CharacterId,
    },
    /// Its mountain erupted.
    Erupted,
    /// The relic was made whole, and the Paradox State began.
    Revelation,
}

/// One line of a land's history.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// When.
    pub at: Tick,
    /// What.
    pub what: Chronicle,
}

/// What the world at large does to every land's deposits this tick.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Weather {
    /// How much of their usual regrowth deposits get, as a percentage.
    pub growth_percent: u32,
    /// The share of their stock a storm tears away this tick, as a
    /// percentage. Zero on a tick with no storm.
    pub storm_percent: u32,
}

/// One territory of the world, with its own ecology.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zone {
    /// The first of its places on the world's map.
    first: u64,
    /// How many places it has.
    places: u64,
    anchor: PlaceId,
    vitality: Meter,
    /// What deaths have cost the zone, fading with time.
    corruption: Meter,
    pub(crate) board: Board,
    pub(crate) shrine: Vec<Epitaph>,
    /// Who was first here, if it was made for a founder.
    pub(crate) founder: Option<CharacterId>,
    /// What its founder called the land.
    pub(crate) name: Option<String>,
    /// What its founder called their house, which those they invite share.
    pub(crate) house: Option<String>,
    /// The bloodline of those first born here.
    pub(crate) bloodline: Bloodline,
    /// Who has joined an Ancestral Rite at its shrine, of what blood, and
    /// when.
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) communing: Vec<(CharacterId, Bloodline, Tick)>,
    /// Until when someone's ascension blesses the land.
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) blessed_until: Option<Tick>,
    /// When its mountain last erupted, if it ever has.
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) erupted_at: Option<Tick>,
    /// Its market, once anyone has traded there. Until then it stands at
    /// its usual stock.
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) market: Option<crate::market::Market>,
    /// Until when its shard's harmony renews its deposits every hour.
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) harmony_until: Option<Tick>,
    /// Whether someone has read its Ruin Inscription and found its vault.
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) vault_opened: bool,
    /// When a spirit storm last swept it.
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) stormed_at: Option<Tick>,
    /// How much spell work has lit it (see `game::light`).
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) light: u64,
    /// When the noise of a fight last drew a lurker up out of its dark.
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) echo_drew_at: Option<Tick>,
    /// Whether its founder has locked its house to all but the keyed.
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) locked: bool,
    /// Whether an Ancestral Rite has unsealed its shrine's vault.
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) ancestral_vault_opened: bool,
    /// Who holds a key to its house, by name.
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) keys: Vec<String>,
    /// When its recent dead died, for the Dying World.
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) recent_deaths: Vec<Tick>,
    /// Until when it suffers an Ecosystem Decay Event.
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) decay_until: Option<Tick>,
    /// The places its founder has named, and what they named them.
    #[cfg_attr(feature = "serde", serde(default))]
    pub(crate) landmarks: Vec<(PlaceId, String)>,
    /// What kind of country it is. The Meeting Ground and the River of
    /// Souls are nobody's country.
    pub(crate) biome: Option<Biome>,
    /// Where its house stands, once its founder has raised it. The
    /// land's own people cannot be struck or robbed there.
    pub(crate) hall: Option<PlaceId>,
    /// Names its founder has invited, lower-cased. Whoever joins the
    /// world under one of them arrives here.
    pub(crate) invited: Vec<String>,
    /// Its history, oldest first.
    pub(crate) history: Vec<Entry>,
    /// When someone of the land last stood in its house.
    pub(crate) tended_at: Tick,
    /// Where its last house stands in ruins, if it fell.
    pub(crate) ruin: Option<PlaceId>,
}

impl Zone {
    /// A zone at full vitality, made of the `places` places of the
    /// world's map from `first` on, with its haven at `anchor`.
    pub(crate) const fn new(first: PlaceId, places: usize, anchor: PlaceId, founder: Option<CharacterId>) -> Self {
        Self {
            first: first.get(),
            places: places as u64,
            anchor,
            vitality: Meter::full(0, 100),
            corruption: Meter::empty(0, 100),
            board: Board::new(),
            shrine: Vec::new(),
            founder,
            name: None,
            house: None,
            bloodline: Bloodline::Tidal,
            biome: Some(Biome::Shoreline),
            communing: Vec::new(),
            blessed_until: None,
            erupted_at: None,
            market: None,
            harmony_until: None,
            vault_opened: false,
            stormed_at: None,
            light: 0,
            echo_drew_at: None,
            locked: false,
            ancestral_vault_opened: false,
            keys: Vec::new(),
            recent_deaths: Vec::new(),
            decay_until: None,
            landmarks: Vec::new(),
            hall: None,
            invited: Vec::new(),
            history: Vec::new(),
            tended_at: Tick::ZERO,
            ruin: None,
        }
    }

    /// Whether `place` is one of this zone's.
    pub const fn contains(&self, place: PlaceId) -> bool {
        place.get() >= self.first && place.get() < self.first + self.places
    }

    /// The ids of the zone's places, in order.
    pub fn place_ids(&self) -> impl Iterator<Item = PlaceId> {
        (self.first..self.first + self.places).map(PlaceId::new)
    }

    /// The zone's haven: where severed spirits are pulled to, where its
    /// board and shrine stand, and where its people begin their lives.
    pub const fn anchor(&self) -> PlaceId {
        self.anchor
    }

    /// Vitality, from 0 to 100.
    pub const fn vitality(&self) -> i64 {
        self.vitality.value()
    }

    /// How much of the zone's vitality deaths are costing it, 0 to 100.
    pub const fn corruption(&self) -> i64 {
        self.corruption.value()
    }

    /// The vitality band.
    pub fn health(&self) -> Health {
        VITALITY_BANDS.band_of(self.vitality.value())
    }

    /// The zone's Contract Board, which stands at its anchor.
    pub const fn board(&self) -> &Board {
        &self.board
    }

    /// The names of those of this zone who faded, oldest first.
    pub fn shrine(&self) -> &[Epitaph] {
        &self.shrine
    }

    /// Who was first here, if the zone was made for a founder.
    pub const fn founder(&self) -> Option<CharacterId> {
        self.founder
    }

    /// What the founder called the land, once they have.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The bloodline of those first born in this land.
    pub const fn bloodline(&self) -> Bloodline {
        self.bloodline
    }

    /// Whether someone's ascension blesses the land at `now`.
    pub fn is_blessed(&self, now: Tick) -> bool {
        self.blessed_until.is_some_and(|until| now < until)
    }

    /// What kind of country it is, if it is a land at all.
    pub const fn biome(&self) -> Option<Biome> {
        self.biome
    }

    /// Where the land's house stands, once it has been raised.
    pub const fn hall(&self) -> Option<PlaceId> {
        self.hall
    }

    /// What the founder called their house, once they have.
    pub fn house(&self) -> Option<&str> {
        self.house.as_deref()
    }

    /// Lifts everything the dead have cost the zone.
    pub(crate) fn cleanse(&mut self) {
        let all = self.corruption.value();
        self.corruption.adjust(-all);
    }

    /// Its history, oldest first.
    pub fn history(&self) -> &[Entry] {
        &self.history
    }

    /// Where its last house stands in ruins, if it fell.
    pub const fn ruin(&self) -> Option<PlaceId> {
        self.ruin
    }

    /// Writes `what` into its history.
    pub(crate) fn record(&mut self, at: Tick, what: Chronicle) {
        self.history.push(Entry { at, what });
    }

    /// Records a death in the zone, which costs it `corruption` vitality.
    pub(crate) fn mourn(&mut self, corruption: i64) {
        self.corruption.adjust(corruption);
    }

    /// Runs one tick of the zone's ecology on its part of `map`.
    ///
    /// `growth_percent` is how much of their usual regrowth the world
    /// allows its deposits; `storm_percent` is the share of their stock
    /// a storm tears away this tick, if one has come.
    pub(crate) fn tick(&mut self, map: &mut Graph<Place>, now: Tick, weather: Weather, events: &mut Vec<Event>) {
        self.grow_deposits(map, weather, events);
        if now.get().is_multiple_of(CORRUPTION_FADES_EVERY.as_ticks()) {
            self.corruption.adjust(-1);
        }
        self.update_vitality(map, events);
    }

    fn grow_deposits(&self, map: &mut Graph<Place>, weather: Weather, events: &mut Vec<Event>) {
        let growth = self.health().growth() * weather.growth_percent / 100;
        for place in self.place_ids() {
            let Some(deposit) = map.place_mut(place).and_then(|data| data.deposit.as_mut()) else { continue };
            let from = deposit.node.quality();
            deposit.node.tick(growth);
            deposit.node.scour(weather.storm_percent);
            let to = deposit.node.quality();
            if from != to {
                events.push(Event::DepositChanged { place, resource: deposit.resource, from, to });
            }
        }
    }

    /// Vitality is 100 minus the average pressure on the zone's deposits,
    /// minus the corruption left by deaths. A deposit that is pristine
    /// and at least half full is under no pressure, so careful use costs
    /// the zone nothing.
    fn update_vitality(&mut self, map: &Graph<Place>, events: &mut Vec<Event>) {
        let (pressure, deposits) = self
            .place_ids()
            .filter_map(|place| map.place(place).and_then(|data| data.deposit.as_ref()))
            .fold((0i64, 0i64), |(pressure, count), deposit| {
                (pressure + i64::from(pressure_percent(&deposit.node)), count + 1)
            });
        let penalty = if deposits == 0 { 0 } else { pressure / deposits };
        let change = self.vitality.set(100 - penalty - self.corruption.value());
        if let Some((from, to)) = VITALITY_BANDS.crossing(change) {
            events.push(Event::VitalityChanged { anchor: self.anchor, from, to });
        }
    }
}
