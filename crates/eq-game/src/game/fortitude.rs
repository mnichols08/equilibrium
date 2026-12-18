//! Mental Fortitude, and the madness of lands heavy with their dead
//! (design doc 2.1: Willpower "prevents insanity/madness build-up in
//! high-corruption zones"; the Lunar's "high resistance to mental
//! madness").
//!
//! Everyone living has Mental Fortitude, from 0 to 100. Out in the open
//! of a land whose corruption has reached `MADNESS_AT`, it wears down by
//! `FORTITUDE_WEARS` at every mending, less for Willpower (nothing at
//! Willpower 100) and by half for the Lunar. Anywhere else it comes back
//! by `FORTITUDE_MENDS`.
//!
//! - **Consequence.** Below `MAD_BELOW` they are mad: their hands shake and
//!   their aim wanders, so hauls and blows come to three quarters.
//! - **Reward.** Willpower, and Lunar blood, keep a clear head where others
//!   lose theirs; and leaving the land, or lifting its corruption, brings
//!   everyone back to themselves.

use super::Game;
use crate::bloodline::Bloodline;
use crate::content::{FORTITUDE_MENDS, FORTITUDE_WEARS, MADNESS_AT, MAD_PERCENT};
use crate::types::{Attribute, Safety};

impl Game {
    /// Wears down or mends the Mental Fortitude of the living character at
    /// `index`, as their place is.
    pub(super) fn tend_fortitude(&mut self, index: usize) {
        let character = &self.characters[index];
        let here = character.place();
        let open = self.map.place(here).is_some_and(|place| place.safety != Safety::Haven) && !self.is_sheltered(character);
        let haunted = open && self.zone_at(here).corruption() >= MADNESS_AT;
        let character = &mut self.characters[index];
        if haunted {
            let willpower = u64::from(character.attribute(Attribute::Willpower).level().min(100));
            let mut wear = FORTITUDE_WEARS * (100 - willpower) / 100;
            if character.bloodline() == Bloodline::Lunar {
                wear /= 2;
            }
            character.fortitude = character.fortitude.saturating_sub(wear);
        } else {
            character.fortitude = (character.fortitude + FORTITUDE_MENDS).min(100);
        }
    }

    /// How much of a haul or a blow a mad character at `index` manages, in percent.
    pub(super) fn madness_percent(&self, index: usize) -> u32 {
        if self.characters[index].is_mad() { MAD_PERCENT } else { 100 }
    }
}

#[cfg(test)]
mod tests {
    use crate::bloodline::Bloodline;
    use crate::content::{MADNESS_AT, MAD_BELOW};
    use crate::game::{id_at, Game};
    use crate::types::{Attribute, Safety};

    fn out_in_the_open(blood: Bloodline) -> Game {
        let mut game = Game::new(1, &["Ash"]);
        game.characters[0].bloodline = blood;
        let wild = game.map.places().find(|(_, data)| data.safety != Safety::Haven).unwrap().0;
        game.occupancy.leave(game.characters[0].place, id_at(0));
        game.characters[0].place = wild;
        game.occupancy.enter(wild, id_at(0));
        game.zones[0].mourn(MADNESS_AT);
        game
    }

    fn until_mad(game: &mut Game) -> usize {
        (1..=200).find(|_| {
            game.tend_fortitude(0);
            game.characters[0].is_mad()
        }).unwrap_or(usize::MAX)
    }

    #[test]
    fn a_land_heavy_with_its_dead_drives_the_weak_willed_mad_and_the_lunar_more_slowly() {
        let mut tidal = out_in_the_open(Bloodline::Tidal);
        let mut lunar = out_in_the_open(Bloodline::Lunar);
        let (tidal_mad, lunar_mad) = (until_mad(&mut tidal), until_mad(&mut lunar));
        assert!(tidal_mad < lunar_mad, "{tidal_mad} vs {lunar_mad}");
        assert!(tidal.characters[0].fortitude() < MAD_BELOW);
        assert_eq!(tidal.madness_percent(0), crate::content::MAD_PERCENT);
        // Strong will holds off madness altogether.
        let mut willed = out_in_the_open(Bloodline::Tidal);
        willed.characters[0].strengthen(Attribute::Willpower, 100);
        assert_eq!(until_mad(&mut willed), usize::MAX);
        // Lifting the land's corruption brings them back.
        tidal.zones[0].cleanse();
        for _ in 0..20 {
            tidal.tend_fortitude(0);
        }
        assert!(!tidal.characters[0].is_mad());
    }
}
