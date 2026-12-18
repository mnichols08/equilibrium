//! What each kind of country does to those in it.
//!
//! Every biome has a hazard and a boon. The hazard falls on the living who
//! are out in the open (not in a haven or under their own roof) and are not
//! of the biome's own blood: a land's natives take its blood, so a land is
//! hard on visitors and kind to its own. The boon is for everyone there.
//! Neither ever takes the last of anyone's health.
//!
//! | Biome | Hazard, for outsiders in the open | Boon, for everyone |
//! | --- | --- | --- |
//! | Shoreline | Cold spray: no mending at high tide | Low tide: mending doubled in the open |
//! | Volcanic | Heat: health drains, down to a floor | Ore yields a quarter more |
//! | Caverns | Cave-in: a third haul running at one seam brings the roof down | Storms never reach underground |
//! | Wetlands | Mud: leaving a wild place takes twice as long | The water shows the dead: the living see spirits |
//! | Salt Flats | Dehydration: no mending | Flat ground: everyone leaves a place a quarter faster |
//! | Forest | Vines: a sleeper is held and hurt, not mended | Wood and kelp yield a quarter more |
//!
//! Each biome also has a second hazard that flares now and then: see
//! `flares`.

use eq_clock::Tick;
use eq_world_graph::PlaceId;

use super::Game;
use crate::biome::Biome;
use crate::character::{Character, CharacterId};
use crate::content::{
    CAVE_IN_AFTER_HAULS, CAVE_IN_HARM, HEAT_FLOOR, LOW_TIDE, MENDING, MUD_TRAVEL_PERCENT, RICH_YIELD_PERCENT,
    SALT_FLATS_TRAVEL_PERCENT, TIDE,
};
use crate::types::{Resource, Safety};

impl Game {
    /// The biome of the land at `place`, if it is a land.
    pub(super) fn biome_at(&self, place: PlaceId) -> Option<Biome> {
        self.zone_at(place).biome()
    }

    /// Whether `character` is out in the open: alive, and neither in a
    /// haven nor under their own roof.
    fn in_the_open(&self, character: &Character) -> bool {
        !character.is_spirit()
            && !self.is_sheltered(character)
            && self.map.place(character.place()).is_some_and(|place| place.safety != Safety::Haven)
    }

    /// The biome whose hazard `character` is open to where they stand, if
    /// any: they are in the open, in a land not of their blood.
    pub fn hazard_for(&self, character: &Character) -> Option<Biome> {
        let native = self.biome_at(character.place())?;
        // In the Paradox State a land's hazard is another biome's.
        let biome = self.shifted(native);
        // Whoever died here before came back proof against it.
        let marked = character.mutation() == Some(native);
        (self.in_the_open(character) && Biome::of(character.bloodline()) != native && !marked).then_some(biome)
    }

    /// What the biome does to `usual` mending of the character at `index`.
    pub(super) fn biome_mending(&self, index: usize, usual: i64, now: Tick) -> i64 {
        let character = &self.characters[index];
        let high_tide = !TIDE.is_within(now, LOW_TIDE);
        match self.hazard_for(character) {
            Some(Biome::Shoreline) if high_tide => 0,
            Some(Biome::Volcanic) if i64::from(character.health()) > HEAT_FLOOR => -MENDING,
            Some(Biome::Volcanic | Biome::SaltFlats) => 0,
            Some(Biome::Forest) if character.is_lying_down() => -MENDING,
            _ if !high_tide && self.in_the_open(character) && self.biome_at(character.place()) == Some(Biome::Shoreline) => {
                usual * 2
            }
            _ => usual,
        }
    }

    /// How long leaving `from` takes the character at `index`, in percent,
    /// for the ground underfoot.
    pub(super) fn biome_travel_percent(&self, index: usize, from: PlaceId) -> u64 {
        let character = &self.characters[index];
        let wild = self.map.place(from).is_some_and(|place| place.safety != Safety::Haven);
        if !wild {
            return 100;
        }
        match (self.biome_at(from), self.hazard_for(character)) {
            // Boots take rough ground in their stride.
            (_, Some(Biome::Wetlands)) if character.has(crate::crafting::Gear::Boots) => 100,
            (_, Some(Biome::Wetlands)) => character.rough_ground_percent(MUD_TRAVEL_PERCENT),
            (Some(Biome::SaltFlats), _) => SALT_FLATS_TRAVEL_PERCENT,
            // Total darkness underground, unless they carry light or spellwork lights the land.
            (_, Some(Biome::Caverns)) if !character.has(crate::crafting::Gear::Lantern) && !self.is_lit(from) => {
                crate::content::DARK_TRAVEL_PERCENT
            }
            _ => 100,
        }
    }

    /// The share, in percent, of a haul of `resource` at `place` that the
    /// biome gives.
    pub(super) fn biome_yield_percent(&self, place: PlaceId, resource: Resource) -> u64 {
        match (self.biome_at(place), resource) {
            (Some(Biome::Volcanic), Resource::Ore) | (Some(Biome::Forest), Resource::Driftwood | Resource::Kelp) => {
                RICH_YIELD_PERCENT
            }
            _ => 100,
        }
    }

    /// After the character at `index` has dug at `place`: an outsider who
    /// keeps at one seam underground brings the roof down on themselves.
    /// Returns the harm done, if any.
    pub(super) fn cave_in(&mut self, index: usize, place: PlaceId, resource: Resource, now: Tick) -> Option<u32> {
        let character = &self.characters[index];
        let digging = resource.skill() == crate::types::SkillKind::Mining;
        if !digging || self.hazard_for(character) != Some(Biome::Caverns) || character.worked.hauls(place, now) < CAVE_IN_AFTER_HAULS {
            return None;
        }
        let character = &mut self.characters[index];
        let harm = character.poison_harm(CAVE_IN_HARM).min(character.health().saturating_sub(1));
        character.mend(-i64::from(harm));
        Some(harm)
    }

    /// Whether storms cannot reach `place`: deep underground.
    pub(super) fn out_of_the_weather(&self, place: PlaceId) -> bool {
        self.biome_at(place) == Some(Biome::Caverns)
    }

    /// Whether `viewer`, alive, sees the dead in the water where they stand.
    pub(super) fn sees_in_the_water(&self, viewer: CharacterId) -> bool {
        self.character(viewer)
            .is_some_and(|character| !character.is_spirit() && self.biome_at(character.place()) == Some(Biome::Wetlands))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bloodline::Bloodline;
    use crate::content::HAVEN_MENDING;
    use crate::Solo;

    /// A founded world, with the player (Tidal, of the shoreline) carried to
    /// a worked place in the land of `biome`.
    fn visiting(biome: Biome) -> (Game, usize, PlaceId) {
        let solo = Solo::founded(7, "Wren");
        let mut game = solo.game().clone();
        // The solo world has four lands; a fifth or sixth biome is tried in
        // the second land's place.
        let zone = game.zones.iter().position(|zone| zone.biome() == Some(biome)).unwrap_or_else(|| {
            let second = game.zones.iter().enumerate().filter(|(_, zone)| zone.founder.is_some()).nth(1).expect("a second land").0;
            game.zones[second].biome = Some(biome);
            second
        });
        let place = game.zones[zone]
            .place_ids()
            .find(|&id| game.map.place(id).is_some_and(|place| place.safety == Safety::Buffer && place.deposit.is_some()))
            .expect("open ground");
        game.occupancy.leave(game.characters[0].place, crate::game::id_at(0));
        game.characters[0].place = place;
        game.occupancy.enter(place, crate::game::id_at(0));
        (game, 0, place)
    }

    const HIGH_TIDE: Tick = Tick::new(LOW_TIDE.as_ticks() + 1);

    #[test]
    fn a_land_is_hard_on_visitors_and_kind_to_its_own() {
        let (mut game, me, _) = visiting(Biome::Volcanic);
        assert_eq!(game.hazard_for(&game.characters[me]), Some(Biome::Volcanic));
        assert_eq!(game.biome_mending(me, MENDING, Tick::ZERO), -MENDING, "the heat wears an outsider down");
        game.characters[me].bloodline = Bloodline::Ash;
        assert_eq!(game.hazard_for(&game.characters[me]), None);
        assert_eq!(game.biome_mending(me, MENDING, Tick::ZERO), MENDING, "the Ash line is at home in the heat");
    }

    #[test]
    fn the_heat_never_takes_more_than_it_leaves() {
        let (mut game, me, _) = visiting(Biome::Volcanic);
        game.characters[me].mend(-(100 - HEAT_FLOOR));
        assert_eq!(game.biome_mending(me, MENDING, Tick::ZERO), 0);
    }

    #[test]
    fn the_sea_spray_chills_at_high_tide_and_the_low_tide_mends_everyone() {
        let (mut game, me, _) = visiting(Biome::Shoreline);
        game.characters[me].bloodline = Bloodline::Ash;
        assert_eq!(game.biome_mending(me, MENDING, HIGH_TIDE), 0);
        assert_eq!(game.biome_mending(me, MENDING, Tick::ZERO), 2 * MENDING);
        game.characters[me].bloodline = Bloodline::Tidal;
        assert_eq!(game.biome_mending(me, MENDING, HIGH_TIDE), MENDING);
        assert_eq!(game.biome_mending(me, HAVEN_MENDING, Tick::ZERO), 2 * HAVEN_MENDING);
    }

    #[test]
    fn the_wetlands_mire_outsiders_and_the_flats_speed_everyone() {
        let (game, me, place) = visiting(Biome::Wetlands);
        assert_eq!(game.biome_travel_percent(me, place), MUD_TRAVEL_PERCENT);
        assert!(game.sees_in_the_water(crate::game::id_at(me)));
        let (game, me, place) = visiting(Biome::SaltFlats);
        assert_eq!(game.biome_travel_percent(me, place), SALT_FLATS_TRAVEL_PERCENT);
        assert_eq!(game.biome_mending(me, MENDING, Tick::ZERO), 0, "an outsider dries out in the open");
    }

    #[test]
    fn the_salt_flats_dry_an_outsider_until_they_drink_and_leave_caravans_exposed() {
        let (mut game, me, place) = visiting(Biome::SaltFlats);
        for _ in 0..20 {
            game.spend_stamina(me, place);
        }
        assert_eq!(game.characters[me].thirst(), crate::content::MOST_THIRST);
        for _ in 0..50 {
            game.rest_stamina(me, Tick::new(crate::content::HEALTH_MENDS_EVERY.as_ticks()));
        }
        assert_eq!(game.characters[me].stamina(), 100 - crate::content::MOST_THIRST, "thirst holds stamina down");
        // Drinking at a haven.
        let haven = game.zone_at(place).anchor();
        game.occupancy.leave(place, crate::game::id_at(me));
        game.characters[me].place = haven;
        game.occupancy.enter(haven, crate::game::id_at(me));
        game.rest_stamina(me, Tick::ZERO);
        assert_eq!(game.characters[me].thirst(), 0);
        // Out on the flats, a caravan has no cover.
        game.occupancy.leave(haven, crate::game::id_at(me));
        game.characters[me].place = place;
        game.occupancy.enter(place, crate::game::id_at(me));
        let plain = game.landing(None, Some(me), 100, Tick::ZERO);
        game.characters[me].caravan = Some(0);
        assert_eq!(game.landing(None, Some(me), 100, Tick::ZERO), plain * crate::content::CARAVAN_EXPOSED_PERCENT / 100);
    }

    #[test]
    fn the_caverns_are_dark_to_an_outsider_without_a_lantern_or_a_lit_land() {
        use crate::crafting::{Gear, Worn};
        let (mut game, me, place) = visiting(Biome::Caverns);
        assert_eq!(game.biome_travel_percent(me, place), crate::content::DARK_TRAVEL_PERCENT);
        game.characters[me].kit.push(Worn { gear: Gear::Lantern, left: 10, tuned: false, glyph: false });
        assert_eq!(game.biome_travel_percent(me, place), 100, "a lantern lights the way");
        game.characters[me].kit.clear();
        for _ in 0..crate::content::LIT_AT {
            game.kindle(place);
        }
        assert_eq!(game.biome_travel_percent(me, place), 100, "and so does a land lit with spellwork");
    }

    #[test]
    fn at_low_tide_the_shore_gives_up_tide_glass_with_the_kelp() {
        let (game, me, _) = visiting(Biome::Shoreline);
        let zone = game.zone_index(game.characters[me].place());
        let kelp = game.zones[zone].place_ids().find(|&id| {
            game.map.place(id).is_some_and(|place| place.safety == Safety::Buffer && place.deposit.is_some_and(|deposit| deposit.resource == Resource::Kelp))
        });
        let kelp = kelp.expect("kelp on the shore");
        let gather_at = |at: Tick| {
            let mut game = game.clone();
            game.occupancy.leave(game.characters[me].place, crate::game::id_at(me));
            game.characters[me].place = kelp;
            game.occupancy.enter(kelp, crate::game::id_at(me));
            game.characters[me].strengthen(crate::types::Attribute::Vigor, 40);
            let mut events = alloc::vec::Vec::new();
            eq_events::World::apply(&mut game, &crate::command::Command::gather(crate::game::id_at(me)), at, &mut events);
            (game.characters[me].carried(Resource::Kelp), game.characters[me].carried(Resource::Tideglass))
        };
        let (hauled, glass) = gather_at(Tick::new(1));
        assert!(TIDE.is_within(Tick::new(1), LOW_TIDE) && hauled >= crate::content::BYPRODUCT_EVERY, "{hauled}");
        assert_eq!(glass, hauled / crate::content::BYPRODUCT_EVERY);
        let (_, glass) = gather_at(HIGH_TIDE);
        assert_eq!(glass, 0, "nothing at high tide");
    }

    #[test]
    fn the_volcanic_heat_drains_an_outsider_in_the_open_instead_of_resting_them() {
        let (mut game, me, _) = visiting(Biome::Volcanic);
        game.rest_stamina(me, Tick::ZERO);
        assert_eq!(game.characters[me].stamina(), 100 - crate::content::HEAT_DRAINS);
        let (mut game, me, _) = visiting(Biome::Forest);
        game.characters[me].stamina = 50;
        game.rest_stamina(me, Tick::new(crate::content::HEALTH_MENDS_EVERY.as_ticks()));
        assert!(game.characters[me].stamina() > 50, "elsewhere, standing still rests");
    }

    #[test]
    fn hammering_one_seam_underground_brings_the_roof_down_on_an_outsider() {
        let (mut game, me, place) = visiting(Biome::Caverns);
        let now = Tick::new(10);
        for _ in 0..CAVE_IN_AFTER_HAULS {
            assert_eq!(game.cave_in(me, place, Resource::Ore, now), None);
            game.characters[me].worked.work(place, now);
        }
        assert_eq!(game.cave_in(me, place, Resource::Ore, now), Some(CAVE_IN_HARM));
        assert_eq!(game.cave_in(me, place, Resource::Kelp, now), None, "picking moss brings nothing down");
        game.characters[me].bloodline = Bloodline::Stone;
        assert_eq!(game.cave_in(me, place, Resource::Ore, now), None, "the Stone line knows the rock");
        assert!(game.out_of_the_weather(place));
    }

    #[test]
    fn the_forest_holds_a_sleeping_outsider_and_feeds_everyone() {
        let (mut game, me, place) = visiting(Biome::Forest);
        assert_eq!(game.biome_yield_percent(place, Resource::Driftwood), RICH_YIELD_PERCENT);
        assert_eq!(game.biome_yield_percent(place, Resource::Ore), 100);
        assert_eq!(game.biome_mending(me, MENDING, Tick::ZERO), MENDING, "awake, the vines let you be");
        game.characters[me].lie_down(Tick::ZERO);
        assert_eq!(game.biome_mending(me, MENDING, Tick::ZERO), -MENDING);
    }

    #[test]
    fn working_a_lands_common_ground_turns_up_its_own_byproduct() {
        let mut tried = 0;
        for biome in Biome::ALL {
            let (mut game, me, _) = visiting(biome);
            let zone = game.zone_index(game.characters[me].place());
            // A place in this land holding what turns something up.
            let Some((place, resource, found)) = game.zones[zone].place_ids().find_map(|id| {
                let resource = game.map.place(id)?.deposit?.resource;
                (game.map.place(id)?.safety == Safety::Buffer).then_some(())?;
                Some((id, resource, biome.byproduct(resource)?))
            }) else {
                continue;
            };
            game.occupancy.leave(game.characters[me].place, crate::game::id_at(me));
            game.characters[me].place = place;
            game.occupancy.enter(place, crate::game::id_at(me));
            tried += 1;
            game.characters[me].strengthen(crate::types::Attribute::Vigor, 40);
            let mut events = alloc::vec::Vec::new();
            eq_events::World::apply(&mut game, &crate::command::Command::gather(crate::game::id_at(me)), Tick::new(1), &mut events);
            let hauled = game.characters[me].carried(resource);
            assert_eq!(game.characters[me].carried(found), hauled / crate::content::BYPRODUCT_EVERY, "{biome:?}");
            // And the land's market counts it as the land's own.
            assert!(game.market_at(place).yields(found));
        }
        assert!(tried >= 4, "{tried}");
    }
}
