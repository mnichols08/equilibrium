//! Critical strikes and Precision Focus (design doc 2.1).
//!
//! Finesse finds the gap in a guard. Each blow is a critical with a chance
//! of Finesse ÷ [`CRITICAL_FINESSE_DIVISOR`] percent (20% at Finesse 100), and a
//! critical lands for [`CRITICAL_PERCENT`] of the blow.
//!
//! **Precision Focus** is the threshold of Finesse and Willpower. While
//! their Mental Fortitude stands at [`FOCUS_FORTITUDE`] or more, criticals
//! come twice as often. The consequence: each critical that focus finds
//! wears [`FOCUS_WEARS`] fortitude, so a long fight dulls the edge.
//!
//! The chance is drawn from the moment and the two fighters, not from the
//! world's random stream, so adding criticals moves no other roll.

use super::{Game, Threshold};
use crate::content::{CRITICAL_FINESSE_DIVISOR, CRITICAL_PERCENT, FOCUS_FORTITUDE, FOCUS_WEARS};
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
    /// Whether `striker` is focused: past Precision Focus with a clear head.
    pub(crate) fn is_focused(&self, striker: usize) -> bool {
        let character = &self.characters[striker];
        character.crossed(Threshold::PrecisionFocus) && character.fortitude() >= FOCUS_FORTITUDE
    }

    /// The chance, in percent, that a blow from `striker` is a critical.
    pub(crate) fn critical_chance(&self, striker: usize) -> u64 {
        let finesse = u64::from(self.characters[striker].attribute(Attribute::Finesse).level().min(100));
        let chance = finesse / CRITICAL_FINESSE_DIVISOR;
        if self.is_focused(striker) { chance * 2 } else { chance }
    }

    /// `damage`, made critical if this blow finds the gap. Returns the
    /// damage and whether it was a critical; focus pays for the ones it finds.
    pub(super) fn critical(&mut self, striker: usize, struck: usize, damage: u32, now: Tick) -> (u32, bool) {
        let chance = self.critical_chance(striker);
        if chance == 0 || mix(now.get(), striker as u64, struck as u64) % 100 >= chance {
            return (damage, false);
        }
        if self.is_focused(striker) {
            let character = &mut self.characters[striker];
            character.fortitude = character.fortitude.saturating_sub(FOCUS_WEARS);
        }
        (damage * CRITICAL_PERCENT / 100, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::THRESHOLD;

    fn criticals_in(game: &mut Game, blows: u64) -> u64 {
        (0..blows).filter(|&now| game.critical(0, 1, 10, Tick::new(now)).1).count() as u64
    }

    #[test]
    fn finesse_finds_criticals_and_focus_doubles_them_while_it_wears_the_mind() {
        let mut clumsy = Game::new(1, &["Ash", "Bryn"]);
        assert_eq!(criticals_in(&mut clumsy, 1_000), 0);
        assert_eq!(clumsy.critical(0, 1, 10, Tick::new(0)).0, 10);

        let mut deft = Game::new(1, &["Ash", "Bryn"]);
        deft.characters[0].strengthen(Attribute::Finesse, 100);
        let found = criticals_in(&mut deft, 1_000);
        assert!((150..250).contains(&found), "{found}");
        assert_eq!(deft.characters[0].fortitude(), 100, "no focus, no wear");

        let mut focused = Game::new(1, &["Ash", "Bryn"]);
        focused.characters[0].strengthen(Attribute::Finesse, 100);
        focused.characters[0].strengthen(Attribute::Willpower, THRESHOLD);
        assert!(focused.is_focused(0));
        assert_eq!(focused.critical_chance(0), 2 * deft.critical_chance(0));
        // Ten focused criticals wear the mind below where focus holds.
        let first = (0..).find(|&now| focused.critical(0, 1, 10, Tick::new(now)).1).unwrap();
        assert_eq!(focused.critical(0, 1, 10, Tick::new(first)).0, 15);
        assert!(focused.characters[0].fortitude() < 100);
        criticals_in(&mut focused, 1_000);
        assert!(!focused.is_focused(0));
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
