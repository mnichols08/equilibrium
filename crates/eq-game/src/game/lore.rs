//! The rules for lore (see `crate::lore`).

use alloc::vec::Vec;

use eq_clock::Tick;
use eq_world_graph::PlaceId;

use super::{id_at, Game};
use crate::biome::Biome;
use crate::content::{DECIPHER_ATTUNEMENT, DECIPHER_TIME, LIBRARY_PERCENT, SIGN_TIME, VAULT_HOARD};
use crate::creature::Relic;
use crate::event::Outcome;
use crate::faction::NOBODY;
use crate::lore::{LoreId, LoreRefusal, SHARDS_PER_TEXT};
use crate::types::{Attribute, Resource, Safety};

impl Game {
    /// Where the Lore Shards of the land `zone` are cut, part by part: the
    /// first of its wild places that are neither lairs nor its rare ground.
    pub fn lore_places(&self, zone: usize) -> Vec<PlaceId> {
        let Some(biome) = self.zones[zone].biome() else { return Vec::new() };
        if self.zones[zone].founder().is_none() {
            return Vec::new();
        }
        self.zones[zone]
            .place_ids()
            .filter(|&place| {
                self.map.place(place).is_some_and(|data| {
                    data.safety != Safety::Haven && data.lair.is_none() && data.deposit.is_none_or(|deposit| deposit.resource != biome.rare())
                })
            })
            .take(SHARDS_PER_TEXT)
            .collect()
    }

    /// Where the land `zone`'s Ruin Inscription stands: its rare ground.
    pub fn inscription_place(&self, zone: usize) -> Option<PlaceId> {
        let biome = self.zones[zone].biome()?;
        self.zones[zone].founder()?;
        self.zones[zone]
            .place_ids()
            .find(|&place| self.map.place(place).is_some_and(|data| data.deposit.is_some_and(|deposit| deposit.resource == biome.rare())))
    }

    /// The Lore Shard cut at `place`, if any.
    pub fn lore_at(&self, place: PlaceId) -> Option<LoreId> {
        let zone = self.zone_index(place);
        let part = self.lore_places(zone).iter().position(|&at| at == place)?;
        Some(LoreId { land: self.zones[zone].anchor(), part: part as u8 })
    }

    /// Whether the character at `index` can read the stones of the land `zone`.
    fn can_read(&self, index: usize, zone: usize) -> bool {
        let character = &self.characters[index];
        character.attribute(Attribute::Attunement).level() >= DECIPHER_ATTUNEMENT
            || Biome::of(character.bloodline()) == self.zones[zone].biome().unwrap_or_default()
    }

    /// The character at `index` deciphers what is cut in the stone where
    /// they stand.
    pub(super) fn decipher(&mut self, index: usize, now: Tick, outcomes: &mut Vec<Outcome>) {
        let here = self.characters[index].place();
        let zone = self.zone_index(here);
        let lore = self.lore_at(here);
        let inscription = self.inscription_place(zone) == Some(here);
        if lore.is_none() && !inscription {
            return outcomes.push(Outcome::CannotDecipher { why: LoreRefusal::NothingHere });
        }
        if !self.can_read(index, zone) {
            return outcomes.push(Outcome::CannotDecipher { why: LoreRefusal::CannotRead });
        }
        let vault_found = inscription && !self.zones[zone].vault_opened;
        let new_lore = lore.filter(|id| !self.characters[index].journal.contains(id));
        if !vault_found && new_lore.is_none() && !inscription {
            return outcomes.push(Outcome::CannotDecipher { why: LoreRefusal::AlreadyRead });
        }
        let lit = self.is_lit(here);
        let time = if lit { DECIPHER_TIME.as_ticks() / 2 } else { DECIPHER_TIME.as_ticks() };
        let time = self.characters[index].skilled_down(crate::types::SkillKind::AttunementFocus, time, 50);
        self.characters[index].busy_until = now + eq_clock::Duration::ticks(time);
        self.characters[index].drill(crate::types::SkillKind::AttunementFocus, outcomes);
        if let Some(id) = new_lore {
            self.characters[index].journal.push(id);
            let read = self.characters[index].journal.iter().filter(|known| known.land == id.land).count();
            outcomes.push(Outcome::ReadLore { id, read: read as u8 });
        }
        if inscription {
            if vault_found {
                self.zones[zone].vault_opened = true;
                let mut hoard = [0; Resource::ALL.len()];
                if let Some(biome) = self.zones[zone].biome() {
                    hoard[biome.rare().index()] = VAULT_HOARD;
                }
                self.relics.extend(Relic::new(NOBODY, here, hoard, now));
            }
            outcomes.push(Outcome::ReadInscription { land: self.zones[zone].anchor(), vault: vault_found });
        }
    }

    /// The character at `index` gives what their journal holds to their
    /// faction's library, at its keep.
    pub(super) fn donate(&mut self, index: usize, now: Tick, outcomes: &mut Vec<Outcome>) {
        let who = id_at(index);
        let Some(faction) = self.factions.of(who).filter(|faction| faction.is_formed() && faction.keep == self.characters[index].place())
        else {
            return outcomes.push(Outcome::CannotDecipher { why: LoreRefusal::NoLibrary });
        };
        let id = faction.id;
        let new: Vec<LoreId> = self.characters[index].journal.iter().copied().filter(|lore| !faction.library.contains(lore)).collect();
        if new.is_empty() {
            return outcomes.push(Outcome::CannotDecipher { why: LoreRefusal::NothingToGive });
        }
        if let Some(faction) = self.factions.get_mut(id) {
            faction.library.extend(new.iter().copied());
            faction.library.sort_unstable();
        }
        self.characters[index].busy_until = now + SIGN_TIME;
        outcomes.push(Outcome::Donated { shards: new.len() as u32 });
    }

    /// How much more the character at `index` gathers and strikes where
    /// they stand, in percent: their faction's library holds this land's
    /// whole text.
    pub(super) fn library_percent(&self, index: usize) -> u32 {
        let who = id_at(index);
        let land = self.zone_at(self.characters[index].place()).anchor();
        let whole = self.factions.of(who).filter(|faction| faction.is_formed()).is_some_and(|faction| {
            (0..SHARDS_PER_TEXT as u8).all(|part| faction.library.contains(&LoreId { land, part }))
        });
        if whole { LIBRARY_PERCENT } else { 100 }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;
    use eq_events::World;

    use crate::command::{Action, Command};
    use crate::event::{Event, Outcome};
    use crate::game::{id_at, Game};
    use crate::lore::{LoreRefusal, SHARDS_PER_TEXT};
    use crate::types::{Attribute, Resource};
    use crate::Solo;

    fn act(game: &mut Game, who: usize, action: Action, at: u64) -> Vec<Outcome> {
        let mut events = Vec::new();
        game.characters[who].busy_until = Tick::ZERO;
        game.apply(&Command { who: id_at(who), action }, Tick::new(at), &mut events);
        events
            .into_iter()
            .filter_map(|event| match event {
                Event::Character { who: actor, outcome } if actor == id_at(who) => Some(outcome),
                _ => None,
            })
            .collect()
    }

    fn put(game: &mut Game, who: usize, place: eq_world_graph::PlaceId) {
        game.occupancy.leave(game.characters[who].place, id_at(who));
        game.characters[who].place = place;
        game.occupancy.enter(place, id_at(who));
    }

    #[test]
    fn every_founded_land_has_a_text_of_three_shards_and_an_inscription_in_its_rare_ground() {
        let game = Solo::founded(7, "Wren").game().clone();
        for zone in 0..game.zones.len() {
            if game.zones[zone].founder().is_none() {
                assert!(game.lore_places(zone).is_empty());
                continue;
            }
            assert_eq!(game.lore_places(zone).len(), SHARDS_PER_TEXT);
            assert!(game.inscription_place(zone).is_some());
        }
    }

    #[test]
    fn a_shard_is_read_by_the_attuned_or_the_lands_own_blood_once_into_the_journal() {
        let mut game = Solo::founded(7, "Wren").game().clone();
        let mine = game.land_of(&game.characters[0]);
        let place = game.lore_places(mine)[0];
        put(&mut game, 0, place);
        // Wren is of this land's blood.
        let read = act(&mut game, 0, Action::Decipher, 1);
        assert!(matches!(read[0], Outcome::ReadLore { read: 1, .. }));
        assert_eq!(act(&mut game, 0, Action::Decipher, 500), [Outcome::CannotDecipher { why: LoreRefusal::AlreadyRead }]);
        // A stranger without the Attunement cannot; with it, can.
        let stranger = (1..game.characters.len()).find(|&index| game.land_of(&game.characters[index]) != mine).unwrap();
        put(&mut game, stranger, place);
        assert_eq!(act(&mut game, stranger, Action::Decipher, 2), [Outcome::CannotDecipher { why: LoreRefusal::CannotRead }]);
        game.characters[stranger].strengthen(Attribute::Attunement, crate::content::DECIPHER_ATTUNEMENT);
        assert!(matches!(act(&mut game, stranger, Action::Decipher, 3)[0], Outcome::ReadLore { .. }));
    }

    #[test]
    fn the_inscription_opens_the_lands_vault_once() {
        let mut game = Solo::founded(7, "Wren").game().clone();
        let mine = game.land_of(&game.characters[0]);
        let place = game.inscription_place(mine).unwrap();
        put(&mut game, 0, place);
        let biome = game.zones[mine].biome().unwrap();
        let before: u64 = game.relics_at(place).map(|relic| relic.contents[biome.rare().index()]).sum();
        let read = act(&mut game, 0, Action::Decipher, 1);
        assert!(read.contains(&Outcome::ReadInscription { land: game.zones[mine].anchor(), vault: true }));
        let after: u64 = game.relics_at(place).map(|relic| relic.contents[biome.rare().index()]).sum();
        assert_eq!(after - before, crate::content::VAULT_HOARD);
        let again = act(&mut game, 0, Action::Decipher, 500);
        assert!(again.contains(&Outcome::ReadInscription { land: game.zones[mine].anchor(), vault: false }));
        let _ = Resource::Ore;
    }

    #[test]
    fn the_land_shows_the_weight_of_its_dead_without_anyone_saying_so() {
        let mut game = Game::new(1, &["Ash"]);
        let told = |game: &Game| crate::narrate::place(game, id_at(0), Tick::ZERO);
        assert!(!told(&game).contains("Too many have died"));
        game.zones[0].mourn(crate::content::INDICATOR_CORRUPTION);
        assert!(told(&game).contains("Too many have died"), "{}", told(&game));
    }

    #[test]
    fn a_founder_names_up_to_three_places_in_their_own_land_once_each() {
        let mut game = Solo::founded(7, "Wren").game().clone();
        let zone = game.land_of(&game.characters[0]);
        assert_eq!(game.zones[zone].founder(), Some(id_at(0)));
        let places: Vec<_> = game.zones[zone].place_ids().take(4).collect();
        for (n, &place) in places.iter().enumerate() {
            put(&mut game, 0, place);
            let name = ["Gull Rock", "Wrenfold", "Saltwatch", "Farhollow"][n];
            let named = act(&mut game, 0, Action::NameLandmark(name.into()), 1 + n as u64 * 100);
            if n < crate::content::LANDMARKS_PER_LAND {
                assert_eq!(named, [Outcome::LandmarkNamed { name: name.into() }]);
                assert_eq!(game.place_name(place), name);
            } else {
                assert!(matches!(named[0], Outcome::CannotFound { .. }), "only three");
            }
        }
        // Not twice, and not by someone who did not found the land.
        put(&mut game, 0, places[0]);
        assert!(matches!(act(&mut game, 0, Action::NameLandmark("Again".into()), 900)[0], Outcome::CannotFound { .. }));
        put(&mut game, 1, places[3]);
        assert!(matches!(act(&mut game, 1, Action::NameLandmark("Brynhold".into()), 901)[0], Outcome::CannotFound { .. }));
    }
}
