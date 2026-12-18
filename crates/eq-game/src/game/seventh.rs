//! Bloodline VII, the Seventh (design doc 12, "the Unfinished Seventh
//! Lineage").
//!
//! Nobody is born to it. A soul whose body falls in a land whose
//! corruption has reached `SEVENTH_AT` comes back void-attuned, and stays
//! so in every life after, whatever bloodline each life is born to. The
//! six bloodlines stay as they are: the Seventh is laid over them, not
//! beside them. Its first member names it (`name lineage <Name>`).
//!
//! - **Reward.** The Void cannot touch its own: the Seventh's blows land
//!   on the Behemoth in full alone, a decaying land's toxic water still
//!   mends them, and spirit storms pass them by.
//! - **Consequence.** The land carries them heavily: a Seventh's death
//!   weighs on it twice over, and the dead will not hear a Seventh's voice
//!   in an Ancestral Rite.

use alloc::string::String;

use super::Game;
use crate::content::SEVENTH_AT;

impl Game {
    /// Whether the soul at `index` comes back void-attuned: it was already,
    /// or its body lies in a land heavy enough with its dead.
    pub(super) fn void_touched(&self, index: usize) -> bool {
        let character = &self.characters[index];
        character.seventh
            || character.death().is_some_and(|death| self.zone_at(death.body).corruption() >= SEVENTH_AT)
    }

    /// The name the first of the Seventh gave it, if any has.
    pub fn seventh_name(&self) -> Option<&str> {
        self.seventh_name.as_deref()
    }

    /// The character at `index` names the Seventh, if they are of it and
    /// nobody has yet. Returns whether they did.
    pub(super) fn name_seventh(&mut self, index: usize, name: String) -> bool {
        if !self.characters[index].seventh || self.seventh_name.is_some() || name.trim().is_empty() {
            return false;
        }
        self.seventh_name = Some(name.trim().into());
        true
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;

    use crate::content::{CORRUPTION_PER_DEATH, SEVENTH_AT};
    use crate::game::Game;
    use crate::types::Cause;

    #[test]
    fn a_soul_that_falls_in_a_land_heavy_with_its_dead_comes_back_of_the_seventh_for_good() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        let mut events = Vec::new();
        game.fell(0, Cause::LongSleep, 0, Tick::new(1), &mut events);
        game.begin_life(0, Tick::new(2), 50, false);
        assert!(!game.characters[0].is_seventh(), "a land at peace");
        game.zones[0].mourn(SEVENTH_AT);
        game.fell(0, Cause::LongSleep, 0, Tick::new(3), &mut events);
        game.begin_life(0, Tick::new(4), 50, false);
        assert!(game.characters[0].is_seventh());
        // And stays so, even after a death in a land at peace.
        game.zones[0].cleanse();
        game.fell(0, Cause::LongSleep, 0, Tick::new(5), &mut events);
        game.begin_life(0, Tick::new(6), 50, false);
        assert!(game.characters[0].is_seventh());
        // Its first names it, once.
        assert!(game.name_seventh(0, "The Hollow".into()));
        assert!(!game.name_seventh(0, "Another".into()));
        assert_eq!(game.seventh_name(), Some("The Hollow"));
        assert!(!game.name_seventh(1, "Bryn's".into()), "only the Seventh name it");
    }

    #[test]
    fn a_sevenths_death_weighs_twice_on_its_land() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        game.characters[0].seventh = true;
        let mut events = Vec::new();
        game.fell(1, Cause::LongSleep, CORRUPTION_PER_DEATH, Tick::new(1), &mut events);
        let once = game.zones[0].corruption();
        assert_eq!(once, CORRUPTION_PER_DEATH);
        game.fell(0, Cause::LongSleep, CORRUPTION_PER_DEATH, Tick::new(2), &mut events);
        assert_eq!(game.zones[0].corruption(), once + 2 * CORRUPTION_PER_DEATH);
    }
}
