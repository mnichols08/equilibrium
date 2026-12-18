//! The bloodlines' spirit affinities, and lineage mutators at rebirth
//! (design doc 3.1–3.6 and 4).
//!
//! **Spirit affinities**: what each blood is like in death.
//!
//! | Bloodline | Affinity |
//! | --- | --- |
//! | Tidal | Rides the spirit currents: twice as fast in the Shoreline and the Wetlands |
//! | Covenant | Leaves anchors: a forgotten spirit standing with a living Covenant does not fade while it stands there |
//! | Ash | A burning phantom: strikes shades twice as hard |
//! | Stone | Bound to the earth: twice as fast in the Caverns |
//! | Lunar | Speaks across the veil: the living Lunar name the forgotten anywhere, not only at a shrine |
//! | Nomadic | Restless: twice as fast everywhere while dead |
//!
//! **Lineage mutators**: whoever dies in a land not of their blood comes
//! back marked by it (the doc's Thermal Memory after a volcanic death).
//! For that life its hazard cannot touch them. Each life carries the mark
//! of the death before it only: a death at home leaves none.

use super::Game;
use crate::biome::Biome;
use crate::bloodline::Bloodline;

impl Game {
    /// How many times faster than a Lost Shade the spirit at `index`
    /// travels when it leaves `from`.
    pub(super) fn spirit_pace(&self, index: usize, from: eq_world_graph::PlaceId) -> u64 {
        let character = &self.characters[index];
        let tier = character.spirit_tier().pace();
        let biome = self.biome_at(from);
        let current = match character.bloodline() {
            Bloodline::Tidal => matches!(biome, Some(Biome::Shoreline | Biome::Wetlands)),
            Bloodline::Stone => biome == Some(Biome::Caverns),
            Bloodline::Nomadic => true,
            _ => false,
        };
        if current { tier * 2 } else { tier }
    }

    /// Whether a forgotten spirit at `index` is anchored: a living Covenant
    /// stands with it, and its clock does not run.
    pub(super) fn anchored(&self, index: usize) -> bool {
        let here = self.characters[index].place();
        self.occupants(here).iter().any(|&other| {
            self.character(other).is_some_and(|character| !character.is_spirit() && character.bloodline() == Bloodline::Covenant)
        })
    }

    /// How much harder than usual the spirit at `index` strikes a shade, in percent.
    pub(super) fn shade_striking_percent(&self, index: usize) -> u32 {
        if self.characters[index].bloodline() == Bloodline::Ash { 200 } else { 100 }
    }

    /// Whether the character at `index` may name the forgotten where they
    /// stand: at a shrine, or anywhere if they are a living Lunar.
    pub(super) fn may_name_here(&self, index: usize) -> bool {
        let character = &self.characters[index];
        let here = character.place();
        here == self.zone_at(here).anchor() || (!character.is_spirit() && character.bloodline() == Bloodline::Lunar)
    }

    /// The mark the character at `index` takes into their next life from
    /// where they died: the biome of the land the body lies in, if it is not
    /// their blood's own.
    pub(super) fn mutation_from_death(&self, index: usize) -> Option<Biome> {
        let character = &self.characters[index];
        let body = character.death().map(|death| death.body)?;
        let biome = self.biome_at(body)?;
        (biome != Biome::of(character.bloodline())).then_some(biome)
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;

    use crate::biome::Biome;
    use crate::bloodline::Bloodline;
    use crate::game::{id_at, Game};
    use crate::types::{Cause, Safety};
    use crate::Solo;

    #[test]
    fn the_nomadic_dead_are_restless_and_the_tidal_ride_the_currents_at_home() {
        let mut game = Game::new(1, &["Ash"]);
        let here = game.characters[0].place();
        game.characters[0].bloodline = Bloodline::Covenant;
        let base = game.spirit_pace(0, here);
        game.characters[0].bloodline = Bloodline::Nomadic;
        assert_eq!(game.spirit_pace(0, here), base * 2);
        game.zones[0].biome = Some(Biome::Shoreline);
        game.characters[0].bloodline = Bloodline::Tidal;
        assert_eq!(game.spirit_pace(0, here), base * 2);
        game.zones[0].biome = Some(Biome::Forest);
        assert_eq!(game.spirit_pace(0, here), base);
    }

    #[test]
    fn a_living_lunar_names_the_forgotten_anywhere_and_others_only_at_a_shrine() {
        let mut game = Game::new(1, &["Ash"]);
        let wild = game.map.places().find(|(_, data)| data.safety != Safety::Haven).unwrap().0;
        game.occupancy.leave(game.characters[0].place, id_at(0));
        game.characters[0].place = wild;
        game.occupancy.enter(wild, id_at(0));
        game.characters[0].bloodline = Bloodline::Ash;
        assert!(!game.may_name_here(0));
        game.characters[0].bloodline = Bloodline::Lunar;
        assert!(game.may_name_here(0));
    }

    #[test]
    fn whoever_dies_in_a_land_not_of_their_blood_comes_back_proof_against_its_hazard() {
        let mut game = Solo::founded(7, "Wren").game().clone();
        // Wren is Tidal; carry her into a land of another biome and let her fall there.
        let abroad = (0..game.zones.len())
            .find(|&zone| game.zones[zone].biome().is_some_and(|biome| biome != Biome::Shoreline))
            .unwrap();
        let biome = game.zones[abroad].biome().unwrap();
        let place = game.zones[abroad]
            .place_ids()
            .find(|&id| game.map.place(id).is_some_and(|data| data.safety == Safety::Buffer && data.lair.is_none()))
            .unwrap();
        game.occupancy.leave(game.characters[0].place, id_at(0));
        game.characters[0].place = place;
        game.occupancy.enter(place, id_at(0));
        assert_eq!(game.hazard_for(&game.characters[0]), Some(biome));
        let mut events = Vec::new();
        game.fell(0, Cause::LongSleep, 0, Tick::new(1), &mut events);
        assert_eq!(game.mutation_from_death(0), Some(biome));
        game.begin_life(0, Tick::new(2), 50, false);
        assert_eq!(game.characters[0].mutation(), Some(biome));
        // Back in that land, its hazard cannot touch her.
        game.occupancy.leave(game.characters[0].place, id_at(0));
        game.characters[0].place = place;
        game.occupancy.enter(place, id_at(0));
        assert_eq!(game.hazard_for(&game.characters[0]), None);
    }

    #[test]
    fn a_living_covenant_is_an_anchor_for_the_spirits_beside_them() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        game.characters[0].bloodline = Bloodline::Tidal;
        assert!(!game.anchored(1));
        game.characters[0].bloodline = Bloodline::Covenant;
        assert!(game.anchored(1));
    }
}
