//! What can be made from what is gathered, as plain data.
//!
//! Gathered things are refined into iron, planks and rope, and those are
//! made into gear: a pick and a hatchet for the work, a blade and mail for
//! a fight. Gear is used up: each use wears it, and worn through it breaks,
//! so making it is where the ore and wood people pile up goes. The rules
//! that use this are in `game::crafting`.

use crate::types::{Resource, SkillKind};

/// Something that can be made and carried for use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Gear {
    /// Digs deeper: more from every haul that mining trains.
    Pick,
    /// Cuts cleaner: more from every haul that foraging trains.
    Hatchet,
    /// Strikes harder.
    Blade,
    /// Takes the edge off blows.
    Mail,
    /// A siege engine: carried to a besieged keep, it breaks it quickly,
    /// and is spent.
    Ram,
    /// Leather boots: rough ground does not slow whoever wears them. They
    /// wear a little with every way walked.
    Boots,
    /// A lantern of iron and wood: light in the caverns' total darkness. It
    /// wears a little with every way walked underground.
    Lantern,
}

/// A piece of gear someone has, and how much use is left in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Worn {
    /// What it is.
    pub gear: Gear,
    /// Uses left before it breaks.
    pub left: u32,
    /// Whether it is bound to its owner's soul: it is not lost at death,
    /// and comes with them into the next life.
    #[cfg_attr(feature = "serde", serde(default))]
    pub tuned: bool,
    /// Whether a glyph is cut into it (see `crate::alchemy`).
    #[cfg_attr(feature = "serde", serde(default))]
    pub glyph: bool,
}

impl Gear {
    /// Every piece of gear, in the order it is shown.
    pub const ALL: [Self; 7] = [Self::Pick, Self::Hatchet, Self::Blade, Self::Mail, Self::Ram, Self::Boots, Self::Lantern];

    /// The name shown to players.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pick => "pick",
            Self::Hatchet => "hatchet",
            Self::Blade => "blade",
            Self::Mail => "mail",
            Self::Ram => "ram",
            Self::Boots => "boots",
            Self::Lantern => "lantern",
        }
    }

    /// What making it takes.
    pub const fn recipe(self) -> &'static [(Resource, u64)] {
        match self {
            Self::Pick => &[(Resource::Iron, 3), (Resource::Planks, 2)],
            Self::Hatchet => &[(Resource::Iron, 2), (Resource::Planks, 2)],
            Self::Blade => &[(Resource::Iron, 4), (Resource::Rope, 1)],
            Self::Mail => &[(Resource::Iron, 6), (Resource::Rope, 3)],
            Self::Ram => &[(Resource::Iron, 5), (Resource::Planks, 6), (Resource::Rope, 3)],
            Self::Boots => &[(Resource::Leather, 3), (Resource::Rope, 1)],
            Self::Lantern => &[(Resource::Iron, 2), (Resource::Planks, 1), (Resource::Rope, 1)],
        }
    }

    /// How many uses it has in it when new.
    pub const fn uses(self) -> u32 {
        match self {
            // A tool lasts a few hours of steady work, and gear for a fight
            // many fights.
            Self::Pick | Self::Hatchet => 600,
            Self::Blade | Self::Mail => 300,
            Self::Ram => 1,
            Self::Boots | Self::Lantern => 300,
        }
    }

    /// The skill of the hauls it improves, if it is a tool.
    pub const fn for_skill(self) -> Option<SkillKind> {
        match self {
            Self::Pick => Some(SkillKind::Mining),
            Self::Hatchet => Some(SkillKind::Foraging),
            Self::Blade | Self::Mail | Self::Ram | Self::Boots | Self::Lantern => None,
        }
    }

    /// The profession skill making it trains.
    pub const fn craft(self) -> SkillKind {
        match self {
            Self::Pick | Self::Hatchet | Self::Blade | Self::Mail | Self::Lantern => SkillKind::Metallurgy,
            Self::Ram => SkillKind::Masonry,
            Self::Boots => SkillKind::Weaving,
        }
    }

    /// Recipe tier, for the experience making it gives: base × (1 + tier
    /// / 10), as the design doc has it.
    pub const fn tier(self) -> u64 {
        match self {
            Self::Pick | Self::Hatchet => 3,
            Self::Blade => 5,
            Self::Mail => 6,
            Self::Ram => 7,
            Self::Boots | Self::Lantern => 4,
        }
    }
}

/// What refining `raw` takes and gives: how much of it, what it becomes,
/// and how much of that. `None` if it is not refined.
pub const fn refining(raw: Resource) -> Option<(u64, Resource, u64)> {
    match raw {
        Resource::Ore => Some((10, Resource::Iron, 1)),
        Resource::Driftwood => Some((10, Resource::Planks, 2)),
        Resource::Kelp => Some((10, Resource::Rope, 2)),
        Resource::Hide => Some((5, Resource::Leather, 2)),
        Resource::BogIron => Some((5, Resource::Iron, 1)),
        _ => None,
    }
}

/// The profession skill that refining something into `made` trains.
pub const fn refined_by(made: Resource) -> SkillKind {
    match made {
        Resource::Planks => SkillKind::Masonry,
        Resource::Rope | Resource::Leather => SkillKind::Weaving,
        _ => SkillKind::Metallurgy,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_gear_is_made_of_can_be_refined_from_something_gathered() {
        for gear in Gear::ALL {
            for (part, _) in gear.recipe() {
                assert!(part.is_refined(), "{gear:?} needs {part:?}");
                assert!([Resource::Ore, Resource::Driftwood, Resource::Kelp, Resource::Hide].into_iter().any(|raw| refining(raw).is_some_and(|(_, made, _)| made == *part)));
            }
        }
        assert_eq!(refining(Resource::Iron), None, "iron is not refined again");
    }
}
