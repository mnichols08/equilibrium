//! Light rises with spell use (design doc 5, ecosystem traits).
//!
//! Each practice worked and each glyph cut adds [`LIGHT_PER_SPELL`] to its
//! land's light, up to [`MOST_LIGHT`]; light fades by one every
//! [`LIGHT_FADES_EVERY`]. A land is lit at [`LIT_AT`] or more.
//!
//! - **Reward.** In a lit land old writing shows plainly: deciphering takes
//!   half as long. And light holds void phantoms off, as a living Lunar does.
//! - **Consequence.** Light scorches what grows in the dark: a lit land's
//!   deposits regrow at [`LIT_GROWTH_PERCENT`] of their pace. And, as the
//!   doc's Bioluminescent Forest has it, the over-lit fungi draw aggressive
//!   nocturnal fauna: every hour a lit land holds fewer than
//!   [`NOCTURNAL_MOST`] of them, another lurker comes to its open ground
//!   for the hour.

use super::Game;
use alloc::vec::Vec;

use crate::content::{LIGHT_FADES_EVERY, LIGHT_PER_SPELL, LIT_AT, LIT_GROWTH_PERCENT, MOST_LIGHT, NOCTURNAL_MOST};
use crate::creature::CreatureKind;
use crate::event::Event;
use eq_clock::Tick;
use eq_world_graph::PlaceId;

impl Game {
    /// Spell work at `place` brightens its land.
    pub(super) fn kindle(&mut self, place: PlaceId) {
        let zone = self.zone_index(place);
        let light = &mut self.zones[zone].light;
        *light = (*light + LIGHT_PER_SPELL).min(MOST_LIGHT);
    }

    /// Whether the land at `place` is lit.
    pub fn is_lit(&self, place: PlaceId) -> bool {
        self.zone_at(place).light >= LIT_AT
    }

    /// Every hour, lit lands draw nocturnal fauna, and light fades from every land.
    pub(super) fn fade_light(&mut self, now: Tick, events: &mut Vec<Event>) {
        if now.get() == 0 || !now.get().is_multiple_of(LIGHT_FADES_EVERY.as_ticks()) {
            return;
        }
        for zone in 0..self.zones.len() {
            if self.zones[zone].light < LIT_AT {
                continue;
            }
            let prowling = self
                .creatures
                .iter()
                .filter(|creature| creature.being.kind == CreatureKind::Lurker && creature.gone_at.is_some() && self.zones[zone].contains(creature.place))
                .count();
            if prowling < NOCTURNAL_MOST {
                self.let_loose(CreatureKind::Lurker, zone, now + LIGHT_FADES_EVERY, now, events);
            }
        }
        for zone in &mut self.zones {
            zone.light = zone.light.saturating_sub(1);
        }
    }

    /// How much of its usual regrowth the land `zone` gets, in percent.
    pub(super) fn light_growth_percent(&self, zone: usize) -> u32 {
        if self.zones[zone].light >= LIT_AT { LIT_GROWTH_PERCENT } else { 100 }
    }
}

#[cfg(test)]
mod tests {
    use eq_clock::Tick;

    use crate::content::{LIGHT_FADES_EVERY, LIT_AT, LIT_GROWTH_PERCENT};
    use crate::game::Game;

    #[test]
    fn spells_light_a_land_which_scorches_its_growth_and_fades() {
        let mut game = Game::new(1, &["Ash"]);
        let here = game.characters[0].place();
        let zone = game.zone_index(here);
        assert!(!game.is_lit(here));
        for _ in 0..LIT_AT {
            game.kindle(here);
        }
        assert!(game.is_lit(here));
        assert_eq!(game.light_growth_percent(zone), LIT_GROWTH_PERCENT);
        let before = game.creatures.len();
        let mut events = alloc::vec::Vec::new();
        game.fade_light(Tick::new(LIGHT_FADES_EVERY.as_ticks()), &mut events);
        assert!(!game.is_lit(here), "it fades");
        assert_eq!(game.creatures.len(), before + 1, "the light draws a lurker");
        assert_eq!(game.creatures.last().unwrap().being.kind, crate::creature::CreatureKind::Lurker);
        assert_eq!(game.light_growth_percent(zone), 100);
    }
}
