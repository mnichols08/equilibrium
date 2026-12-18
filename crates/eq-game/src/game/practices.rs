//! The bloodlines' mystical practices (design doc 3.1–3.6).
//!
//! Each bloodline has one practice, worked with `practice`. It costs
//! `PRACTICE_COST` ectoplasm (the essence a leyline gives the living) and
//! cannot be worked again for `PRACTICE_REST`:
//!
//! | Bloodline | Practice | Reward | Consequence |
//! | --- | --- | --- | --- |
//! | Tidal | Fluid Conduit | You and your kin and allies here: wounds close, taint eases by `CONDUIT_CLEANSES` | The cost |
//! | Covenant | Forge-Bound Will | A marker of your faction being broken here holds out `FORGE_HOLDS` longer | The cost |
//! | Ash | Pyre-Weaving | A body here burns: the land's corruption eases by `PYRE_LIFTS` and the ground here is mended | Its spirit can never return to it; burning someone's body who was not marked taints you |
//! | Stone | Geo-Resonance | The deposit here: a hidden vein brings it back up to half full | The cost |
//! | Lunar | Mirror Manipulation | For `MIRROR_LASTS`, the next blow struck at you lands on whoever struck it | The cost |
//! | Nomadic | Path-Tracing | You and your kin and allies here travel twice as fast for `TRACE_LASTS` | The cost |
//!
//! A practice with nothing to work on is refused and costs nothing.

use alloc::vec::Vec;

use eq_clock::Tick;

use super::{id_at, Game};
use crate::bloodline::{Bloodline, PracticeRefusal};
use crate::content::{
    BREAK_TIME, CONDUIT_CLEANSES, FORGE_HOLDS, MIRROR_LASTS, PYRE_LIFTS, PYRE_TAINT, TRACE_LASTS,
};
use crate::event::Outcome;
use crate::pact::Pact;
use crate::types::Standing;

impl Game {
    /// The people living here who are the character at `index`'s own: of
    /// their land, or of a land allied with it. Themselves first.
    fn kin_here(&self, index: usize) -> Vec<usize> {
        let me = &self.characters[index];
        let home = me.home();
        let mut kin = alloc::vec![index];
        for &other in self.occupants(me.place()) {
            let Some(at) = self.index_of(other) else { continue };
            let theirs = self.characters[at].home();
            let own = self.zone_index(theirs) == self.zone_index(home) || self.pact(home, theirs) == Some(Pact::Alliance);
            if at != index && own && !self.characters[at].is_spirit() {
                kin.push(at);
            }
        }
        kin
    }

    /// The character at `index` works their bloodline's practice.
    pub(super) fn practice(&mut self, index: usize, now: Tick, outcomes: &mut Vec<Outcome>) {
        let character = &self.characters[index];
        let refusal = if character.is_spirit() {
            Some(PracticeRefusal::Spirit)
        } else if let Some(at) = character.practiced_at.filter(|&at| now.get() < at.get() + self.practice_rest(index)) {
            Some(PracticeRefusal::Resting(Tick::new(at.get() + self.practice_rest(index))))
        } else if !self.has_essence_for_practice(index) {
            Some(PracticeRefusal::NoEssence)
        } else {
            None
        };
        if let Some(why) = refusal {
            return outcomes.push(Outcome::CannotPractice { why });
        }
        let blood = character.bloodline();
        let touched = match blood {
            Bloodline::Tidal => self.fluid_conduit(index, outcomes),
            Bloodline::Covenant => self.forge_bound_will(index),
            Bloodline::Ash => self.pyre_weaving(index, now, outcomes),
            Bloodline::Stone => self.geo_resonance(index),
            Bloodline::Lunar => {
                self.mirrors.retain(|&(who, until)| who != id_at(index) && now < until);
                self.mirrors.push((id_at(index), now + MIRROR_LASTS));
                1
            }
            Bloodline::Nomadic => {
                let kin = self.kin_here(index);
                for &at in &kin {
                    self.traced.retain(|&(who, until)| who != id_at(at) && now < until);
                    self.traced.push((id_at(at), now + TRACE_LASTS));
                }
                kin.len() as u32
            }
        };
        if touched == 0 {
            return outcomes.push(Outcome::CannotPractice { why: PracticeRefusal::NothingHere });
        }
        let cost = self.practice_cost(index);
        let character = &mut self.characters[index];
        character.spend_essence(cost);
        character.drill(crate::types::SkillKind::EssenceManipulation, outcomes);
        character.practiced_at = Some(now);
        let here = character.place();
        outcomes.push(Outcome::Practiced { blood, touched });
        self.kindle(here);
    }

    fn fluid_conduit(&mut self, index: usize, outcomes: &mut Vec<Outcome>) -> u32 {
        let kin = self.kin_here(index);
        for &at in &kin {
            let character = &mut self.characters[at];
            character.wound = None;
            if let Some(changed) = character.shift_taint(-CONDUIT_CLEANSES) {
                if at == index {
                    outcomes.push(changed);
                }
            }
        }
        kin.len() as u32
    }

    fn forge_bound_will(&mut self, index: usize) -> u32 {
        let who = id_at(index);
        let here = self.characters[index].place();
        let Some(id) = self.factions.of(who).filter(|faction| faction.is_formed()).map(|faction| faction.id) else { return 0 };
        let Some(faction) = self.factions.get_mut(id) else { return 0 };
        let Some(claim) = faction.claims.iter_mut().find(|claim| claim.place == here && claim.breaking.is_some()) else { return 0 };
        if let Some((breaker, done_at)) = claim.breaking {
            let holds = eq_clock::Duration::ticks(FORGE_HOLDS.as_ticks().min(BREAK_TIME.as_ticks()));
            claim.breaking = Some((breaker, done_at + holds));
        }
        1
    }

    fn pyre_weaving(&mut self, index: usize, now: Tick, outcomes: &mut Vec<Outcome>) -> u32 {
        let here = self.characters[index].place();
        let Some((owner, _)) = self.bodies_at(here).next() else { return 0 };
        let Some(at) = self.index_of(owner) else { return 0 };
        let blameless = self.characters[at].standing() != Standing::Marked && !self.characters[at].is_outlaw();
        if let Some(death) = self.characters[at].death_mut() {
            death.lost_at = now;
        }
        let zone = self.zone_index(here);
        self.zones[zone].mourn(-PYRE_LIFTS);
        if let Some(deposit) = self.map.place_mut(here).and_then(|data| data.deposit.as_mut()) {
            deposit.node.mend(50);
        }
        if blameless && owner != id_at(index) {
            outcomes.extend(self.characters[index].shift_taint(PYRE_TAINT));
        }
        1
    }

    fn geo_resonance(&mut self, index: usize) -> u32 {
        let here = self.characters[index].place();
        let Some(deposit) = self.map.place_mut(here).and_then(|data| data.deposit.as_mut()) else { return 0 };
        if deposit.node.stock() * 2 >= deposit.node.capacity() {
            return 0;
        }
        deposit.node.mend(0);
        1
    }

    /// If the character at `struck` holds a mirror, it takes the blow:
    /// the mirror breaks and the blow is turned back. Returns whether it was.
    pub(super) fn mirror_turns(&mut self, struck: usize, now: Tick) -> bool {
        let who = id_at(struck);
        let held = self.mirrors.iter().position(|&(holder, until)| holder == who && now < until);
        if let Some(slot) = held {
            self.mirrors.remove(slot);
        }
        held.is_some()
    }

    /// Whether the character at `index` is following a traced path.
    pub(super) fn on_traced_path(&self, index: usize, now: Tick) -> bool {
        self.traced.iter().any(|&(who, until)| who == id_at(index) && now < until)
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;
    use eq_events::World;

    use crate::bloodline::{Bloodline, PracticeRefusal};
    use crate::command::{Action, Command};
    use crate::content::{PRACTICE_COST, PRACTICE_REST};
    use crate::event::{Event, Outcome};
    use crate::game::{id_at, Game};
    use crate::types::Safety;

    fn practise(game: &mut Game, who: usize, at: u64) -> Option<Outcome> {
        let mut events = Vec::new();
        game.characters[who].busy_until = Tick::ZERO;
        game.apply(&Command { who: id_at(who), action: Action::Practice }, Tick::new(at), &mut events);
        events.into_iter().find_map(|event| match event {
            Event::Character { who: actor, outcome } if actor == id_at(who) => Some(outcome),
            _ => None,
        })
    }

    fn world(blood: Bloodline) -> Game {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        game.characters[0].bloodline = blood;
        game.characters[0].essence = PRACTICE_COST * 3;
        game.characters[0].strengthen(crate::types::Attribute::Attunement, 100);
        game
    }

    #[test]
    fn a_practice_costs_essence_and_rests_and_nothing_to_work_costs_nothing() {
        let mut game = Game::new(1, &["Ash"]);
        game.characters[0].bloodline = Bloodline::Lunar;
        game.characters[0].essence = PRACTICE_COST - 1;
        assert_eq!(practise(&mut game, 0, 1), Some(Outcome::CannotPractice { why: PracticeRefusal::NoEssence }));
        let mut game = world(Bloodline::Stone);
        assert_eq!(practise(&mut game, 0, 1), Some(Outcome::CannotPractice { why: PracticeRefusal::NothingHere }));
        assert_eq!(game.characters[0].essence(), PRACTICE_COST * 3);
        let mut game = world(Bloodline::Lunar);
        assert_eq!(practise(&mut game, 0, 1), Some(Outcome::Practiced { blood: Bloodline::Lunar, touched: 1 }));
        assert_eq!(game.characters[0].essence(), PRACTICE_COST * 2);
        let again = Tick::new(1) + PRACTICE_REST;
        assert_eq!(practise(&mut game, 0, 2), Some(Outcome::CannotPractice { why: PracticeRefusal::Resting(again) }));
    }

    #[test]
    fn a_lunar_mirror_turns_the_next_blow_back_on_the_striker() {
        let mut game = world(Bloodline::Lunar);
        practise(&mut game, 0, 1);
        let (ash, bryn) = (game.characters[0].health(), game.characters[1].health());
        let mut events = Vec::new();
        let (damage, _) = game.strike(1, 0, Tick::new(2), &mut events);
        assert_eq!(damage, 0);
        assert_eq!(game.characters[0].health(), ash);
        assert!(game.characters[1].health() < bryn, "Bryn took her own blow");
        // Only once.
        let (damage, _) = game.strike(1, 0, Tick::new(3), &mut events);
        assert!(damage > 0);
    }

    #[test]
    fn geo_resonance_finds_a_vein_in_a_worked_out_deposit() {
        let mut game = world(Bloodline::Stone);
        let place = game.map.places().find(|(_, data)| data.deposit.is_some() && data.safety != Safety::Haven).unwrap().0;
        game.occupancy.leave(game.characters[0].place, id_at(0));
        game.characters[0].place = place;
        game.occupancy.enter(place, id_at(0));
        game.map.place_mut(place).unwrap().deposit.as_mut().unwrap().node.harvest(1_000);
        assert!(matches!(practise(&mut game, 0, 1), Some(Outcome::Practiced { .. })));
        let node = game.map.place(place).unwrap().deposit.unwrap().node;
        assert_eq!(node.stock(), node.capacity() / 2);
    }

    #[test]
    fn fluid_conduit_eases_the_taint_of_kin_and_path_tracing_speeds_them() {
        let mut game = world(Bloodline::Tidal);
        game.characters[1].shift_taint(40);
        practise(&mut game, 0, 1);
        assert_eq!(game.characters[1].taint(), 40 - crate::content::CONDUIT_CLEANSES as u32);
        let mut game = world(Bloodline::Nomadic);
        practise(&mut game, 0, 1);
        assert!(game.on_traced_path(0, Tick::new(2)) && game.on_traced_path(1, Tick::new(2)));
    }
}
