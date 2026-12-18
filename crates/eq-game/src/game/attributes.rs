//! What attributes do beyond the blows and hauls they already shape, and
//! the doc's interconnection thresholds (design doc 2.1).
//!
//! | Attribute | Effect |
//! | --- | --- |
//! | Vigor | Resists the land's poisons: a cave-in does less, down to half at Vigor 100 |
//! | Finesse | Sure-footed on rough ground: mud slows less, not at all at Finesse 100 |
//! | Resilience | Shrugs off holds: the Leviathan's whirlpool holds for less, down to nothing at Resilience 100 |
//! | Willpower | Keeps a clear head: at `CLEAR_HEAD_WILLPOWER` the Overmind's spore haze cannot turn their blows |
//! | Finesse | Wastes less refining: a quarter less raw goods at Finesse 100 |
//! | Vigor | Slows the soul's degradation as a spirit: a spirit storm scatters less, half at Vigor 100 |
//! | Resilience | Shrugs off hostile phantoms: void phantoms take less of a draw, half as much at Resilience 100 |
//!
//! | Threshold | Needs | Effect |
//! | --- | --- | --- |
//! | Immovable Body | Vigor and Resilience at `THRESHOLD` | Above half health, storms, crashing tides and lava cannot batter them |
//! | Ancestral Resonance | Attunement and Lineage at `THRESHOLD` | A practice costs half the ectoplasm |
//! | Internal Friction | Vigor and Attunement at `THRESHOLD` | Practices rest a tenth less, but gathering takes a tenth longer |
//! | Precision Focus | Finesse and Willpower at `THRESHOLD` | Each critical restores Mental Fortitude (see `criticals`) |

use super::Game;
use crate::character::Character;
use crate::content::{CLEAR_HEAD_WILLPOWER, THRESHOLD};
use crate::types::Attribute;

/// The interconnection thresholds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Threshold {
    /// Vigor and Resilience.
    ImmovableBody,
    /// Attunement and Lineage.
    AncestralResonance,
    /// Vigor and Attunement.
    InternalFriction,
    /// Finesse and Willpower.
    PrecisionFocus,
}

impl Threshold {
    /// The two attributes it takes.
    pub const fn needs(self) -> [Attribute; 2] {
        match self {
            Self::ImmovableBody => [Attribute::Vigor, Attribute::Resilience],
            Self::AncestralResonance => [Attribute::Attunement, Attribute::Lineage],
            Self::InternalFriction => [Attribute::Vigor, Attribute::Attunement],
            Self::PrecisionFocus => [Attribute::Finesse, Attribute::Willpower],
        }
    }
}

impl Character {
    /// Whether they have crossed `threshold`.
    pub fn crossed(&self, threshold: Threshold) -> bool {
        threshold.needs().iter().all(|&attribute| self.attribute(attribute).level() >= THRESHOLD)
    }

    /// `amount`, less a share for `attribute`: none off at 0, `most`
    /// percent off at 100.
    fn eased(&self, attribute: Attribute, amount: u64, most: u64) -> u64 {
        let level = u64::from(self.attribute(attribute).level().min(100));
        amount * (100 - level * most / 100) / 100
    }

    /// How much of a cave-in's or lava's `harm` they take, for their Vigor.
    pub(crate) fn poison_harm(&self, harm: u32) -> u32 {
        self.eased(Attribute::Vigor, u64::from(harm), 50) as u32
    }

    /// How much mud's `percent` slows them, for their Finesse: the part
    /// over 100 shrinks to nothing at Finesse 100.
    pub(crate) fn rough_ground_percent(&self, percent: u64) -> u64 {
        100 + self.eased(Attribute::Finesse, percent.saturating_sub(100), 100)
    }

    /// How long a hold of `ticks` holds them, for their Resilience.
    pub(crate) fn held_for(&self, ticks: u64) -> u64 {
        self.eased(Attribute::Resilience, ticks, 100)
    }

    /// How much raw goods refining `takes` of costs them, for their Finesse.
    pub(crate) fn refining_takes(&self, takes: u64) -> u64 {
        self.eased(Attribute::Finesse, takes, 25)
    }

    /// What share of their ectoplasm a storm scattering `percent` takes, for their Vigor.
    pub(crate) fn storm_scatters(&self, percent: u64) -> u64 {
        self.eased(Attribute::Vigor, percent, 50)
    }

    /// How much of `amount` void phantoms prey on, for their Resilience.
    pub(crate) fn phantom_takes(&self, amount: u64) -> u64 {
        self.eased(Attribute::Resilience, amount, 50)
    }

    /// Whether spores cannot turn their blows.
    pub(crate) fn clear_headed(&self) -> bool {
        self.attribute(Attribute::Willpower).level() >= CLEAR_HEAD_WILLPOWER
    }

    /// Whether nothing can batter them now: Immovable Body, above half health.
    pub(crate) fn immovable(&self) -> bool {
        self.crossed(Threshold::ImmovableBody) && self.health() * 2 > self.max_health()
    }
}

impl Game {
    /// What a practice costs the character at `index`, in ectoplasm.
    pub(super) fn practice_cost(&self, index: usize) -> u64 {
        let cost = self.characters[index].skilled_down(crate::types::SkillKind::EssenceManipulation, crate::content::PRACTICE_COST, 20);
        if self.characters[index].crossed(Threshold::AncestralResonance) { cost / 2 } else { cost }
    }

    /// How long a practice rests for the character at `index`, in ticks.
    pub(super) fn practice_rest(&self, index: usize) -> u64 {
        let rest = crate::content::PRACTICE_REST.as_ticks();
        let rest = if self.characters[index].crossed(Threshold::InternalFriction) { rest * 9 / 10 } else { rest };
        if self.characters[index].class() == Some(crate::classes::Class::Channeler) { rest / 2 } else { rest }
    }

    /// How long gathering takes the character at `index`, in ticks.
    pub(super) fn gather_time(&self, index: usize) -> u64 {
        let time = crate::content::GATHER_TIME.as_ticks();
        if self.characters[index].crossed(Threshold::InternalFriction) { time * 11 / 10 } else { time }
    }
}

#[cfg(test)]
mod tests {
    use super::Threshold;
    use crate::game::Game;
    use crate::types::Attribute;

    #[test]
    fn finesse_wastes_less_refining_and_the_body_still_guards_the_spirit() {
        let mut game = Game::new(1, &["Ash"]);
        let ash = &mut game.characters[0];
        assert_eq!((ash.refining_takes(10), ash.storm_scatters(10), ash.phantom_takes(50)), (10, 10, 50));
        for attribute in [Attribute::Vigor, Attribute::Finesse, Attribute::Resilience] {
            ash.strengthen(attribute, 100);
        }
        assert_eq!((ash.refining_takes(10), ash.storm_scatters(10), ash.phantom_takes(50)), (7, 5, 25));
    }

    #[test]
    fn attributes_ease_the_lands_harms_and_holds() {
        let mut game = Game::new(1, &["Ash"]);
        let ash = &mut game.characters[0];
        assert_eq!((ash.poison_harm(30), ash.rough_ground_percent(200), ash.held_for(60)), (30, 200, 60));
        for attribute in [Attribute::Vigor, Attribute::Finesse, Attribute::Resilience] {
            ash.strengthen(attribute, 50);
        }
        assert_eq!((ash.poison_harm(30), ash.rough_ground_percent(200), ash.held_for(60)), (22, 150, 30));
    }

    #[test]
    fn immovable_body_holds_only_above_half_health() {
        let mut game = Game::new(1, &["Ash"]);
        let ash = &mut game.characters[0];
        assert!(!ash.crossed(Threshold::ImmovableBody));
        ash.strengthen(Attribute::Vigor, crate::content::THRESHOLD);
        ash.strengthen(Attribute::Resilience, crate::content::THRESHOLD);
        assert!(ash.immovable());
        ash.hurt(60);
        assert!(!ash.immovable());
    }

    #[test]
    fn resonance_halves_a_practice_and_friction_quickens_it_but_slows_the_hands() {
        let mut game = Game::new(1, &["Ash"]);
        let (cost, rest, gather) = (game.practice_cost(0), game.practice_rest(0), game.gather_time(0));
        for attribute in [Attribute::Attunement, Attribute::Lineage, Attribute::Vigor] {
            game.characters[0].strengthen(attribute, crate::content::THRESHOLD);
        }
        assert_eq!(game.practice_cost(0), cost / 2);
        assert_eq!(game.practice_rest(0), rest * 9 / 10);
        assert_eq!(game.gather_time(0), gather * 11 / 10);
    }
}
