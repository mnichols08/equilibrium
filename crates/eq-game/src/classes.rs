//! Dynamic classes (design doc 2.3).
//!
//! Nobody picks a class. Whoever's skills and attributes match an
//! archetype's needs holds its title, and its synergy, for as long as they
//! do; train differently and the title shifts. Where several fit, the
//! first in `Class::ALL` is held.
//!
//! | Class | Needs | Synergy |
//! | --- | --- | --- |
//! | Vanguard | Fighting 60, Vigor 50, Resilience 40 | Blows land on them at 90% |
//! | Stalker | Fighting 50, Finesse 60, Foraging 40 | Their blows land at 110% |
//! | Channeler | Attunement 60, Lineage 40, Willpower 40 | Their practice rests half as long |
//! | Delver | Mining 60, Vigor 50 | Ore and rare ground yield 10% more |
//! | Forager | Foraging 60, Finesse 50 | Wood and kelp yield 10% more |
//!
//! The reward is the synergy; the consequence is that it holds only while
//! the life is lived that way: a reborn character starts from what they
//! carried over, and may hold no title at all.

use crate::character::Character;
use crate::types::{Attribute, SkillKind};

/// A dynamic class title.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// The front line.
    Vanguard,
    /// The hunter and skirmisher.
    Stalker,
    /// The worker of practices.
    Channeler,
    /// The miner.
    Delver,
    /// The gatherer of what grows.
    Forager,
}

/// What an archetype needs: skills, then attributes, each with a level.
struct Needs {
    skills: &'static [(SkillKind, u32)],
    attributes: &'static [(Attribute, u32)],
}

impl Class {
    /// Every class, in the order a title is looked for.
    pub const ALL: [Self; 5] = [Self::Vanguard, Self::Stalker, Self::Channeler, Self::Delver, Self::Forager];

    /// The title shown to players.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Vanguard => "Vanguard",
            Self::Stalker => "Stalker",
            Self::Channeler => "Channeler",
            Self::Delver => "Delver",
            Self::Forager => "Forager",
        }
    }

    const fn needs(self) -> Needs {
        match self {
            Self::Vanguard => Needs {
                skills: &[(SkillKind::Fighting, 60)],
                attributes: &[(Attribute::Vigor, 50), (Attribute::Resilience, 40)],
            },
            Self::Stalker => Needs {
                skills: &[(SkillKind::Fighting, 50), (SkillKind::Foraging, 40)],
                attributes: &[(Attribute::Finesse, 60)],
            },
            Self::Channeler => Needs {
                skills: &[],
                attributes: &[(Attribute::Attunement, 60), (Attribute::Lineage, 40), (Attribute::Willpower, 40)],
            },
            Self::Delver => Needs { skills: &[(SkillKind::Mining, 60)], attributes: &[(Attribute::Vigor, 50)] },
            Self::Forager => Needs { skills: &[(SkillKind::Foraging, 60)], attributes: &[(Attribute::Finesse, 50)] },
        }
    }

    /// Whether `character` fits this class now.
    pub fn fits(self, character: &Character) -> bool {
        let needs = self.needs();
        needs.skills.iter().all(|&(skill, level)| character.skill(skill).level() >= level)
            && needs.attributes.iter().all(|&(attribute, level)| character.attribute(attribute).level() >= level)
    }
}

impl Character {
    /// The class title they hold now, if any.
    pub fn class(&self) -> Option<Class> {
        if self.is_spirit() {
            return None;
        }
        Class::ALL.into_iter().find(|class| class.fits(self))
    }
}

#[cfg(test)]
mod tests {
    use super::Class;
    use crate::types::{Attribute, SkillKind};

    #[test]
    fn a_title_comes_with_the_life_lived_and_the_first_that_fits_is_held() {
        let mut game = crate::game::Game::new(1, &["Ash"]);
        let someone = game.character_mut_for_test(0);
        assert_eq!(someone.class(), None);
        someone.strengthen(Attribute::Vigor, 50);
        someone.improve(SkillKind::Mining, 60);
        assert_eq!(someone.class(), Some(Class::Delver));
        someone.improve(SkillKind::Fighting, 60);
        someone.strengthen(Attribute::Resilience, 40);
        assert_eq!(someone.class(), Some(Class::Vanguard), "the Vanguard comes first");
    }
}
