//! What someone could do right now, as lines they could type.
//!
//! A client with buttons needs to know which commands are worth offering
//! without knowing the rules. [`choices`] works it out here: it writes the
//! lines a player might type where they stand, reads each one exactly as
//! typed input is read, and keeps it only if the world would allow it
//! (tried on a copy, [`Game::allows`]). So a button is always something the
//! player could have typed, and never something the world would refuse.
//!
//! Commands that need words from the player (a name, a trade, a price) come
//! back as prompts: [`Choice::ask`] says what to ask, and [`Choice::line`]
//! is an example to edit before it is sent.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use eq_clock::Tick;

use crate::seat::{interpret, Request};
use crate::{Action, CharacterId, Command, Game, Resource};

/// Something the player could do now.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Choice {
    /// What a button would say.
    pub label: String,
    /// What to send, as if typed. For a prompt, an example to edit.
    pub line: String,
    /// For a prompt, what to ask the player for.
    pub ask: Option<&'static str>,
    /// What kind of thing it is, so a client can lay choices out.
    pub group: Group,
}

/// The kinds of choice, in the order a client might show them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(rename_all = "lowercase"))]
pub enum Group {
    /// Working the land: gathering, rites, picking things up.
    Work,
    /// Dealing with someone or something here.
    People,
    /// The afterlife.
    Spirit,
    /// A founder's business: naming, the house, pacts.
    Land,
    /// The board: contracts, bounties, escorts.
    Trade,
    /// Factions: charters, oaths, the vault, markers.
    Faction,
    /// Resting.
    Rest,
    /// Looking, which costs no time.
    View,
}

/// Everything `who` could do at `now`, grouped and in a steady order.
pub fn choices(game: &Game, who: CharacterId, now: Tick) -> Vec<Choice> {
    let Some(character) = game.character(who) else { return Vec::new() };
    let here = character.place();
    let mut offered = Vec::new();
    let mut offer = |group: Group, label: String, line: String| {
        if allowed(game, who, now, &line) {
            offered.push(Choice { label, line, ask: None, group });
        }
    };

    for (line, label, group) in SIMPLE {
        offer(*group, (*label).to_owned(), (*line).to_owned());
    }

    // Whoever else is here, as the player can see them.
    let others: Vec<(CharacterId, String)> = game
        .characters()
        .filter(|(id, other)| *id != who && other.place() == here && game.can_see(who, *id))
        .map(|(id, other)| (id, word(other.name())))
        .collect();
    for (id, name) in &others {
        for (verb, label, group) in ON_SOMEONE {
            // A blow at someone who is not fair game earns infamy: say so.
            let warning = if *verb == "attack" && !game.is_fair_game(who, *id) { " (earns infamy)" } else { "" };
            offer(*group, format!("{label} {}{warning}", title(name)), format!("{verb} {name}"));
        }
    }
    for (_, body) in game.bodies_at(here) {
        offer(Group::People, format!("Bury {}", body.name()), format!("bury {}", word(body.name())));
    }
    let mut kinds: Vec<&str> = game.creatures_at(here).map(|creature| creature.being.kind.word()).collect();
    kinds.dedup();
    for kind in kinds {
        offer(Group::People, format!("Attack the {kind}"), format!("attack {kind}"));
    }
    // A forgotten spirit can be named at the shrine from anywhere.
    for (_, forgotten) in game.characters().filter(|(id, other)| *id != who && other.forgotten().is_some()) {
        offer(Group::Spirit, format!("Name {}", forgotten.name()), format!("name {}", word(forgotten.name())));
    }

    // Other lands, by name, for a founder on the Meeting Ground.
    for land in other_lands(game, who) {
        for (verb, label) in [("ally", "Ally with"), ("truce", "Truce with"), ("war", "War on")] {
            offer(Group::Land, format!("{label} {land}"), format!("{verb} {land}"));
        }
    }

    for faction in game.factions().all() {
        offer(Group::Faction, format!("Sign {}", faction.name), format!("sign {}", faction.name));
    }
    for contract in game.board().contracts() {
        let (id, give, want) = (contract.id.get(), contract.give, contract.want);
        offer(
            Group::Trade,
            format!("Accept #{id}: {} {} for {} {}", give.amount, give.resource.name(), want.amount, want.resource.name()),
            format!("accept {id}"),
        );
        offer(Group::Trade, format!("Withdraw #{id}"), format!("withdraw {id}"));
    }
    for order in game.orders() {
        let (id, want, pay) = (order.id.get(), order.want, order.pay);
        offer(
            Group::Trade,
            format!("Deliver #{id}: {} {} for {} {}", want.amount, want.resource.name(), pay.amount, pay.resource.name()),
            format!("supply {id}"),
        );
    }

    offered.extend(prompts(game, who, now, &others));
    offered.extend(VIEWS.iter().map(|(line, label)| Choice {
        label: (*label).to_owned(),
        line: (*line).to_owned(),
        ask: None,
        group: Group::View,
    }));
    offered.sort_by_key(|choice| choice.group);
    offered
}

/// Commands that need nothing but the verb. Line, label, group.
const SIMPLE: &[(&str, &str, Group)] = &[
    ("gather", "Gather", Group::Work),
    ("take", "Take", Group::Work),
    ("rite", "Rite", Group::Work),
    ("commune", "Commune with the dead", Group::Work),
    ("refine ore", "Smelt ore into iron", Group::Work),
    ("refine driftwood", "Saw driftwood into planks", Group::Work),
    ("refine kelp", "Twist kelp into rope", Group::Work),
    ("craft pick", "Make a pick", Group::Work),
    ("craft hatchet", "Make a hatchet", Group::Work),
    ("craft blade", "Make a blade", Group::Work),
    ("craft mail", "Make mail", Group::Work),
    ("craft ram", "Build a ram", Group::Work),
    ("craft boots", "Make boots", Group::Work),
    ("practice", "Work your bloodline's practice", Group::Work),
    ("eat", "Eat some meat", Group::Work),
    ("refine hide", "Tan hides into leather", Group::Work),
    ("refine bog-iron", "Smelt bog iron", Group::Work),
    ("decipher", "Decipher the stone", Group::Work),
    ("donate", "Give your journal to the library", Group::Faction),
    ("ward keep", "Cut a ward glyph at the keep", Group::Faction),
    ("brew draught", "Brew a draught", Group::Work),
    ("brew cleanser", "Brew a cleanser", Group::Work),
    ("brew powder", "Brew blasting powder", Group::Work),
    ("drink draught", "Drink a draught", Group::Work),
    ("use cleanser", "Pour a cleanser here", Group::Work),
    ("use powder", "Blast this deposit", Group::Work),
    ("inscribe blade", "Cut a glyph into your blade", Group::Work),
    ("inscribe mail", "Cut a ward into your mail", Group::Work),
    ("tune pick", "Bind your pick to your soul", Group::Work),
    ("tune hatchet", "Bind your hatchet to your soul", Group::Work),
    ("tune blade", "Bind your blade to your soul", Group::Work),
    ("tune mail", "Bind your mail to your soul", Group::Work),
    ("ascend", "Give your life to the land", Group::Land),
    ("set", "Set your shard in the monument", Group::Land),
    ("harmony", "Give your shard to its land", Group::Land),
    ("dominion", "Wring out your shard's power", Group::Land),
    ("transcend", "Bind yourself to your shard", Group::Land),
    ("tap", "Tap the leyline", Group::Work),
    ("dig", "Dig up the grave", Group::Work),
    ("attack shade", "Spar with your shade", Group::Spirit),
    ("beckon", "Leave a sign", Group::Spirit),
    ("seek", "Seek a memory", Group::Spirit),
    ("return", "Return to your body", Group::Spirit),
    ("relinquish", "Give up your body", Group::Spirit),
    ("raise", "Raise your house", Group::Land),
    ("collect", "Collect", Group::Trade),
    ("dismiss", "Dismiss your guard", Group::Trade),
    ("claim", "Claim this ground", Group::Faction),
    ("break", "Break the marker", Group::Faction),
    ("forsake", "Forsake your oath", Group::Faction),
    ("sleep", "Sleep", Group::Rest),
    ("wake", "Wake", Group::Rest),
];

/// Commands done to someone standing here. Verb, label, group.
const ON_SOMEONE: &[(&str, &str, Group)] = &[
    ("attack", "Attack", Group::People),
    ("rob", "Rob", Group::People),
    ("tend", "Tend", Group::People),
    ("guard", "Guard", Group::Trade),
    ("shield", "Shield", Group::Spirit),
    ("manifest", "Strike from beyond", Group::Spirit),
];

/// Ways of looking, which cost no time and are always open. Line, label.
const VIEWS: &[(&str, &str)] = &[
    ("look", "Look"),
    ("inspect", "Inspect"),
    ("stats", "Stats"),
    ("board", "Board"),
    ("market", "Market"),
    ("faction", "Faction"),
    ("history", "History"),
    ("help", "Help"),
];

/// Commands that need words from the player. Each is tried with a sample;
/// if the world would take it, it is offered with an example to edit.
fn prompts(game: &Game, who: CharacterId, now: Tick, others: &[(CharacterId, String)]) -> Vec<Choice> {
    let held = Resource::ALL.into_iter().find(|resource| game.character(who).is_some_and(|me| me.carried(*resource) > 0));
    let anyone = game.characters().find(|(id, _)| *id != who).map(|(_, other)| word(other.name()));
    let someone = others.first().map(|(_, name)| name.clone()).or(anyone);
    let mut asked = Vec::new();
    let mut ask = |group: Group, label: &str, question: &'static str, sample: String, example: String| {
        if allowed(game, who, now, &sample) {
            asked.push(Choice { label: label.to_owned(), line: example, ask: Some(question), group });
        }
    };
    ask(Group::Land, "Name your land", "What will you call your land? It keeps the name for good.", "call Saltmarch".into(), "call ".into());
    ask(Group::Land, "Name your house", "What will you call your house?", "house Tidewright".into(), "house ".into());
    ask(Group::Land, "Name your bloodline", "What will your bloodline be called, in every land of its blood?", "bloodline Brinekin".into(), "bloodline ".into());
    ask(Group::Land, "Invite someone", "Whom will you invite? Whoever joins under that name arrives in your land.", "invite Wren".into(), "invite ".into());
    ask(Group::Faction, "Open a charter", "What will the charter be called?", "charter Saltward".into(), "charter ".into());
    if let Some(resource) = held {
        let have = resource_word(resource);
        let other = resource_word(if resource == Resource::Kelp { Resource::Ore } else { Resource::Kelp });
        let all = game.character(who).map_or(0, |me| me.carried(resource));
        ask(Group::Trade, "Barter at the market", "Sell what, for what? (\"market\" shows the prices)", format!("barter {all} {have} for {other}"), format!("barter {all} {have} for iron"));
        ask(Group::Land, "Name this place", "What will you call this place? (founders only, three in all)", "landmark Gull Rock".into(), "landmark Gull Rock".into());
        ask(Group::Faction, "Order goods to your keep", "What should be brought to your keep, and for what?", format!("order 1 iron for 1 {have}"), format!("order 5 iron for 60 {have}"));
        ask(Group::Trade, "Reward a cleansing", "What will you pay whoever lifts this land's corruption?", format!("cleansing 1 {have}"), format!("cleansing 30 {have}"));
        ask(Group::Trade, "Post a contract", "What do you offer, and for what?", format!("post 1 {have} for 1 {other}"), format!("post 10 {have} for 10 {other}"));
        ask(Group::Trade, "Hire a guard", "What will you pay, to be seen safely where? (a land, or \"ground\")", format!("hire 1 {have} to ground"), format!("hire 40 {have} to ground"));
        ask(Group::Faction, "Give to the vault", "What will you give the vault?", format!("give 1 {have}"), format!("give 20 {have}"));
        if let Some(target) = &someone {
            ask(Group::Trade, "Post a bounty", "On whose head, and what will it pay?", format!("bounty {target} 100 {have}"), format!("bounty {target} 30 {have}"));
        }
    }
    asked
}

/// Whether `line`, read as typed input, is something the world would do.
fn allowed(game: &Game, who: CharacterId, now: Tick, line: &str) -> bool {
    let action = match interpret(game, who, now, line) {
        Request::Act(action) => action,
        Request::Sleep(_) => Action::Rest,
        Request::Wait(_) | Request::Say(_) | Request::Quit => return false,
    };
    game.allows(&Command { who, action }, now)
}

/// Founded lands other than `who`'s own, by the name a founder would deal
/// with them by: the land's own name if it has one, else its founder's.
fn other_lands(game: &Game, who: CharacterId) -> Vec<String> {
    let mine = game.zone_of(who).and_then(|zone| zone.founder);
    game.zones()
        .iter()
        .filter_map(|zone| Some((zone.founder?, zone)))
        .filter(|(founder, _)| Some(*founder) != mine)
        .filter_map(|(founder, zone)| zone.name().map(String::from).or_else(|| game.character(founder).map(|f| f.name().to_owned())))
        .collect()
}

/// A name as it is typed: its first word, in lower case.
fn word(name: &str) -> String {
    name.split_whitespace().next().unwrap_or(name).to_lowercase()
}

/// A typed name with its first letter raised again, for a label.
fn title(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

/// How a resource is typed.
const fn resource_word(resource: Resource) -> &'static str {
    match resource {
        Resource::Ore => "ore",
        Resource::Driftwood => "driftwood",
        Resource::Kelp => "kelp",
        Resource::Tideglass => "tide-glass",
        Resource::Pyregem => "pyre-gem",
        Resource::Lumincrystal => "lumin-crystal",
        Resource::Mirrorsand => "mirror-sand",
        Resource::Fossil => "fossil",
        Resource::Heartwood => "heartwood",
        Resource::Iron => "iron",
        Resource::Planks => "planks",
        Resource::Rope => "rope",
        Resource::Hide => "hide",
        Resource::Meat => "meat",
        Resource::Leather => "leather",
        Resource::Obsidian => "obsidian",
        Resource::Sulphur => "sulphur",
        Resource::BogIron => "bog-iron",
        Resource::Salt => "salt",
        Resource::Resin => "resin",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Solo;

    fn lines(game: &Game, who: CharacterId, now: Tick) -> Vec<String> {
        choices(game, who, now).into_iter().filter(|choice| choice.group != Group::View).map(|choice| choice.line).collect()
    }

    #[test]
    fn a_newcomer_at_camp_is_offered_only_what_camp_allows() {
        let solo = Solo::with_company(1, 3);
        let offered = lines(solo.game(), Solo::YOU, solo.now());
        assert!(offered.contains(&"sleep".to_owned()));
        assert!(!offered.contains(&"gather".to_owned()), "there is nothing to gather at camp");
        assert!(!offered.iter().any(|line| line.starts_with("attack")), "nobody can be struck in a haven");
        assert!(!offered.iter().any(|line| line.starts_with("call")), "only founders name lands");
    }

    #[test]
    fn walking_out_offers_the_work_of_the_place() {
        let mut solo = Solo::with_company(1, 0);
        solo.handle("east");
        let offered = lines(solo.game(), Solo::YOU, solo.now());
        assert!(offered.contains(&"gather".to_owned()));
        solo.handle("gather");
        let offered = choices(solo.game(), Solo::YOU, solo.now());
        let post = offered.iter().find(|choice| choice.line.starts_with("post")).map(|choice| choice.ask);
        assert_eq!(post, None, "the board is at camp, not on the beach");
    }

    #[test]
    fn every_choice_is_something_the_player_could_have_typed_and_done() {
        let mut solo = Solo::with_company(3, 4);
        for line in ["east", "gather", "wait 20m", "west"] {
            solo.handle(line);
        }
        let game = solo.game().clone();
        for choice in choices(&game, Solo::YOU, solo.now()).into_iter().filter(|choice| choice.ask.is_none() && choice.group != Group::View) {
            let mut tried = solo.clone();
            let reply = tried.handle(&choice.line);
            assert!(!reply.lines.is_empty(), "{} did nothing", choice.line);
        }
    }

    #[test]
    fn a_founder_is_asked_to_name_the_land() {
        let solo = Solo::founded(7, "Wren");
        let offered = choices(solo.game(), Solo::YOU, solo.now());
        let asks: Vec<&str> = offered.iter().filter(|choice| choice.ask.is_some()).map(|choice| choice.line.as_str()).collect();
        assert!(asks.contains(&"call "), "{asks:?}");
        assert!(offered.iter().any(|choice| choice.line == "raise") || solo.game().character(Solo::YOU).is_some_and(|me| me.carried(Resource::Ore) == 0));
    }
}
