//! Critical strikes and Precision Focus (design doc 2.1).
//!
//! Finesse finds the gap in a guard. Each blow is a critical with a chance
//! of Finesse ÷ [`CRITICAL_FINESSE_DIVISOR`] percent (20% at Finesse 100), and a
//! critical lands for [`CRITICAL_PERCENT`] of the blow.
//!
//! **Precision Focus** is the threshold of Finesse and Willpower: as the
//! design doc has it, each critical they land restores [`FOCUS_RESTORES`]
//! Mental Fortitude, so the deft hold off madness by fighting well.
//!
//! The consequence cuts both ways: anyone with Finesse finds your gaps too,
//! and Finesse and Willpower raised for focus are not raised elsewhere.
//!
//! The chance is drawn from the moment and the two fighters, not from the
//! world's random stream, so adding criticals moves no other roll.

use super::{Game, Threshold};
use crate::content::{CRITICAL_FINESSE_DIVISOR, CRITICAL_PERCENT, FOCUS_RESTORES};
use crate::types::Attribute;
use eq_clock::Tick;

/// A well-mixed number from three, for a roll that touches no other.
const fn mix(now: u64, striker: u64, struck: u64) -> u64 {
    let mut z = now ^ striker.rotate_left(21) ^ struck.rotate_left(42) ^ 0x9E37_79B9_7F4A_7C15;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Game {
    /// Whether `striker` is past Precision Focus.
    pub(crate) fn is_focused(&self, striker: usize) -> bool {
        self.characters[striker].crossed(Threshold::PrecisionFocus)
    }

    /// The chance, in percent, that a blow from `striker` is a critical.
    pub(crate) fn critical_chance(&self, striker: usize) -> u64 {
        let finesse = u64::from(self.characters[striker].attribute(Attribute::Finesse).level().min(100));
        finesse / CRITICAL_FINESSE_DIVISOR + self.finesse_arms_chance(striker)
    }

    /// `damage`, made critical if this blow finds the gap. Returns the
    /// damage and whether it was a critical; focus steadies the mind on one.
    pub(super) fn critical(&mut self, striker: usize, struck: usize, damage: u32, now: Tick) -> (u32, bool) {
        let chance = self.critical_chance(striker);
        if chance == 0 || mix(now.get(), striker as u64, struck as u64) % 100 >= chance {
            return (damage, false);
        }
        if self.is_focused(striker) {
            let character = &mut self.characters[striker];
            character.fortitude = (character.fortitude + FOCUS_RESTORES).min(100);
        }
        (damage * CRITICAL_PERCENT / 100, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{FOCUS_RESTORES, THRESHOLD};

    fn criticals_in(game: &mut Game, blows: u64) -> u64 {
        (0..blows).filter(|&now| game.critical(0, 1, 10, Tick::new(now)).1).count() as u64
    }

    #[test]
    fn finesse_finds_criticals_and_focus_steadies_the_mind_on_each() {
        let mut clumsy = Game::new(1, &["Ash", "Bryn"]);
        assert_eq!(criticals_in(&mut clumsy, 1_000), 0);
        assert_eq!(clumsy.critical(0, 1, 10, Tick::new(0)).0, 10);

        let mut deft = Game::new(1, &["Ash", "Bryn"]);
        deft.characters[0].strengthen(Attribute::Finesse, 100);
        deft.characters[0].fortitude = 50;
        let found = criticals_in(&mut deft, 1_000);
        assert!((150..250).contains(&found), "{found}");
        assert_eq!(deft.characters[0].fortitude(), 50, "no focus, no steadying");

        let mut focused = Game::new(1, &["Ash", "Bryn"]);
        focused.characters[0].strengthen(Attribute::Finesse, 100);
        focused.characters[0].strengthen(Attribute::Willpower, THRESHOLD);
        focused.characters[0].fortitude = 50;
        assert!(focused.is_focused(0));
        let first = (0..).find(|&now| focused.critical(0, 1, 10, Tick::new(now)).1).unwrap();
        assert_eq!(focused.characters[0].fortitude(), 50 + FOCUS_RESTORES);
        assert_eq!(focused.critical(0, 1, 10, Tick::new(first)).0, 15);
        criticals_in(&mut focused, 1_000);
        assert_eq!(focused.characters[0].fortitude(), 100, "and never past whole");
    }

    #[test]
    fn the_roll_is_spread_evenly() {
        let hits = (0..10_000u64).filter(|&now| mix(now, 1, 2) % 100 < 25).count();
        assert!((2_200..2_800).contains(&hits), "{hits}");
    }

    #[test]
    fn the_roll_depends_on_both_fighters() {
        assert_ne!(mix(5, 1, 2), mix(5, 2, 1));
    }
}
