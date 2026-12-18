//! Ascension: the fourth state of passing in the design doc.
//!
//! The living may give up their life and body entirely (`ascend`) at their
//! own land's shrine, or wherever the Behemoth stands. It costs them this
//! life, all they carry, and the longer road the afterlife asks after every
//! death. In return the land is blessed for an hour: its people and their
//! allies strike harder and take less within it. The offering costs the land
//! no corruption, and since nothing is left of the body to rob or disturb,
//! the next life always remembers this one. The land will not take an
//! offering from the marked or an outlaw.

use alloc::vec::Vec;

use eq_clock::Tick;

use super::{id_at, Game};
use crate::combat::AscendRefusal;
use crate::content::{ASCENDED_GUARD_PERCENT, ASCENDED_STRIKE_PERCENT, ASCENSION_LASTS};
use crate::creature::CreatureKind;
use crate::event::{Event, Outcome};
use crate::pact::Pact;
use crate::types::{Cause, Passing, Standing};

impl Game {
    /// The character at `index` gives their life to bless the land.
    pub(super) fn ascend(&mut self, index: usize, now: Tick, outcomes: &mut Vec<Outcome>, events: &mut Vec<Event>) {
        let who = id_at(index);
        let character = &self.characters[index];
        let place = character.place();
        let home = self.land_of(character);
        let at_shrine = self.zones[home].anchor() == place;
        let before_the_behemoth = self.creatures_at(place).any(|creature| creature.being.kind == CreatureKind::Behemoth);
        if !at_shrine && !before_the_behemoth {
            return outcomes.push(Outcome::CannotAscend { why: AscendRefusal::NotHere });
        }
        if character.standing() == Standing::Marked || character.is_outlaw() {
            return outcomes.push(Outcome::CannotAscend { why: AscendRefusal::Unworthy });
        }
        let blessed = self.zone_index(place);
        self.encode(index, super::Deed::Ascended);
        self.fell(index, Cause::Ascension, 0, now, events);
        // Nothing is left: no body to rise or rob, and nothing beside it.
        self.relics.retain(|relic| !(relic.owner == who && relic.place == place));
        if let Some(death) = self.characters[index].death_mut() {
            death.buried = true;
            death.passing = Passing::Ascended;
        }
        self.zones[blessed].blessed_until = Some(now + ASCENSION_LASTS);
        for witness in self.occupants_of_zone(blessed) {
            if witness != who {
                events.push(Event::Character { who: witness, outcome: Outcome::LandBlessed { by: who } });
            }
        }
    }

    /// Everyone standing in the zone at `zone`.
    fn occupants_of_zone(&self, zone: usize) -> Vec<crate::character::CharacterId> {
        self.characters
            .iter()
            .enumerate()
            .filter(|(_, character)| self.zones[zone].contains(character.place()))
            .map(|(index, _)| id_at(index))
            .collect()
    }

    /// How much of a blow the blessing changes, for the character at
    /// `index`, striking or struck: the land's own and their allies are
    /// blessed while in a blessed land.
    pub(super) fn blessing_percent(&self, index: usize, striking: bool, now: Tick) -> u32 {
        let character = &self.characters[index];
        let zone = self.zone_index(character.place());
        if !self.zones[zone].is_blessed(now) {
            return 100;
        }
        let home = self.land_of(character);
        let theirs = home == zone || self.pacts.between(home, zone) == Some(Pact::Alliance);
        match (theirs, striking) {
            (true, true) => ASCENDED_STRIKE_PERCENT,
            (true, false) => ASCENDED_GUARD_PERCENT,
            (false, _) => 100,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::CharacterId;
    use crate::Command;
    use eq_events::World;

    const ASH: CharacterId = CharacterId::new(0);

    fn ascend(game: &mut Game, at: u64) -> Vec<Event> {
        let mut events = Vec::new();
        game.apply(&Command { who: ASH, action: crate::Action::Ascend }, Tick::new(at), &mut events);
        events
    }

    #[test]
    fn a_life_given_at_the_shrine_blesses_the_land_and_leaves_nothing_behind() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        game.characters[0].stow(crate::types::Resource::Ore, 40);
        let events = ascend(&mut game, 100);
        assert!(events.contains(&Event::Character { who: CharacterId::new(1), outcome: Outcome::LandBlessed { by: ASH } }));
        let death = game.characters[0].death().expect("dead");
        assert_eq!((death.passing, death.buried, death.is_remembered()), (Passing::Ascended, true, true));
        assert_eq!(game.relics_at(game.anchor()).count(), 0, "what was carried went with them");
        assert_eq!(game.zones[0].corruption(), 0, "an offering costs the land nothing");
        assert!(game.zones[0].is_blessed(Tick::new(101)));
        assert!(!game.zones[0].is_blessed(Tick::new(100 + ASCENSION_LASTS.as_ticks())));
        assert_eq!(game.blessing_percent(1, true, Tick::new(101)), ASCENDED_STRIKE_PERCENT);
        assert_eq!(game.blessing_percent(1, false, Tick::new(101)), ASCENDED_GUARD_PERCENT);
    }

    #[test]
    fn it_is_given_only_at_the_shrine_and_only_by_the_worthy() {
        let mut game = Game::new(1, &["Ash"]);
        let mut events = Vec::new();
        game.apply(&Command::go(ASH, "north"), Tick::new(0), &mut events);
        let refused = ascend(&mut game, 100);
        assert!(refused.contains(&Event::Character { who: ASH, outcome: Outcome::CannotAscend { why: AscendRefusal::NotHere } }));
        let mut game = Game::new(1, &["Ash"]);
        game.characters[0].infamy = crate::content::OUTLAW_AT;
        let refused = ascend(&mut game, 100);
        assert!(refused.contains(&Event::Character { who: ASH, outcome: Outcome::CannotAscend { why: AscendRefusal::Unworthy } }));
        assert!(game.characters[0].death().is_none());
    }
}
