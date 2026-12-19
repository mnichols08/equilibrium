//! One player at the controls: a session, a character, and lines of text
//! in and out.
//!
//! Every client that lets one person play (the terminal, the browser)
//! needs the same loop: read a line, act, let the action's time pass, say
//! what happened. It lives here so the clients only differ in how they
//! show it.
//!
//! The player can have company: bots that share the shoreline and act
//! whenever time passes.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use eq_clock::{Duration, Tick};
use eq_events::{replay_from, Events, OutOfOrder, Session};

use crate::bots::{Bots, Plan, Policy, Progress, Stance};
use crate::seat::{interpret, Request};
use crate::{narrate, Action, CharacterId, Command, Event, Game, Outcome};

/// What came back from one line of input.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reply {
    /// What to show the player, in order.
    pub lines: Vec<String>,
    /// Whether the player asked to stop.
    pub quit: bool,
}

/// The other founders of a founded world, each of a different temper.
/// Lands take the bloodlines in turn: the player's is Tidal, then Covenant,
/// Ash and Stone.
const FOUNDERS: [(&str, Stance); 3] = [("Bryn", Stance::Peaceful), ("Cole", Stance::Warlike), ("Dara", Stance::Aloof)];
/// The friends each bot founder invites into their land.
const FRIENDS: [&str; 3] = ["Edda", "Fenn", "Gale"];
/// Who arrives once every land is founded, and so begins unborn.
const STRANGERS: [&str; 4] = ["Ilse", "Joss", "Kell", "Lund"];

/// Names for the bots that keep a player company, in order.
const COMPANIONS: [&str; 8] = ["Ash", "Bryn", "Cole", "Dara", "Eli", "Fen", "Gil", "Hale"];

/// A single-player game in progress.
#[derive(Clone, Debug)]
pub struct Solo {
    seed: u64,
    company: usize,
    /// Which world this is.
    kind: Kind,
    session: Session<Game>,
    bots: Bots,
    /// The world and tick a loaded game was picked up from, which its log
    /// replays over. `None` for a game played from its start.
    origin: Option<Box<(Game, Tick)>>,
}

impl Solo {
    /// The player's character.
    pub const YOU: CharacterId = CharacterId::new(0);

    /// Starts a game with the shoreline to yourself. The same seed
    /// always plays out the same way.
    pub fn new(seed: u64) -> Self {
        Self::with_company(seed, 0)
    }

    /// Starts a game with `company` bots sharing the shoreline: mostly
    /// careful, with a greedy one among every four.
    pub fn with_company(seed: u64, company: usize) -> Self {
        let crew = Plan::company(company).into_iter().enumerate().map(|(index, plan)| (companion_id(index), plan));
        Self { seed, company, kind: Kind::Shoreline, session: Session::new(fresh_world(seed, company, Kind::Shoreline)), bots: Bots::new(crew), origin: None }
    }

    /// Starts a game alone in a territory made from `seed`: a haven and
    /// nine places to work, laid out differently for every seed.
    pub fn in_generated_territory(seed: u64) -> Self {
        Self { seed, company: 0, kind: Kind::Generated, session: Session::new(fresh_world(seed, 0, Kind::Generated)), bots: Bots::new([]), origin: None }
    }

    /// Starts a world of four founded lands with the player as the first
    /// founder, under `name`. Three bots found the others (one peaceful,
    /// one warlike, one aloof) and each invites a friend; four strangers
    /// arrive once every land is founded, and so begin unborn at the River
    /// of Souls. Every rule of the full game is in play: pacts and the
    /// world's balance, eras, bloodlines, houses, factions, the Behemoth.
    pub fn founded(seed: u64, name: &str) -> Self {
        let id = |index: usize| CharacterId::new(index as u64);
        let mut arrivals = alloc::vec![Command::join(id(0), name)];
        let mut crew = Vec::new();
        for (index, (founder, stance)) in FOUNDERS.into_iter().enumerate() {
            arrivals.push(Command::join(id(index + 1), founder));
            crew.push((id(index + 1), Plan::founder(stance)));
        }
        let first_friend = FOUNDERS.len() + 1;
        for (index, friend) in FRIENDS.into_iter().enumerate() {
            arrivals.push(Command::invite(id(index + 1), friend));
            arrivals.push(Command::join(id(first_friend + index), friend));
            // One greedy friend, to give the lands someone to mark.
            let plan = if index == FRIENDS.len() - 1 { Plan::roam(Policy::Greedy) } else { Plan::traveller() };
            crew.push((id(first_friend + index), plan));
        }
        for (index, stranger) in STRANGERS.into_iter().enumerate() {
            let who = id(first_friend + FRIENDS.len() + index);
            arrivals.push(Command::join(who, stranger));
            crew.push((who, Plan::roam(Policy::Careful).as_warden()));
        }
        let mut session = Session::new(fresh_world(seed, 0, Kind::Founded));
        for command in arrivals {
            session.submit(Tick::ZERO, command).expect("everyone arrives at the start");
        }
        Self { seed, company: 0, kind: Kind::Founded, session, bots: Bots::new(crew), origin: None }
    }

    /// The world as it stands.
    pub const fn game(&self) -> &Game {
        self.session.world()
    }

    /// The current tick.
    pub const fn now(&self) -> Tick {
        self.session.now()
    }

    /// How many commands have been logged.
    pub fn commands(&self) -> usize {
        self.session.log().len()
    }

    /// Describes where the player is.
    pub fn look(&self) -> String {
        narrate::place(self.game(), Self::YOU, self.now())
    }

    /// Handles one line of input.
    pub fn handle(&mut self, line: &str) -> Reply {
        let lines = match interpret(self.game(), Self::YOU, self.now(), line) {
            Request::Act(action) => self.act(action),
            Request::Wait(time) => self.wait(time),
            Request::Sleep(time) => self.sleep(time),
            Request::Say(lines) => lines,
            Request::Quit => return Reply { lines: Vec::new(), quit: true },
        };
        Reply { lines, quit: false }
    }

    /// Replays the command log from scratch and says whether it rebuilds
    /// exactly this world.
    pub fn replays_identically(&self) -> bool {
        let (start, at) = self.origin.as_deref().cloned().unwrap_or_else(|| (fresh_world(self.seed, self.company, self.kind), Tick::ZERO));
        let (rebuilt, _) = replay_from(start, at, self.session.log(), self.now());
        &rebuilt == self.game()
    }

    /// Has the player's character act, then lets the action's time pass.
    fn act(&mut self, action: Action) -> Vec<String> {
        let command = Command { who: Self::YOU, action };
        let events = in_order(self.session.submit(self.now(), command));
        let moved = events.iter().any(|stamped| {
            matches!(stamped.value, Event::Character { who: Self::YOU, outcome: Outcome::Moved { .. } })
        });
        let mut lines = self.tell(&events);
        lines.extend(self.pass_time_until(self.free_at()));
        let mut lines = fold_repeats(lines.into_iter());
        if moved {
            lines.push(self.look());
        }
        lines
    }

    /// Lets `time` pass with nothing asked of the player, and returns
    /// what they would notice. A client that keeps its own clock (a game
    /// engine drawing frames) calls this as real time goes by, so the
    /// world goes on between the player's actions.
    pub fn pass(&mut self, time: Duration) -> Vec<String> {
        let passed = self.pass_time_until(self.now() + time);
        fold_repeats(passed.into_iter())
    }

    fn wait(&mut self, time: Duration) -> Vec<String> {
        let passed = self.pass_time_until(self.now() + time);
        let mut lines = alloc::vec![String::from("Time passes.")];
        lines.extend(fold_repeats(passed.into_iter()));
        lines
    }

    /// Lies down, sleeps for `time` and wakes, unless something wakes the
    /// player first.
    fn sleep(&mut self, time: Duration) -> Vec<String> {
        let mut lines = self.act(Action::Rest);
        let lying_down = |solo: &Self| solo.game().character(Self::YOU).is_some_and(|you| you.is_lying_down());
        if !lying_down(self) {
            return lines;
        }
        let passed = self.pass_time_until(self.now() + time);
        lines.extend(fold_repeats(passed.into_iter()));
        // Whoever sleeps the long sleep through wakes as a spirit.
        let dormant = self.game().character(Self::YOU).is_some_and(crate::Character::is_dormant);
        if lying_down(self) || dormant {
            lines.extend(self.act(Action::Wake));
        }
        lines
    }

    /// When the player's character will be free to act again.
    fn free_at(&self) -> Tick {
        let busy_until = self.game().character(Self::YOU).map_or(self.now(), |you| you.busy_until());
        busy_until.max(self.now())
    }

    /// Runs the world to `target`, with the company acting as it goes,
    /// and returns what the player would notice along the way.
    ///
    /// Time passes a tick at a time and each tick is told as it
    /// happens. Told all at once at the end, someone who worked out of
    /// sight and then walked up would seem to have been seen working.
    fn pass_time_until(&mut self, target: Tick) -> Vec<String> {
        let mut lines = Vec::new();
        while self.now() < target {
            let next = self.now() + Duration::ticks(1);
            let events = in_order(self.bots.run(&mut self.session, next));
            lines.extend(self.tell(&events));
        }
        lines
    }

    /// What the player would notice among `events`, judged against the
    /// world as it stands.
    fn tell(&self, events: &Events<Game>) -> Vec<String> {
        events.iter().filter_map(|stamped| narrate::event(&stamped.value, self.game(), Self::YOU)).collect()
    }
}

/// Bumped only when a change to the game means older saves can no
/// longer be picked up: new state reads from older saves by its default.
#[cfg(feature = "serde")]
const SAVE_VERSION: u32 = 1;

/// A solo game as it stood when it was saved: what a client keeps
/// between visits. Read and write it with serde.
#[cfg(feature = "serde")]
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Saved {
    version: u32,
    seed: u64,
    company: usize,
    kind: Kind,
    /// The player's name, which a founded world starts from.
    name: String,
    now: Tick,
    world: Game,
    bots: Vec<Progress>,
}

#[cfg(feature = "serde")]
impl Solo {
    /// The game as it stands, to save.
    pub fn saved(&self) -> Saved {
        let name = self.game().character(Self::YOU).map_or_else(String::new, |you| String::from(you.name()));
        Saved {
            version: SAVE_VERSION,
            seed: self.seed,
            company: self.company,
            kind: self.kind,
            name,
            now: self.now(),
            world: self.game().clone(),
            bots: self.bots.progress(),
        }
    }

    /// Picks a saved game up where it was left, or `None` if it was saved
    /// by a game too different from this one to go on with.
    pub fn from_saved(saved: Saved) -> Option<Self> {
        if saved.version != SAVE_VERSION {
            return None;
        }
        // The same start gives the same bots with the same plans, which
        // the save then moves on to where each had got to.
        let mut solo = match saved.kind {
            Kind::Shoreline => Self::with_company(saved.seed, saved.company),
            Kind::Generated => Self::in_generated_territory(saved.seed),
            Kind::Founded => Self::founded(saved.seed, &saved.name),
        };
        if !solo.bots.resume(&saved.bots) {
            return None;
        }
        solo.origin = Some(Box::new((saved.world.clone(), saved.now)));
        solo.session = Session::resume(saved.world, saved.now);
        Some(solo)
    }
}

/// The id of the `index`th companion. The player is always first.
const fn companion_id(index: usize) -> CharacterId {
    CharacterId::new(index as u64 + 1)
}

/// Which world a solo game is played in.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// The hand-built Rocky Shoreline, with company.
    Shoreline,
    /// A territory made from the seed, alone.
    Generated,
    /// Four founded lands, the player's among them. Everyone arrives by
    /// the commands at the start of the log.
    Founded,
}

/// The world a game starts from: the player, then their company.
fn fresh_world(seed: u64, company: usize, kind: Kind) -> Game {
    if kind == Kind::Founded {
        return Game::new_world(seed, FOUNDERS.len() + 1, &[]);
    }
    let strangers: Vec<String> = (COMPANIONS.len()..company).map(|index| format!("Stranger {}", index + 1)).collect();
    let names: Vec<&str> = core::iter::once("You")
        .chain(COMPANIONS.into_iter().take(company))
        .chain(strangers.iter().map(String::as_str))
        .collect();
    if kind == Kind::Generated {
        Game::in_territory(seed, &names, crate::territory::generate(seed))
    } else {
        Game::new(seed, &names)
    }
}

/// Folds a run of identical lines into one, so a companion gathering
/// beside you for ten minutes reads as one line, not a hundred.
fn fold_repeats(lines: impl Iterator<Item = String>) -> Vec<String> {
    let mut runs: Vec<(String, usize)> = Vec::new();
    for line in lines {
        match runs.last_mut() {
            Some((last, count)) if *last == line => *count += 1,
            _ => runs.push((line, 1)),
        }
    }
    runs.into_iter().map(|(line, count)| if count == 1 { line } else { format!("{line} (x{count})") }).collect()
}

/// `Solo` only ever moves forward from its own clock, so an out-of-order
/// tick would be a bug here, not bad input.
fn in_order(result: Result<Events<Game>, OutOfOrder>) -> Events<Game> {
    result.expect("a solo game never submits a tick from the past")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Zone;

    #[test]
    fn a_founded_world_has_four_lands_with_the_player_founding_the_first() {
        let mut solo = Solo::founded(7, "Wren");
        let game = solo.game();
        let founded = game.zones().iter().filter(|zone| zone.founder.is_some()).count();
        assert_eq!(founded, 4);
        assert_eq!(game.zone_of(Solo::YOU).and_then(|zone| zone.founder), Some(Solo::YOU));
        let unborn = game.characters().filter(|(_, who)| who.forgotten().is_some_and(|forgotten| forgotten.unborn)).count();
        assert_eq!(unborn, STRANGERS.len(), "strangers arrive once every land is taken");
        solo.handle("call Saltmarch");
        solo.handle("wait 1h");
        assert_eq!(solo.game().zone_of(Solo::YOU).and_then(Zone::name), Some("Saltmarch"));
        assert!(solo.replays_identically());
    }

    #[test]
    fn each_founded_land_is_the_country_of_its_bloodline_and_holds_its_rare_ground() {
        use crate::biome::Biome;
        let solo = Solo::founded(7, "Wren");
        let game = solo.game();
        let lands: Vec<&Zone> = game.zones().iter().filter(|zone| zone.founder.is_some()).collect();
        let biomes: Vec<Option<Biome>> = lands.iter().map(|zone| zone.biome()).collect();
        assert_eq!(biomes, [Biome::Shoreline, Biome::Forest, Biome::Volcanic, Biome::Caverns].map(Some));
        for zone in lands {
            let biome = zone.biome().unwrap();
            assert_eq!(Biome::of(zone.bloodline()), biome);
            let rare = zone.place_ids().filter_map(|id| game.map().place(id)?.deposit).filter(|deposit| deposit.resource == biome.rare()).count();
            assert_eq!(rare, 2, "{biome:?}");
        }
        let nobodys = game.zones().iter().filter(|zone| zone.founder.is_none() && zone.biome().is_none()).count();
        assert_eq!(nobodys, 2, "the Meeting Ground and the River of Souls are nobody's country");
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_saved_game_goes_on_exactly_as_if_it_had_never_stopped() {
        for mut solo in [Solo::founded(7, "Wren"), Solo::with_company(4, 3), Solo::in_generated_territory(5)] {
            solo.handle("wait 20m");
            let json = serde_json::to_string(&solo.saved()).unwrap();
            let mut loaded = Solo::from_saved(serde_json::from_str(&json).unwrap()).expect("a fresh save loads");
            assert_eq!((loaded.now(), loaded.game()), (solo.now(), solo.game()));

            for line in ["look", "wait 30m", "gather", "wait 1h"] {
                assert_eq!(loaded.handle(line), solo.handle(line), "{line}");
            }
            assert_eq!((loaded.now(), loaded.game()), (solo.now(), solo.game()));
            assert!(loaded.replays_identically(), "a loaded game replays from where it was picked up");
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_save_from_another_version_or_cast_is_refused() {
        let solo = Solo::with_company(4, 3);
        let mut saved = serde_json::to_value(solo.saved()).unwrap();
        saved["version"] = 0.into();
        assert!(Solo::from_saved(serde_json::from_value(saved.clone()).unwrap()).is_none());
        saved["version"] = SAVE_VERSION.into();
        saved["company"] = 2.into();
        assert!(Solo::from_saved(serde_json::from_value(saved).unwrap()).is_none(), "the bots must be the ones saved");
    }

    #[test]
    fn time_passed_by_a_client_clock_is_the_same_as_waiting() {
        let mut ticking = Solo::with_company(4, 3);
        let mut waiting = ticking.clone();
        for _ in 0..600 {
            ticking.pass(Duration::ticks(1));
        }
        waiting.handle("wait 10m");
        assert_eq!((ticking.now(), ticking.game()), (waiting.now(), waiting.game()));
        assert!(ticking.replays_identically());
    }

    fn play(lines: &[&str]) -> (Solo, Vec<String>) {
        let mut solo = Solo::new(1);
        let said = lines.iter().flat_map(|line| solo.handle(line).lines).collect();
        (solo, said)
    }

    #[test]
    fn repeats_are_folded_and_order_is_kept() {
        let lines = ["a", "b", "b", "b", "a", "a"].map(String::from).into_iter();
        assert_eq!(fold_repeats(lines), ["a", "b (x3)", "a (x2)"]);
        assert!(fold_repeats(core::iter::empty()).is_empty());
    }

    /// Plays until Bryn, the greedy one, is marked, then walks the player
    /// to wherever Bryn is standing. Gives up after a while.
    fn find_bryn_marked(solo: &mut Solo) -> bool {
        const BRYN: CharacterId = CharacterId::new(2);
        for _ in 0..600 {
            let bryn = solo.game().character(BRYN).unwrap();
            let you = solo.game().character(Solo::YOU).unwrap();
            if bryn.standing() == crate::Standing::Marked && bryn.place() == you.place() {
                return solo.game().can_attack(Solo::YOU, BRYN).is_ok();
            }
            // Follow the same circuit the bots walk; sooner or later you meet.
            let step = solo.commands() % crate::content::CIRCUIT.len();
            solo.handle(crate::content::CIRCUIT[step].exit);
            solo.handle("wait 20");
        }
        false
    }

    #[test]
    fn you_can_challenge_a_marked_companion_by_name_and_take_what_they_drop() {
        let mut solo = Solo::with_company(1, 3);
        assert_eq!(solo.handle("attack bryn").lines, ["Nobody can be harmed here."]);
        assert_eq!(solo.handle("attack nobody").lines, ["There is nobody called \"nobody\" here."]);

        assert!(find_bryn_marked(&mut solo), "never caught Bryn marked in the open");
        let mut said = Vec::new();
        for _ in 0..12 {
            said.extend(solo.handle("ATTACK Bryn").lines);
            if said.iter().any(|line| line.starts_with("Bryn dies.")) {
                break;
            }
        }
        assert!(said.iter().any(|line| line.starts_with("You strike Bryn for ")), "{said:?}");
        assert!(said.iter().any(|line| line.starts_with("Bryn strikes you for ")), "{said:?}");
        assert!(said.iter().any(|line| line.starts_with("Bryn dies.")), "{said:?}");
        assert!(solo.look().contains("Bryn's body lies here."));
        assert!(!solo.look().contains("Also here: Bryn"), "the living do not see spirits");
        assert!(solo.look().contains("relic lies here, Bryn's: "), "{}", solo.look());

        let took = solo.handle("take").lines;
        assert!(took[0].starts_with("You take "), "{took:?}");
        assert!(solo.replays_identically());
    }

    #[test]
    fn sleeping_is_one_line_in_and_a_rested_waking_out() {
        let mut solo = Solo::new(1);
        solo.handle("wait 10h");
        let rested = |solo: &Solo| solo.game().character(Solo::YOU).unwrap().rested();
        assert!(rested(&solo) < 40);

        let said = solo.handle("sleep").lines;
        assert_eq!(said, ["You settle down to sleep.", "You wake after 8 hours, well rested."]);
        assert_eq!(rested(&solo), 100);
        assert_eq!(solo.now(), Tick::new(10 * 3_600 + 30 + 8 * 3_600));
        assert!(solo.handle("stats").lines[0].contains("Rested       100"));
        assert!(solo.replays_identically());
    }

    #[test]
    fn sleeping_in_the_wilds_beside_a_greedy_companion_costs_you_your_pack() {
        let mut solo = Solo::with_company(1, 3);
        solo.handle("north");
        solo.handle("gather");
        let said = solo.handle("sleep 6h").lines;
        assert!(said.iter().any(|line| line.contains("Your pack is lighter")), "{said:?}");
        assert_eq!(solo.game().character(Solo::YOU).unwrap().carried_total(), 0);
    }

    #[test]
    fn sleeping_three_weeks_wakes_you_a_forgotten_spirit_who_can_find_the_way_back() {
        let mut solo = Solo::new(1);
        let lines = solo.handle("sleep 21d").lines.join("\n");
        assert!(lines.contains("You slept too long."), "{lines}");
        assert!(lines.contains("You stir, a spirit without a body. You have 10 hours awake"), "{lines}");
        assert!(solo.look().contains("You are forgotten: 0 of 3 memories found"));

        assert!(solo.handle("seek").lines[0].contains("nothing of you to find here"));
        for way in ["north", "north", "east"] {
            solo.handle(way);
            if way == "east" {
                // Back through camp to the beach.
                solo.handle("south");
                solo.handle("south");
                solo.handle("east");
            }
            let found = solo.handle("seek").lines.join("\n");
            assert!(found.contains("memories"), "{found}");
        }
        let you = solo.game().character(Solo::YOU).unwrap();
        assert!(!you.is_spirit());
        assert_eq!(you.life(), 2);
        assert!(solo.replays_identically());
    }

    #[test]
    fn what_happens_out_of_sight_stays_untold_even_if_they_walk_up_afterwards() {
        // Ash works the ledge and comes back to camp while the player waits there.
        let mut solo = Solo::with_company(1, 1);
        let lines = solo.handle("wait 30m").lines;
        assert!(lines.iter().any(|line| line.starts_with("Ash arrives from ")), "{lines:?}");
        assert!(!lines.iter().any(|line| line.contains("gathers")), "the player never left camp: {lines:?}");
    }

    #[test]
    fn a_generated_territory_can_be_walked_end_to_end_worked_and_replayed() {
        for seed in [1, 2, 3] {
            let mut solo = Solo::in_generated_territory(seed);
            let map = solo.game().map().clone();
            let anchor = solo.game().anchor();
            // Walk to every place by the shortest way, waiting out the tide, and work what is there.
            let targets: Vec<eq_world_graph::PlaceId> = map.places().map(|(id, _)| id).filter(|&id| id != anchor).collect();
            let mut hauls = 0;
            for target in targets {
                for _ in 0..200 {
                    let here = solo.game().character(Solo::YOU).unwrap().place();
                    if here == target || solo.game().character(Solo::YOU).unwrap().is_spirit() {
                        break;
                    }
                    let way = map.first_step(here, target, |_| true).unwrap().label.clone();
                    if solo.handle(&way).lines.iter().any(|line| line.contains("flooded") || line.contains("tide")) {
                        solo.handle("wait 1m");
                    }
                }
                if solo.game().character(Solo::YOU).unwrap().is_spirit() {
                    break;
                }
                hauls += usize::from(solo.handle("gather").lines.iter().any(|line| line.starts_with("You gather ")));
            }
            assert!(hauls >= 5, "seed {seed}: only {hauls} places could be worked");
            assert!(solo.replays_identically(), "seed {seed}");
        }
    }

    #[test]
    fn sleeping_at_camp_is_safe() {
        let mut solo = Solo::with_company(1, 3);
        solo.handle("north");
        solo.handle("gather");
        solo.handle("south");
        let carried = solo.game().character(Solo::YOU).unwrap().carried_total();
        solo.handle("sleep 6h");
        assert_eq!(solo.game().character(Solo::YOU).unwrap().carried_total(), carried);
    }

    #[test]
    fn company_shares_the_shoreline_and_acts_while_you_wait() {
        let mut solo = Solo::with_company(1, 3);
        assert_eq!(solo.game().population(), 4);
        assert!(solo.look().contains("Also here: Ash, Bryn, Cole."));

        let said = solo.handle("wait 10m").lines;
        assert!(said.iter().any(|line| line.contains("leaves for")), "{said:?}");
        assert!(!solo.look().contains("Also here: Ash, Bryn, Cole."));
        assert!(solo.commands() > 10, "the company should have been busy");
        let carried: u64 = solo.game().characters().skip(1).map(|(_, bot)| bot.carried_total()).sum();
        assert!(carried > 0);
    }

    #[test]
    fn a_game_with_company_replays_identically() {
        let mut solo = Solo::with_company(5, 4);
        for line in ["east", "gather", "wait 20m", "east", "gather", "wait 1h"] {
            solo.handle(line);
        }
        assert!(solo.replays_identically());
    }

    #[test]
    fn more_company_than_names_still_gets_named() {
        let solo = Solo::with_company(1, 10);
        let names: Vec<&str> = solo.game().characters().map(|(_, character)| character.name()).collect();
        assert_eq!(names[..3], ["You", "Ash", "Bryn"]);
        assert_eq!(names[9..], ["Stranger 9", "Stranger 10"]);
    }

    #[test]
    fn walking_describes_the_new_place() {
        let (_, said) = play(&["north"]);
        assert_eq!(said[0], "You make your way to Ore Ledge.");
        assert!(said[1].starts_with("Ore Ledge [wilderness]"));
    }

    #[test]
    fn actions_take_time() {
        let mut solo = Solo::new(1);
        solo.handle("north");
        assert_eq!(solo.now(), Tick::new(30));
        solo.handle("gather");
        assert_eq!(solo.now(), Tick::new(35));
        solo.handle("wait 10m");
        assert_eq!(solo.now(), Tick::new(635));
    }

    #[test]
    fn views_do_not_enter_the_log_or_take_time() {
        let mut solo = Solo::new(1);
        for line in ["look", "stats", "pack", "inspect", "help", "nonsense", ""] {
            assert!(!solo.handle(line).quit);
        }
        assert_eq!((solo.commands(), solo.now()), (0, Tick::ZERO));
    }

    #[test]
    fn quit_is_reported_and_changes_nothing() {
        let mut solo = Solo::new(1);
        assert_eq!(solo.handle("quit"), Reply { lines: Vec::new(), quit: true });
        assert_eq!(solo.commands(), 0);
    }

    #[test]
    fn a_played_game_replays_identically() {
        let mut solo = Solo::new(7);
        for line in ["north", "gather", "gather", "south", "east", "cave", "gather", "wait 15m", "out", "gather"] {
            solo.handle(line);
        }
        assert!(solo.replays_identically());
        assert_eq!(solo.commands(), 9);
    }
}
