//! Alchemy and Runeforging: two professions that work the rare goods of
//! every biome (design doc 8.1).
//!
//! **Alchemy & Mutagens** (Attunement, Willpower) brews, at a fire:
//!
//! | Brew | Takes | Used | Reward | Consequence |
//! | --- | --- | --- | --- | --- |
//! | Draught | 20 kelp, 2 heartwood | `drink draught` | Mends `DRAUGHT_MENDS` health | Spent |
//! | Cleanser | 10 kelp, 3 fossil bone | `use cleanser` at a deposit | The deposit is mended whole, and the land's corruption eases | Spent |
//! | Powder | 10 ore, 3 pyre-gem | `use powder` at a deposit | Its whole stock, at once | The deposit is left stripped, and the blaster tainted |
//!
//! **Runeforging** (Lineage, Attunement) cuts glyphs into gear, at a fire:
//! a glyph on a blade (3 lumin-crystal, 2 tide-glass) makes it strike
//! `BLADE_GLYPH_DAMAGE` harder; a ward on mail (3 mirror-sand, 2 fossil
//! bone) lets blows land at `MAIL_WARD_PERCENT` instead of the usual. A
//! glyph goes with the gear: when it wears through, the glyph is lost.
//!
//! No land yields more than one of these rare goods, so both professions
//! live on the markets and the roads between lands.

use crate::types::{Attribute, Resource};

/// Something brewed.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Brew {
    /// Drunk, it mends.
    Draught,
    /// Poured on a deposit, it mends the ground and the land.
    Cleanser,
    /// Set off at a deposit, it blasts out everything there.
    Powder,
}

impl Brew {
    /// Every brew, in the order it is shown.
    pub const ALL: [Self; 3] = [Self::Draught, Self::Cleanser, Self::Powder];

    /// The word a player uses for it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Draught => "draught",
            Self::Cleanser => "cleanser",
            Self::Powder => "powder",
        }
    }

    /// What brewing it takes.
    pub const fn recipe(self) -> &'static [(Resource, u64)] {
        match self {
            Self::Draught => &[(Resource::Kelp, 20), (Resource::Heartwood, 2)],
            Self::Cleanser => &[(Resource::Kelp, 10), (Resource::Fossil, 3)],
            Self::Powder => &[(Resource::Ore, 10), (Resource::Pyregem, 3)],
        }
    }
}

/// A glyph cut into gear.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Glyph {
    /// On a blade: it strikes harder.
    Edge,
    /// On mail: blows land lighter.
    Ward,
}

impl Glyph {
    /// The glyph that goes on `gear`, if any does.
    pub const fn for_gear(gear: crate::crafting::Gear) -> Option<Self> {
        match gear {
            crate::crafting::Gear::Blade => Some(Self::Edge),
            crate::crafting::Gear::Mail => Some(Self::Ward),
            _ => None,
        }
    }

    /// What cutting it takes.
    pub const fn recipe(self) -> &'static [(Resource, u64)] {
        match self {
            Self::Edge => &[(Resource::Lumincrystal, 3), (Resource::Tideglass, 2)],
            Self::Ward => &[(Resource::Mirrorsand, 3), (Resource::Fossil, 2)],
        }
    }
}

/// The attributes alchemy trains.
pub const ALCHEMY_TRAINS: [Attribute; 2] = [Attribute::Attunement, Attribute::Willpower];

/// The attributes runeforging trains.
pub const RUNEFORGING_TRAINS: [Attribute; 2] = [Attribute::Lineage, Attribute::Attunement];

/// Recipe tier of a brew or a glyph, for the experience it gives.
pub const PROFESSION_TIER: u64 = 6;

/// Why something could not be brewed, used or cut.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlchemyRefusal {
    /// It is done by a fire.
    NoFire,
    /// They lack this much of this.
    TooLittle {
        /// What.
        resource: Resource,
        /// How much it takes.
        needs: u64,
    },
    /// They carry as many brews as they can.
    PackFull,
    /// They carry none of that brew.
    NoneCarried,
    /// It is used at a deposit, and there is none here.
    NoDeposit,
    /// No glyph goes on that, or they do not carry it.
    NoGear,
    /// It bears a glyph already.
    AlreadyCut,
    /// They are already whole.
    Whole,
}
