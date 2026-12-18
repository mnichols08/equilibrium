//! Subterranean bypass tunnels (design doc 12's open question, answered
//! for the caverns).
//!
//! In a cavern land, standing beside a way that leads into a lair,
//! `tunnel <way>` digs through the rock past the lair, and past any lair
//! beyond it (up to [`TUNNEL_REACH`] of them), to the first open ground:
//! round a lurker's den and the pass behind it, out to the Meeting Ground. It takes [`TUNNEL_COST`] for shoring and [`TUNNEL_TIME`], and
//! needs [`TUNNEL_MINING`] in Mining (the Stone line know the rock and need
//! none). The tunnel stays, for everyone, as the way `tunnel` each side.
//!
//! - **Reward.** A lair need no longer bar the way: the weak can reach the
//!   world without a guard.
//! - **Consequence.** The tunnel is open to everyone, both ways: whoever
//!   digs one opens their land to every raider in the world. And digging
//!   shakes the roof: an outsider
//!   takes [`TUNNEL_HARM`] (eased by Vigor, never the last of their
//!   health), and a place holds one tunnel only.

use alloc::vec::Vec;

use eq_clock::Tick;
use eq_world_graph::{Passage, PlaceId};

use super::Game;
use crate::biome::Biome;
use crate::bloodline::Bloodline;
use crate::content::{TUNNEL_COST, TUNNEL_HARM, TUNNEL_MINING, TUNNEL_REACH, TUNNEL_TIME};
use crate::event::{Outcome, TunnelRefusal};
use crate::types::SkillKind;

/// What a tunnel is called from either end.
pub const TUNNEL: &str = "tunnel";

impl Game {
    /// Where a tunnel dug from `here` through the way `label` would come
    /// out, or why there is none.
    fn tunnel_end(&self, here: PlaceId, label: &str) -> Result<PlaceId, TunnelRefusal> {
        if self.biome_at(here) != Some(Biome::Caverns) {
            return Err(TunnelRefusal::NotUnderground);
        }
        if self.map.exit(here, TUNNEL).is_some() {
            return Err(TunnelRefusal::AlreadyTunnelled);
        }
        let exit = self.map.exit(here, label).ok_or(TunnelRefusal::NoSuchWay)?;
        let lair = exit.to;
        if self.map.place(lair).is_none_or(|place| place.lair.is_none()) {
            return Err(TunnelRefusal::NoLair);
        }
        // Follow the lairs, one into the next, to the first open ground.
        let is_lair = |place: PlaceId| self.map.place(place).is_some_and(|data| data.lair.is_some());
        let (mut behind, mut at) = (here, lair);
        for _ in 0..TUNNEL_REACH {
            let Some(next) = self.map.exits(at).iter().map(|out| out.to).find(|&to| to != behind && to != here) else { break };
            if !is_lair(next) {
                return if self.map.exit(next, TUNNEL).is_none() { Ok(next) } else { Err(TunnelRefusal::NoWayBeyond) };
            }
            (behind, at) = (at, next);
        }
        Err(TunnelRefusal::NoWayBeyond)
    }

    /// The character at `index` digs a tunnel around the lair through `label`.
    pub(super) fn tunnel(&mut self, index: usize, label: &str, now: Tick, outcomes: &mut Vec<Outcome>) {
        let here = self.characters[index].place();
        let character = &self.characters[index];
        let stone = character.bloodline() == Bloodline::Stone;
        let checked = self.tunnel_end(here, label).and_then(|end| {
            if character.is_spirit() {
                Err(TunnelRefusal::NoBody)
            } else if !stone && character.skill(SkillKind::Mining).level() < TUNNEL_MINING {
                Err(TunnelRefusal::Unskilled)
            } else if TUNNEL_COST.iter().any(|&(resource, needs)| character.carried(resource) < needs) {
                Err(TunnelRefusal::TooLittle)
            } else {
                Ok(end)
            }
        });
        let end = match checked {
            Ok(end) => end,
            Err(why) => return outcomes.push(Outcome::CannotTunnel { why }),
        };
        let character = &mut self.characters[index];
        for &(resource, needs) in TUNNEL_COST {
            character.spend(resource, needs);
        }
        character.busy_until = now + TUNNEL_TIME;
        let harm = if stone { 0 } else { character.poison_harm(TUNNEL_HARM).min(character.health().saturating_sub(1)) };
        character.mend(-i64::from(harm));
        // Both places are on the map: the connection cannot fail.
        let _ = self.map.connect_both(here, TUNNEL, end, TUNNEL, Passage::Open);
        outcomes.push(Outcome::Tunnelled { to: end, harm });
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use eq_clock::Tick;
    use eq_events::World;

    use super::TUNNEL;
    use crate::biome::Biome;
    use crate::command::{Action, Command};
    use crate::content::{TUNNEL_COST, TUNNEL_HARM, TUNNEL_MINING};
    use crate::event::{Event, Outcome, TunnelRefusal};
    use crate::game::{id_at, Game};
    use crate::types::SkillKind;
    use crate::Solo;

    fn dig(game: &mut Game, label: &str, at: u64) -> Option<Outcome> {
        let mut events = Vec::new();
        game.apply(&Command { who: id_at(0), action: Action::Tunnel(label.into()) }, Tick::new(at), &mut events);
        events.into_iter().find_map(|event| match event {
            Event::Character { who, outcome } if who == id_at(0) => Some(outcome),
            _ => None,
        })
    }

    #[test]
    fn a_skilled_digger_tunnels_round_a_lair_underground_and_pays_for_it() {
        let mut game = Solo::founded(7, "Wren").game().clone();
        // A place beside a lair, in a land made cavern.
        let (here, label, zone) = game
            .map
            .all_exits()
            .find_map(|(from, exit)| {
                let lair = game.map.place(exit.to)?.lair.is_some();
                let zone = game.zone_index(from);
                let beyond = game.map.exits(exit.to).iter().any(|out| out.to != from);
                let lair = lair && beyond;
                (lair && game.map.place(from)?.lair.is_none() && game.zone_index(exit.to) == zone && game.zones[zone].founder.is_some())
                    .then(|| (from, exit.label.clone(), zone))
            })
            .expect("a lair beside open ground");
        game.zones[zone].biome = Some(Biome::Forest);
        game.occupancy.leave(game.characters[0].place, id_at(0));
        game.characters[0].place = here;
        game.occupancy.enter(here, id_at(0));
        game.characters[0].busy_until = Tick::ZERO;
        assert_eq!(dig(&mut game, &label, 1), Some(Outcome::CannotTunnel { why: TunnelRefusal::NotUnderground }));
        game.zones[zone].biome = Some(Biome::Caverns);
        if game.characters[0].bloodline() == crate::bloodline::Bloodline::Stone {
            game.characters[0].bloodline = crate::bloodline::Bloodline::Tidal;
        }
        assert_eq!(dig(&mut game, &label, 2), Some(Outcome::CannotTunnel { why: TunnelRefusal::Unskilled }));
        game.characters[0].improve(SkillKind::Mining, TUNNEL_MINING);
        assert_eq!(dig(&mut game, &label, 3), Some(Outcome::CannotTunnel { why: TunnelRefusal::TooLittle }));
        for &(resource, needs) in TUNNEL_COST {
            game.characters[0].stow(resource, needs);
        }
        let Some(Outcome::Tunnelled { to, harm }) = dig(&mut game, &label, 4) else { panic!("dug") };
        assert_eq!(harm, TUNNEL_HARM);
        assert!(game.map.place(to).is_some_and(|place| place.lair.is_none()), "out past every lair");
        assert_eq!(game.map.exit(here, TUNNEL).map(|exit| exit.to), Some(to));
        assert_eq!(game.map.exit(to, TUNNEL).map(|exit| exit.to), Some(here), "both ways");
        game.characters[0].busy_until = Tick::ZERO;
        assert_eq!(dig(&mut game, &label, 1_000), Some(Outcome::CannotTunnel { why: TunnelRefusal::AlreadyTunnelled }));
    }
}
