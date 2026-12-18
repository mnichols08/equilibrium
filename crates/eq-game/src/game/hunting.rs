//! Fauna Hunting and Weaving & Tanning (design doc 8.1).
//!
//! A beast brought down (a lurker, or a sentinel twice over) gives up
//! hides and meat to whoever struck the last blow, training Finesse and
//! Willpower. Meat is eaten (`eat`) to mend. Hides are tanned at a fire
//! (`refine hide`: 5 hides make 2 leather, training Finesse and
//! Resilience), and leather and rope make boots, which take rough ground
//! in their stride and wear a little with every way walked.
//!
//! The reward is food and leather for whoever hunts; the consequence is
//! the fight, and that boots wear out.

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;
    use eq_events::World;

    use crate::command::{Action, Command};
    use crate::content::{LURKER_HIDES, LURKER_MEAT, MEAT_MENDS};
    use crate::crafting::{Gear, Worn};
    use crate::event::{Event, Outcome};
    use crate::game::{id_at, Game};
    use crate::types::Resource;

    fn act(game: &mut Game, action: Action, at: u64) -> Vec<Outcome> {
        let mut events = Vec::new();
        game.characters[0].busy_until = Tick::ZERO;
        game.apply(&Command { who: id_at(0), action }, Tick::new(at), &mut events);
        events
            .into_iter()
            .filter_map(|event| match event {
                Event::Character { who, outcome } if who == id_at(0) => Some(outcome),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn meat_is_eaten_to_mend_and_hides_tan_into_leather() {
        let mut game = Game::new(1, &["Ash"]);
        assert_eq!(act(&mut game, Action::Eat, 1), [Outcome::NothingToEat]);
        game.characters[0].stow(Resource::Meat, LURKER_MEAT);
        game.characters[0].hurt(40);
        let ate = act(&mut game, Action::Eat, 2);
        assert_eq!(ate[0], Outcome::Ate { health: 60 + MEAT_MENDS as u32 });
        assert_eq!(game.characters[0].carried(Resource::Meat), LURKER_MEAT - 1);
        game.characters[0].stow(Resource::Hide, LURKER_HIDES * 2);
        let tanned = act(&mut game, Action::Refine(Resource::Hide), 3);
        assert!(matches!(tanned[0], Outcome::Refined { .. }), "{tanned:?}");
        assert_eq!(game.characters[0].carried(Resource::Leather), 2);
    }

    #[test]
    fn boots_take_mud_in_their_stride_and_wear_with_every_way_walked() {
        let mut game = Game::new(1, &["Ash"]);
        game.zones[0].biome = Some(crate::biome::Biome::Wetlands);
        game.characters[0].bloodline = crate::bloodline::Bloodline::Tidal;
        let wild = game.map.places().find(|(_, data)| data.safety != crate::types::Safety::Haven).unwrap().0;
        game.occupancy.leave(game.characters[0].place, id_at(0));
        game.characters[0].place = wild;
        game.occupancy.enter(wild, id_at(0));
        assert!(game.biome_travel_percent(0, wild) > 100);
        game.characters[0].kit.push(Worn { gear: Gear::Boots, left: 2, tuned: false, glyph: false });
        assert_eq!(game.biome_travel_percent(0, wild), 100);
        let out = game.map.exits(wild)[0].label.clone();
        act(&mut game, Action::Go(out), 10);
        assert_eq!(game.characters[0].kit[0].left, 1);
    }
}
