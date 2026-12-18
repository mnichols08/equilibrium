//! Kinship permissions (design doc 12's open question 6: invitation trees
//! and anti-griefing).
//!
//! A founder may `lock` their house. While it is locked, its roof shelters
//! only the founder and those they have given a key to (`key <name>`, and
//! `unkey <name>` to take it back); `unlock` opens it to all their land's
//! people again, as every house is to begin with.
//!
//! - **Reward.** Nobody slipped into a land, by invitation or by birth, can
//!   sleep safe under its roof, or lie in wait there, unless the founder
//!   trusts them.
//! - **Consequence.** Kin without a key are out in the open like anyone,
//!   and the founder has to keep the keys.

use alloc::string::String;
use alloc::vec::Vec;

use super::Game;
use crate::character::Character;
use crate::combat::FoundRefusal;
use crate::event::Outcome;

impl Game {
    /// Whether the roof of the land `zone` shelters `character`.
    pub(super) fn roof_shelters(&self, zone: usize, character: &Character) -> bool {
        let land = &self.zones[zone];
        if !land.locked {
            return true;
        }
        let founder = land.founder.and_then(|id| self.character(id)).is_some_and(|founder| founder.name() == character.name());
        founder || land.keys.iter().any(|key| key.eq_ignore_ascii_case(character.name()))
    }

    /// The founder at `index` locks their house, or opens it again.
    pub(super) fn lock_house(&mut self, index: usize, locked: bool, outcomes: &mut Vec<Outcome>) {
        match self.founded_by(index) {
            Ok(zone) => {
                self.zones[zone].locked = locked;
                outcomes.push(Outcome::HouseLocked { locked });
            }
            Err(why) => outcomes.push(Outcome::CannotFound { why }),
        }
    }

    /// The founder at `index` gives `raw` a key to their house, or takes it back.
    pub(super) fn give_key(&mut self, index: usize, raw: &str, given: bool, outcomes: &mut Vec<Outcome>) {
        let checked = self.founded_by(index).and_then(|zone| {
            let kin = self
                .characters
                .iter()
                .enumerate()
                .find(|(at, character)| *at != index && character.name().eq_ignore_ascii_case(raw.trim()) && self.land_of(character) == zone)
                .map(|(_, character)| String::from(character.name()))
                .ok_or(FoundRefusal::NotKin)?;
            Ok((zone, kin))
        });
        match checked {
            Ok((zone, name)) => {
                let keys = &mut self.zones[zone].keys;
                keys.retain(|key| !key.eq_ignore_ascii_case(&name));
                if given {
                    keys.push(name.clone());
                }
                outcomes.push(Outcome::Keyed { name, given });
            }
            Err(why) => outcomes.push(Outcome::CannotFound { why }),
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;
    use eq_events::World;

    use crate::command::{Action, Command};
    use crate::combat::FoundRefusal;
    use crate::event::{Event, Outcome};
    use crate::game::{id_at, Game};

    fn act(game: &mut Game, who: usize, action: Action) -> Option<Outcome> {
        let mut events = Vec::new();
        game.characters[who].busy_until = Tick::ZERO;
        game.apply(&Command { who: id_at(who), action }, Tick::new(1), &mut events);
        events.into_iter().find_map(|event| match event {
            Event::Character { who: actor, outcome } if actor == id_at(who) => Some(outcome),
            _ => None,
        })
    }

    #[test]
    fn a_locked_house_shelters_only_its_founder_and_those_with_keys() {
        let mut game = Game::new_world(7, 1, &[]);
        let mut events = Vec::new();
        game.apply(&Command::join(id_at(0), "Ash"), Tick::ZERO, &mut events);
        game.apply(&Command::invite(id_at(0), "Bryn"), Tick::ZERO, &mut events);
        game.apply(&Command::join(id_at(1), "Bryn"), Tick::ZERO, &mut events);
        let zone = game.land_of(&game.characters[0]);
        assert_eq!(game.land_of(&game.characters[1]), zone);
        // A house, with both of them in it.
        let house = game.zones[zone].place_ids().find(|&place| game.map.place(place).is_some_and(|data| data.lair.is_none() && data.safety != crate::types::Safety::Haven)).unwrap();
        game.zones[zone].hall = Some(house);
        for who in 0..2 {
            game.occupancy.leave(game.characters[who].place, id_at(who));
            game.characters[who].place = house;
            game.occupancy.enter(house, id_at(who));
        }
        assert!(game.is_sheltered(&game.characters[1]), "open to all the land's people at first");

        assert_eq!(act(&mut game, 1, Action::LockHouse(true)), Some(Outcome::CannotFound { why: FoundRefusal::NotFounder }));
        assert_eq!(act(&mut game, 0, Action::LockHouse(true)), Some(Outcome::HouseLocked { locked: true }));
        assert!(game.is_sheltered(&game.characters[0]), "the founder is always at home");
        assert!(!game.is_sheltered(&game.characters[1]), "kin without a key are out in the open");

        assert_eq!(act(&mut game, 0, Action::Key { name: "nobody".into(), given: true }), Some(Outcome::CannotFound { why: FoundRefusal::NotKin }));
        assert_eq!(act(&mut game, 0, Action::Key { name: "bryn".into(), given: true }), Some(Outcome::Keyed { name: "Bryn".into(), given: true }));
        assert!(game.is_sheltered(&game.characters[1]));
        act(&mut game, 0, Action::Key { name: "Bryn".into(), given: false });
        assert!(!game.is_sheltered(&game.characters[1]), "a key taken back");
        act(&mut game, 0, Action::LockHouse(false));
        assert!(game.is_sheltered(&game.characters[1]), "and an unlocked house is open again");
    }
}
