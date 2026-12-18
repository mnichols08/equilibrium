//! The Six-Shard Relic's shards: one in every founded land, each of its
//! land's biome, guarded until someone brings its guardian down.

use eq_world_graph::PlaceId;

use crate::biome::Biome;
use crate::bloodline::Bloodline;
use crate::character::CharacterId;
use crate::creature::CreatureKind;

/// A shard of the relic, and where it is.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shard {
    /// The biome it was broken into, which names it.
    pub biome: Biome,
    /// Where its guardian stands over it, and where it goes home to.
    pub home: PlaceId,
    /// Where it is now.
    pub at: ShardAt,
}

/// Where a shard is.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShardAt {
    /// Under its guardian, at this place.
    Guarded(PlaceId),
    /// On the ground here, for anyone living to take.
    Lying(PlaceId),
    /// In someone's hands. It falls where they do.
    Carried(CharacterId),
    /// Set into the monument on the Meeting Ground.
    Set,
    /// Bound for good to this spirit, who became its land's protector.
    Bound(CharacterId),
}

/// What a holder can do with a shard.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShardPath {
    /// Set it into the monument on the Meeting Ground.
    Set,
    /// Wring its power out, at the cost of its land.
    Dominion,
    /// Give it to its own land, to mend it.
    Harmony,
    /// Give up this life to be bound to it, protecting your land for good.
    Transcend,
}

impl ShardPath {
    /// The word a player types for it.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Set => "set",
            Self::Dominion => "dominion",
            Self::Harmony => "harmony",
            Self::Transcend => "transcend",
        }
    }
}

/// Why a shard could not be taken down a path.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShardRefusal {
    /// They hold no shard.
    NoShard,
    /// A shard is set only into the monument on the Meeting Ground.
    NotAtMonument,
    /// A shard is given only to its own land.
    NotItsLand,
}

/// What the whole world hears of a shard.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShardNews {
    /// Its guardian fell, and it lies where it was guarded.
    Freed,
    /// Someone took it up.
    Taken(CharacterId),
    /// Whoever carried it fell, and it lies where they did.
    Dropped,
}

impl Biome {
    /// The name of this biome's shard.
    pub const fn shard(self) -> &'static str {
        match self {
            Self::Shoreline => "the Ocean Tide Shard",
            Self::Volcanic => "the Ember Core Shard",
            Self::Forest => "the Root Weaver Shard",
            Self::SaltFlats => "the Wind Tracing Shard",
            Self::Caverns => "the Deep Earth Shard",
            Self::Wetlands => "the Mirror Veil Shard",
        }
    }

    /// What guards this biome's shard: the Tectonic Colossus in fire and
    /// stone, the Leviathan of the Deep in water, the Fungal Overmind in
    /// the forest.
    pub const fn guardian(self) -> CreatureKind {
        match self {
            Self::Volcanic | Self::Caverns | Self::SaltFlats => CreatureKind::Colossus,
            Self::Shoreline | Self::Wetlands => CreatureKind::Leviathan,
            Self::Forest => CreatureKind::Overmind,
        }
    }
}

impl CreatureKind {
    /// The three bloodlines whose blows together bring a guardian down,
    /// or none for anything else.
    pub const fn roles(self) -> &'static [Bloodline] {
        match self {
            // Stone holds it, Ash burns it, Lunar sees where to strike.
            Self::Colossus => &[Bloodline::Stone, Bloodline::Ash, Bloodline::Lunar],
            // The Tidal ride its currents, the Nomadic draw it, the Covenant hold the line.
            Self::Leviathan => &[Bloodline::Tidal, Bloodline::Nomadic, Bloodline::Covenant],
            // Lunar clears the haze, Ash burns, Stone anchors.
            Self::Overmind => &[Bloodline::Lunar, Bloodline::Ash, Bloodline::Stone],
            _ => &[],
        }
    }

    /// Whether it is one of the shard guardians.
    pub const fn is_guardian(self) -> bool {
        matches!(self, Self::Colossus | Self::Leviathan | Self::Overmind)
    }
}
