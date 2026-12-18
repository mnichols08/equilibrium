//! The questless world's lore (design doc 9.1 and 9.2).
//!
//! Every founded land holds a text of three Lore Shards, cut into stones
//! in three of its wild places, and a Ruin Inscription in its rare ground.
//! Nobody hands out quests: what a land is, and what lies hidden in it, is
//! read off the land itself.
//!
//! - **Deciphering** (`decipher`) takes `DECIPHER_TIME` and either
//!   `DECIPHER_ATTUNEMENT` Attunement or the land's own blood.
//! - A **Lore Shard**, once read, is written into the reader's journal.
//!   Anyone may read each shard once.
//! - The **Ruin Inscription** tells where the land's shard of the relic lies
//!   and who guards it, and opens the land's hidden vault: the first to read
//!   it finds `VAULT_HOARD` of the land's rare ground lying there.
//! - A journal can be **given to a faction's library** (`donate`). A library
//!   holding a land's whole text gives every member gathering and striking
//!   `LIBRARY_PERCENT` in that land.
//!
//! The reward is all of that; the consequence is the time it takes to go
//! out into the wild to read the stones, and that a vault is found only once.

use crate::biome::Biome;

/// How many Lore Shards a land's text has.
pub const SHARDS_PER_TEXT: usize = 3;

/// One Lore Shard: which land's text, by its haven, and which part of it.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LoreId {
    /// The haven of the land whose text it is part of.
    pub land: eq_world_graph::PlaceId,
    /// Which part, from 0.
    pub part: u8,
}

/// Why something could not be deciphered.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoreRefusal {
    /// There is nothing cut in the stone here.
    NothingHere,
    /// They cannot read it: too little Attunement, and not of the land's blood.
    CannotRead,
    /// They have read everything here already.
    AlreadyRead,
    /// Their journal is empty, or their faction's library has it all.
    NothingToGive,
    /// They are sworn to no formed faction, or are not at its keep.
    NoLibrary,
}

/// The words of part `part` of a text in a land of `biome`.
pub const fn text(biome: Biome, part: u8) -> &'static str {
    match (biome, part) {
        (Biome::Shoreline, 0) => "Before the shore there was only the tide, and the tide kept no shape.",
        (Biome::Shoreline, 1) => "The first of the Tidal line asked the sea to stay, and it answered by leaving twice a day.",
        (Biome::Shoreline, _) => "What the water takes it gives back changed. So it was with the Codex, and so it will be.",
        (Biome::Volcanic, 0) => "The mountain was a hearth before it was a wound.",
        (Biome::Volcanic, 1) => "The Ash line learned that whatever burns down grows back thicker.",
        (Biome::Volcanic, _) => "When the dead lie too thick, the mountain clears them. It does not ask whose dead they were.",
        (Biome::Caverns, 0) => "Under the stone there is more stone, and under that, a light.",
        (Biome::Caverns, 1) => "The Stone line did not dig down. They were already there, and the world was built over them.",
        (Biome::Caverns, _) => "The crystal remembers every blow struck in the dark.",
        (Biome::Wetlands, 0) => "Still water shows the sky, and the sky shows the dead.",
        (Biome::Wetlands, 1) => "The Lunar line counted the stars in the pools and found one too many.",
        (Biome::Wetlands, _) => "A mirror is a door that has not yet been opened.",
        (Biome::SaltFlats, 0) => "There was a sea here. The salt is what it would not give up.",
        (Biome::SaltFlats, 1) => "The Nomadic line keeps no houses. Their history walks with them.",
        (Biome::SaltFlats, _) => "The wind writes the same story over and over, and erases it every night.",
        (Biome::Forest, 0) => "The trees were planted by oath, one for every promise kept.",
        (Biome::Forest, 1) => "The Covenant line built nothing that did not have roots.",
        (Biome::Forest, _) => "The fungus glows where something was broken, and keeps it from being forgotten.",
    }
}

/// What a land's Ruin Inscription says of its guardian.
pub const fn inscription(biome: Biome) -> &'static str {
    match biome {
        Biome::Shoreline | Biome::Wetlands => "Where the deep water lies the deepest, the Leviathan coils around what was broken.",
        Biome::Volcanic | Biome::Caverns | Biome::SaltFlats => "The Colossus sleeps over the shard, and the ground is its body.",
        Biome::Forest => "The Overmind's roots run under every path, and gather at the shard.",
    }
}
