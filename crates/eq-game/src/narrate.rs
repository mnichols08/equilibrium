//! Events and state to text, from one character's point of view.
//!
//! Nothing here changes the world. A graphical client would replace this
//! module and leave the rules untouched.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use eq_clock::{Duration, Tick};
use eq_nodes::Quality;
use eq_world_graph::{Passage, PlaceId};

use crate::board::{Lot, TradeRefusal};
use crate::combat::{FoundRefusal, NameRefusal, Refusal, ReturnRefusal, RiteRefusal, RobRefusal, TendRefusal};
use crate::content::{LOW_TIDE, MIN_WORKABLE_STOCK, REDEMPTION_CLOCK, TIDE};
use crate::balance::Mood;
use crate::era::Era;
use crate::faction::{Dissolution, FactionNews, FactionRefusal, NOBODY as SPILT};
use crate::creature::{BehemothNews, Being, CreatureKind, RelicTier};
use crate::pact::{Dealing, Dealt, PactRefusal};
use crate::{pressure_percent, CharacterId, Event, Game, Outcome};
use crate::types::{Attribute, Cause, Health, Resource, SkillKind, Standing};

/// The command list.
pub const HELP: &str = "\
Commands:
  look (l)             describe where you are
  go <exit>            walk somewhere; compass points, up and down work alone
  gather (g)           take from the deposit here
  inspect (x)          study the deposit and the health of the shoreline
  attack <name>        trade blows with someone here (see below), or
                       strike a creature: attack lurker, attack guard,
                       attack behemoth
  take                 open the relics here and take what is in them
  sleep [time]         sleep where you are: sleep, sleep 8h, sleep 4d
  rob <name>           go through the pack of someone asleep here
  dig                  dig up a grave where you stand and take what is in
                       it: your own if it is here, else the oldest. It
                       costs the grave's owner the life it remembered,
                       and moves 5 levels from their strongest of Vigor,
                       Finesse and Resilience into Attunement.
  bury <name>          lay someone's body in the ground where it lies
  tap                  draw ectoplasm from the deposit here while alive:
                       the land pays as for a haul
  gather               as a spirit, practise where the living would work:
                       go far enough in one skill and you live again
                       (look says how far; each death asks more)
  attack shade         as a spirit, fight a shade where the living do not
                       work: it never strikes back, and it counts the same
  seek                 as a forgotten spirit, search here for a memory
  name <name>          at camp, speak a forgotten spirit's name to redeem it
  call <name>          as a founder, name your land (for good)
  house <name>         as a founder, name your house (for good)
  bloodline <name>     as a founder, name your bloodline (for good)
  raise                as a founder, raise your house where you stand
                       (40 driftwood, 20 ore): your land's people cannot
                       be struck or robbed under its roof, and the
                       ground it stands on can never be worked again
  invite <name>        as a founder, invite someone: whoever joins under
                       that name arrives in your land
  ally <land>          as a founder on the Meeting Ground, offer another
                       land an alliance; it holds once they offer it too
  war <land>           as a founder on the Meeting Ground, declare war
  truce <land>         leave an alliance, or offer to end a war
  rite                 begin a Restoration Rite over the deposit here, or
                       answer one someone else has begun
  refine ore           at a haven or your own roof, work 10 ore into iron (or
                       driftwood into planks, kelp into rope)
  craft pick           make gear from what you have refined: a pick or a
                       hatchet for bigger hauls, a blade or mail for a fight
  tune pick            at a fire, bind a piece of your gear to your soul with
                       100 ectoplasm: it is not lost when you die
  commune              at a land's shrine, call on the ancestors with people of
                       other bloodlines: three together lay the land's dead to
                       rest, at a price to each of you
  tend <name>          look after someone asleep here, so they last longer
                       (a day each time, two from their own land's people)
  board                at camp, read the Contract Board and its bounties
  hire 40 ore to <land>   at camp, pay to be seen safely to another land,
                       or: hire 40 ore to ground (the Meeting Ground)
  guard <name>         take the escort job of someone standing with you:
                       paid when you both stand where they were going
  dismiss              give up on the escort you asked for
  bounty bryn 30 ore   at camp, put a price on someone's head: it pays
                       whoever kills them, wherever they are
  post 10 ore for 30 kelp   at camp, pin up an offer (what you offer is held)
  accept <number>      at camp, pay a contract's price and take what it holds
  withdraw <number>    at camp, take your own contract down
  collect              at camp, take what your contracts have earned
  charter <name>       in a house, open a charter and sign it first
  sign <name>          at its keep, sign a charter: five of three
                       bloodlines make it a faction, and after that
                       anyone may sign to join
  give 20 ore          at your faction's keep, put into its vault
  claim                set your faction's marker where you stand
                       (20 ore from the vault, and 10 a day to keep)
  forsake              leave your faction: you are an oathbreaker for a
                       week, and those you left may strike you
  break                break the marker of a faction not yours, where you
                       stand: ten minutes, and the land marks you for it
  faction              how your faction stands
  history              your land's history
  wait [time]          let time pass: wait, wait 30, wait 10m, wait 2h
  stats                show your skills and attributes
  pack (i)             show what you carry
  quit (q)             stop playing

Nobody can be harmed in a haven. In the wilderness only those the land
has marked can be attacked. In contested places, anyone can.

Every haul you take from one deposit gives you less than the last, down
to a tenth. It wears off a haul's worth for every minute you spend
elsewhere, so whoever moves between deposits gathers at full pace.

Sleep keeps you rested, and the rested learn faster. It is only safe in
a haven: anywhere else a sleeper can be robbed. Sleep for more than a
few days and the body starts to waste.

If you are killed that life is over. Your body stays where it fell, your
spirit is carried off, and there is no going back into the body. After
ten minutes it rises as a guard over what you dropped, unless someone
buries it. The way back to the living is through the afterlife. Nothing can
hurt you there, so it is the place to practise: gather where the living
would work, or fight the shades where they do not, learning each skill
as if for the first time. Go far enough in one and you arise in
whichever land has fewest people, weary, and starting with whatever you
practised. Each death asks more of you than the last (10 before a first
life, then 15, 20 and so on), and so sends you back knowing more.

Death itself gives you nothing. But if nobody took what lay beside
your body, or someone buried it, your next life remembers the last:
skills you had come back four times as fast, up to where they stood.
Someone standing at a body can bury it instead of looting it.

Ectoplasm is the one thing you keep through death. At rebirth it is
spent, twenty for each extra percent of the old life you keep, up to
fifteen. Your Lineage grows with every life and raises it further. Die
where something can be worked and you remember that work best.

Two people can mend a stripped deposit with a Restoration Rite: one
begins it, the other answers within a minute and a half. Its strain
eases, it is brought back to half full, and for fifteen minutes it is
warded: it yields only while it is
pristine and at least half full. The land will not answer the marked.

Every bloodline has a gift and a wound (stats says which). The Tidal
strike harder at high tide and bleed after a heavy blow; the Covenant
take less in a house and stiffen near death; the Ash mend their allies
when they kill or fall and tire fast; the Stone hit with their
Resilience and crack under heavy blows; the Lunar see spirits and lose
ectoplasm to heavy blows; the Nomadic leave the wild quickly and tire
of havens.

Some bloodlines resonate together. Tidal and Stone side by side strike
harder and are slower to leave. Covenant and Lunar in a house ward it,
for everyone in it, at a cost of the Lunar's ectoplasm. Ash and Nomadic
in the wild leave it faster, and burn some of what they leave.

A house nobody of its land sets foot in for a week falls to ruin: it
shelters nobody, and half of what built it lies there for anyone.

A faction is sworn at a house, its keep, by five people of at least
three bloodlines. Its members are warned when anyone from another land
walks onto ground it holds, cannot be robbed asleep there, travel out of it twice
as fast, and cannot be struck or robbed at the keep. Every marker costs
the vault every day; a vault that cannot pay ends the faction. So does
one of the five forsaking it, or the marker at the keep being broken.
When a faction ends, half its vault spills at the keep for anyone.

What the dead drop lies in a relic. Common things anyone can take. A
relic holding tide-glass is sealed to all but its owner until the body
is gone or its guard is brought down.

Sleep two weeks and the body dies where it lies. You wake a forgotten
spirit with ten waking hours to find three memories of yourself in the
places of the shoreline, or to be named at camp by the living. Run out
of time and you fade: a new life begins with almost nothing.";

/// The mountain erupting, as told to someone standing at `here` in its land.
fn erupted(game: &Game, places: &[PlaceId], here: PlaceId) -> String {
    let names: Vec<&str> = places.iter().map(|&place| place_name(game, place)).collect();
    let mut told = format!(
        "The mountain erupts: too many have died here. The ground shakes, ash falls, and lava pours over {}.",
        names.join(" and ")
    );
    if places.contains(&here) {
        told.push_str(" It is all around you, and it burns.");
    }
    told
}

/// Shown when a view is asked for a character who is not in the world.
const NOBODY: &str = "There is nobody by that name here.";

/// Tells `viewer` about an event, or returns `None` if it happened out
/// of their sight.
pub fn event(event: &Event, game: &Game, viewer: CharacterId) -> Option<String> {
    let here = game.character(viewer)?.place();
    match event {
        Event::Character { who, outcome } if *who == viewer => Some(own(outcome, game, viewer)),
        Event::Character { who, outcome } => witnessed(*who, outcome, game, viewer, here),
        Event::UnknownCharacter { .. } => None,
        Event::EraChanged { to, .. } => Some(era_changed(*to).into()),
        Event::MoodChanged { to, .. } => Some(mood_changed(*to).into()),
        Event::Converged { first, second, place } => Some(format!(
            "Frontier Convergence: the people of {} and of {} have met, at {}. The lands are alone no longer.",
            land_name(game, *first),
            land_name(game, *second),
            place_name(game, *place)
        )),
        Event::Decay { began: true, .. } => Some(
            "The land begins to die. Too many have died here too fast: plants wither, the water turns foul, and wraiths step across from the Spirit Layer."
                .into(),
        ),
        Event::Decay { began: false, .. } => Some("The decay lifts. The water runs clear again, and the wraiths are gone.".into()),
        Event::SpiritStorm { .. } => Some(
            "A spirit storm howls across the land, heavy with its dead. The living feel only a chill; the dead are torn at, and leave shards of themselves behind."
                .into(),
        ),
        Event::SiegeWindow { open: true } => Some(
            "The siege window opens. For two hours, keeps can be broken by those of three bloodlines together, and shelter nobody.".into(),
        ),
        Event::SiegeWindow { open: false } => Some("The siege window shuts. Keeps hold again.".into()),
        Event::Revelation { began: true } => Some(
            "The Full Revelation: every shard of the relic is set or bound, and the world enters the Paradox State. For three days every haul yields double and every blow lands harder, but nothing regrows, the dead lie three times as long, and no land is quite itself."
                .into(),
        ),
        Event::Revelation { began: false } => Some(
            "The Paradox State passes. The shards scatter home to their lands, and their guardians rise over them again. The keepers' names stay on the monument."
                .into(),
        ),
        Event::Shard { biome, place, news } => Some(match news {
            crate::shard::ShardNews::Freed => format!(
                "Its guardian has fallen, and {} lies free at {}, for anyone to take.",
                biome.shard(),
                place_name(game, *place)
            ),
            crate::shard::ShardNews::Taken(who) if *who == viewer => format!("You hold {}. The whole world knows it.", biome.shard()),
            crate::shard::ShardNews::Taken(who) => format!("{} has taken up {}.", name_of(game, *who), biome.shard()),
            crate::shard::ShardNews::Dropped => {
                format!("Whoever carried {} has fallen, and it lies at {}.", biome.shard(), place_name(game, *place))
            }
        }),
        Event::Erupted { places, .. } => Some(erupted(game, places, here)),
        Event::LavaCooled { place } if *place == here => {
            Some("The lava here has cooled to black rock. Whatever can be worked here lies fresh and untouched.".into())
        }
        Event::LavaCooled { .. } => None,
        Event::Storm => Some("A storm comes through. The sea tears at the shore, and everything that can be worked is the poorer for it.".into()),
        Event::Pact { by, with, dealt } => Some(pact_news(game, *by, *with, *dealt)),
        Event::Faction { name, news, .. } => faction_news(game, name, *news, viewer),
        Event::Behemoth { place, news } => Some(behemoth_news(game, *place, *news)),
        Event::HouseRuined { place, .. } => Some(format!(
            "Nobody of your land has set foot in its house for a week, and it has fallen to ruin at {}. What is left of it lies there for anyone to take.",
            place_name(game, *place)
        )),
        Event::DepositChanged { place, resource, from, to } if *place == here => {
            Some(deposit_changed(*resource, *from, *to))
        }
        Event::DepositChanged { .. } => None,
        Event::VitalityChanged { anchor, from, to } if game.zone_at(*anchor).contains(here) => {
            Some(vitality_changed(*from, *to).into())
        }
        Event::VitalityChanged { .. } => None,
        Event::PassageChanged { place, label, open } if *place == here => {
            let (opens, closes, closed) = crossing_at(game, *place);
            Some(if *open { format!("{opens} The way {label} is clear.") } else { format!("{closes} The way {label} is {}", shut(closed)) })
        }
        Event::PassageChanged { .. } => None,
        Event::CreatureAppeared { place, being } if *place == here => Some(match being.kind {
            CreatureKind::Lurker => "The black water stirs. A lurker has come back.".into(),
            CreatureKind::Sentinel => "Stone grinds on stone. A sentinel stands in the pass again.".into(),
            CreatureKind::Behemoth => "The ground heaves. The Behemoth is here.".into(),
            CreatureKind::Colossus => "Basalt shifts and stands. The Tectonic Colossus is here.".into(),
            CreatureKind::Leviathan => "The water heaves. The Leviathan of the Deep is here.".into(),
            CreatureKind::Overmind => "The fungus glows brighter. The Fungal Overmind is here.".into(),
            CreatureKind::Grazer => "A grazing beast wanders in, the sign of a land in good health.".into(),
            CreatureKind::BodyGuard => {
                format!("{} rises and stands guard over what it dropped.", capitalise(&being_name(game, *being, viewer)))
            }
        }),
        Event::CreatureGone { place, being } if *place == here => {
            Some(format!("{} crumbles to salt and sand.", capitalise(&being_name(game, *being, viewer))))
        }
        Event::CreatureAppeared { .. } | Event::CreatureGone { .. } => None,
    }
}

/// What the viewer is told about their own action.
fn own(outcome: &Outcome, game: &Game, viewer: CharacterId) -> String {
    match outcome {
        Outcome::Joined => format!("You walk out of the tide at {}, new to the shoreline.", place_name(game, home_of(game, viewer))),
        Outcome::Founded => "Nobody has stood here before you. This land is yours to name (call <name>), and your house with it (house <name>). Those you invite (invite <name>) will arrive here.".into(),
        Outcome::CannotFound { why } => cannot_found(*why),
        Outcome::CannotSwear { why } => cannot_swear(*why).into(),
        Outcome::CharterOpened { name } => format!(
            "You open the charter of {name} here and set your name to it. It becomes a faction once five have signed, of at least three bloodlines (sign {name})."
        ),
        Outcome::Signed { name, signatories, bloodlines } => {
            let formed = game.factions().named(name).is_some_and(crate::faction::Faction::is_formed);
            if formed {
                format!("You set your name to the charter of {name}. You are sworn to it.")
            } else {
                format!("You set your name to the charter of {name}: {signatories} signed, of {bloodlines} bloodline{}.", if *bloodlines == 1 { "" } else { "s" })
            }
        }
        Outcome::Gave { lot: given } => format!("You put {} into the vault.", lot(*given)),
        Outcome::Claimed => "You set your faction's marker here. This ground is held now, for as long as the vault pays for it.".into(),
        Outcome::Forsook { name, formed: false } => format!("You take your name back from the charter of {name}."),
        Outcome::Forsook { name, formed: true } => format!(
            "You break your oath to {name}. Nobody will take your oath for a week, and those you turned your back on may strike you wherever there is no haven."
        ),
        Outcome::BeganBreaking { faction, done_at } => format!(
            "You set to breaking the marker of {faction}. It will give at {}, if you are still at it. The land marks you for it, and {faction} knows.",
            clock(*done_at)
        ),
        Outcome::BrokeMarker { faction, spoils } => {
            format!("The marker of {faction} gives. The ground is nobody's, and {} that went into it is yours.", lot(*spoils))
        }
        Outcome::HouseRaised => "You raise your house here, out of what you carried. From now on nobody can strike or rob your land's people under its roof. The ground it stands on will never be worked again.".into(),
        Outcome::CannotDeal { why } => cannot_deal(*why).into(),
        Outcome::Offered { land, dealing } => format!(
            "You offer {} {}. It waits on their founder saying the same of you, here on the Meeting Ground.",
            land_name(game, *land),
            offer(*dealing),
        ),
        Outcome::WasOffered { land, dealing } => format!(
            "Word comes that {} offers your land {}. To accept, stand on the Meeting Ground and offer them the same.",
            land_name(game, *land),
            offer(*dealing),
        ),
        Outcome::LandNamed { name } => format!("You name this land {name}. It will carry that name for good."),
        Outcome::HouseNamed { name } => format!("You name your house {name}. Those you invite will carry it."),
        Outcome::BloodlineNamed { name } => format!("You name your bloodline {name}. Everyone of that blood, in every land, carries the name from now on."),
        Outcome::Invited { name } => format!("You send word for {name}. When they come into the world, it will be here."),
        Outcome::Moved { to, .. } => format!("You make your way to {}.", place_name(game, *to)),
        Outcome::NoSuchExit { label } => format!("You can't go \"{label}\" from here."),
        Outcome::ExitClosed { label } => {
            let place = game.character(viewer).map_or(game.anchor(), crate::Character::place);
            format!("The way {label} is {}", crossing_at(game, place).2)
        }
        Outcome::Walled => "Basalt walls rise around you. Nobody the Colossus fights leaves while it stands.".into(),
        Outcome::Spored { friend } => {
            format!("The spore haze turns you around, and your blow lands on {}. A Lunar could clear it.", name_of(game, *friend))
        }
        Outcome::CannotShard { why } => match why {
            crate::shard::ShardRefusal::NoShard => "You hold no shard of the relic.".into(),
            crate::shard::ShardRefusal::NotAtMonument => "A shard is set into the monument on the Meeting Ground, and nowhere else.".into(),
            crate::shard::ShardRefusal::NotItsLand => "A shard is given in harmony only to its own land.".into(),
        },
        Outcome::Pathed { biome, path } => match path {
            crate::shard::ShardPath::Set => format!(
                "You set {} into the monument. Your name is cut beside it, and it will stay there whatever comes.",
                biome.shard()
            ),
            crate::shard::ShardPath::Dominion => format!(
                "You wring the power out of {}. It burns in your arms, and its land sickens for it. The shard goes home to its guardian.",
                biome.shard()
            ),
            crate::shard::ShardPath::Harmony => format!(
                "You give {} to its land. The weight of the dead lifts, and everything here grows fresh. The shard goes home to its guardian.",
                biome.shard()
            ),
            crate::shard::ShardPath::Transcend => format!(
                "You let go of your body and bind yourself to {}. You will stand over your land for good.",
                biome.shard()
            ),
        },
        Outcome::TookShard { biome } => format!("You take up {}. It is warm, and the whole world will know you hold it.", biome.shard()),
        Outcome::LavaBars { label } => {
            format!("Lava fills the way {label}, still moving and far too hot to cross. It will cool in time.")
        }
        Outcome::Infamy { infamy } => {
            format!("That was no fair fight. Word of it will spread (infamy {infamy}).")
        }
        Outcome::Outlawed => "You are an outlaw now. No haven will shelter you, and anyone may hunt you without blame.".into(),
        Outcome::Pardoned => "Your infamy has faded. You are no longer an outlaw.".into(),
        Outcome::CannotHaunt { why } => match why {
            crate::spirit::HauntRefusal::Alive => "Only the dead can reach across like that.".into(),
            crate::spirit::HauntRefusal::TooFaint { needs } => {
                format!("You are not yet strong enough as a spirit for that. It takes a {}.", needs.name())
            }
            crate::spirit::HauntRefusal::TooLittle { needs } => format!("That takes {needs} ectoplasm, and you hold too little."),
            crate::spirit::HauntRefusal::NotHere => "There is nobody living of that name here.".into(),
            crate::spirit::HauntRefusal::TooSoon => "You took a body too lately to take one again yet.".into(),
        },
        Outcome::Beckoned => "You stir the air here until the living cannot help but notice. The sign will last a little while.".into(),
        Outcome::Shielded { target } => format!("You gather yourself around {} like a cloak.", name_of(game, *target)),
        Outcome::ShieldedBy { .. } => "A cold presence wraps itself around you. Something unseen is watching over you.".into(),
        Outcome::Manifested { target, damage } => {
            format!("For a moment you have a body again, and you strike {} ({damage}).", name_of(game, *target))
        }
        Outcome::ContractExpired { id, give, at } => format!(
            "Nobody took contract #{} in time, and it has come down. Its {} {} wait for you to collect at {}.",
            id.get(),
            give.amount,
            give.resource.name(),
            place_name(game, *at)
        ),
        Outcome::CannotCraft { why } => match why {
            crate::combat::CraftRefusal::NoFire => "That needs a fire: a haven, or your own roof.".into(),
            crate::combat::CraftRefusal::NotRefined => "That is not something you can refine. Ore, driftwood and kelp are.".into(),
            crate::combat::CraftRefusal::TooLittle { resource, needs } => format!("That takes {needs} {}.", resource.name()),
            crate::combat::CraftRefusal::AlreadyHave => "You already carry one.".into(),
            crate::combat::CraftRefusal::NotCarried => "You do not carry one.".into(),
            crate::combat::CraftRefusal::AlreadyTuned => "A piece of your gear is bound to your soul already.".into(),
            crate::combat::CraftRefusal::TooLittleEctoplasm { needs } => format!("Binding it takes {needs} ectoplasm."),
        },
        Outcome::TurnedUp { resource, amount } => format!("Alongside it you turn up {amount} {}.", resource.name()),
        Outcome::LandmarkNamed { name } => format!("You name this place {name}. It will be called so for as long as there is anyone to call it anything."),
        Outcome::SeventhNamed { name } => format!("You name the Seventh: {name}. Everyone the Void sends back will carry it."),
        Outcome::CannotNameSeventh => "Only one of the Seventh may name it, and only once.".into(),
        Outcome::Skinned { hides, meat } => format!("You skin it where it fell: {hides} hides and {meat} meat."),
        Outcome::Ate { health } => format!("You eat, and feel stronger ({health} health)."),
        Outcome::NothingToEat => "You have no meat. Beasts brought down give it up.".into(),
        Outcome::WardedKeep { until } => {
            format!("You cut a ward glyph into the keep's stones. Until {} it will take twice as long to break.", clock(*until))
        }
        Outcome::StormScattered { lost } => {
            format!("The storm tears {lost} ectoplasm from you. What it scatters hangs in the air for a while, for any of the dead to draw.")
        }
        Outcome::ReadLore { id, read } => {
            let biome = game.zone_at(id.land).biome().unwrap_or_default();
            format!(
                "You make out the words cut in the stone: \"{}\" It goes into your journal ({read} of {} of this land's text).",
                crate::lore::text(biome, id.part),
                crate::lore::SHARDS_PER_TEXT
            )
        }
        Outcome::ReadInscription { land, vault } => {
            let biome = game.zone_at(*land).biome().unwrap_or_default();
            let mut told = format!("The Ruin Inscription reads: \"{}\"", crate::lore::inscription(biome));
            if *vault {
                told.push_str(" Behind the slab a hidden vault gives way, and what it held lies before you.");
            }
            told
        }
        Outcome::Donated { shards } => format!("You give the library {shards} shard{} of lore it did not have.", if *shards == 1 { "" } else { "s" }),
        Outcome::CannotDecipher { why } => match why {
            crate::lore::LoreRefusal::NothingHere => "There is nothing cut in the stone here.".into(),
            crate::lore::LoreRefusal::CannotRead => format!(
                "The marks mean nothing to you. It takes {} Attunement, or the land's own blood.",
                crate::content::DECIPHER_ATTUNEMENT
            ),
            crate::lore::LoreRefusal::AlreadyRead => "You have read all there is here.".into(),
            crate::lore::LoreRefusal::NothingToGive => "Your journal holds nothing the library lacks.".into(),
            crate::lore::LoreRefusal::NoLibrary => "A faction's library is at its keep, for those sworn to it.".into(),
        },
        Outcome::Practiced { blood, touched } => match blood {
            crate::bloodline::Bloodline::Tidal => format!("Water answers you. It runs over {touched} of your own here, and wounds close and taint washes thinner."),
            crate::bloodline::Bloodline::Covenant => "You drive runic anchors into the marker. It will hold out longer against those breaking it.".into(),
            crate::bloodline::Bloodline::Ash => "The pyre takes the body. Ash settles on the ground, and the land breathes easier for the fire.".into(),
            crate::bloodline::Bloodline::Stone => "You strike the ground and feel the rock answer: a vein you had not seen, rich again.".into(),
            crate::bloodline::Bloodline::Lunar => "A mirror of you stands where you stand. The next blow aimed at you will find its striker.".into(),
            crate::bloodline::Bloodline::Nomadic => format!("You trace the way ahead for {touched} of your own. The road will be quick for a while."),
        },
        Outcome::CannotPractice { why } => match why {
            crate::bloodline::PracticeRefusal::Spirit => "The dead have no practice but the afterlife.".into(),
            crate::bloodline::PracticeRefusal::NoEssence => {
                format!("A practice takes {} Essence. Rest for it to come back, or tap a leyline.", crate::content::PRACTICE_COST)
            }
            crate::bloodline::PracticeRefusal::Resting(until) => format!("You are spent. You can work your practice again at {}.", clock(*until)),
            crate::bloodline::PracticeRefusal::NothingHere => "There is nothing here for your practice to work on.".into(),
        },
        Outcome::Brewed { brew } => format!("You brew a {}.", brew.name()),
        Outcome::UsedBrew { brew, gained } => match brew {
            crate::alchemy::Brew::Draught => "You drink the draught. Warmth runs through you, and your wounds close.".into(),
            crate::alchemy::Brew::Cleanser => {
                "You pour the cleanser over the ground. It hisses, and the place is whole again; the land breathes easier.".into()
            }
            crate::alchemy::Brew::Powder => format!(
                "The powder goes off with a roar. When the dust settles you gather {gained}, and nothing is left. The land will not forget it."
            ),
        },
        Outcome::Inscribed { gear } => format!("You cut a glyph into your {}. It glows faintly, and will as long as it lasts.", gear.name()),
        Outcome::CannotBrew { why } => match why {
            crate::alchemy::AlchemyRefusal::NoFire => "That is done by a fire: in a haven or under your own roof.".into(),
            crate::alchemy::AlchemyRefusal::TooLittle { resource, needs } => {
                format!("That takes {needs} {}. No land yields every rare thing: the markets do.", resource.name())
            }
            crate::alchemy::AlchemyRefusal::PackFull => "You carry as many brews as you can.".into(),
            crate::alchemy::AlchemyRefusal::NoneCarried => "You carry none of that.".into(),
            crate::alchemy::AlchemyRefusal::NoDeposit => "That is used where something can be gathered.".into(),
            crate::alchemy::AlchemyRefusal::NoGear => "A glyph goes on a blade or on mail you carry.".into(),
            crate::alchemy::AlchemyRefusal::AlreadyCut => "That bears a glyph already.".into(),
            crate::alchemy::AlchemyRefusal::Whole => "You are whole already.".into(),
        },
        Outcome::Ordered { id, want, pay } => {
            format!("You put up order {}: {} brought to your keep, paying {}. The pay is held until then.", id.get(), lot(*want), lot(*pay))
        }
        Outcome::Supplied { id, gave, paid } => {
            format!("You deliver order {}: {} into the vault, and you are paid {}.", id.get(), lot(*gave), lot(*paid))
        }
        Outcome::CleansingPosted { id, reward } => {
            format!("You put up {} (number {}) for whoever lifts this land's corruption.", lot(*reward), id.get())
        }
        Outcome::CleansingPaid { reward } => {
            format!("For lifting the land's corruption you are owed {}. It waits at the land's board.", lot(*reward))
        }
        Outcome::Bartered { gave, got } => {
            format!("You sell {} at the market and get {} for it.", lot(*gave), lot(*got))
        }
        Outcome::CannotBarter { why } => cannot_barter(*why).into(),
        Outcome::Refined { used, made } => {
            format!("You work {} {} into {} {}.", used.amount, used.resource.name(), made.amount, made.resource.name())
        }
        Outcome::Crafted { gear } => format!("You make a {}.", gear.name()),
        Outcome::Tuned { gear } => format!(
            "You pour something of your spirit into your {}. It is bound to you now, and will come with you when you die.",
            gear.name()
        ),
        Outcome::GearBroke { gear } => format!("Your {} wears through and breaks.", gear.name()),
        Outcome::Rallied { mended } => format!("Beaten down, you find your resolve and rally ({mended} health)."),
        Outcome::RouteGuardsStruck { harm } => format!(
            "The route guards were watching. They are on you before your blow has landed ({harm} health). The Meeting Ground keeps the peace while the world rebuilds."
        ),
        Outcome::HouseLocked { locked: true } => {
            "You lock your house. Its roof shelters you, and those you give a key to (\"key bryn\"), and nobody else.".into()
        }
        Outcome::HouseLocked { locked: false } => "You open your house again to all your land's people.".into(),
        Outcome::Keyed { name, given: true } => format!("You give {name} a key to your house."),
        Outcome::Keyed { name, given: false } => format!("You take back {name}'s key."),
        Outcome::Tunnelled { to, harm } => format!(
            "You dig past the lairs and come out by {}. The way \"tunnel\" stays open for everyone, both ways.{}",
            place_name(game, *to),
            if *harm > 0 { format!(" The roof shook as you dug ({harm} health).") } else { String::new() }
        ),
        Outcome::CannotTunnel { why } => match why {
            crate::event::TunnelRefusal::NotUnderground => "Tunnels are dug in the caverns, and nowhere else.".into(),
            crate::event::TunnelRefusal::NoSuchWay => "There is no way of that name here.".into(),
            crate::event::TunnelRefusal::NoLair => "That way leads into no lair: walk it.".into(),
            crate::event::TunnelRefusal::NoWayBeyond => "There is no open ground beyond the lair to dig to.".into(),
            crate::event::TunnelRefusal::AlreadyTunnelled => "A tunnel leaves here already.".into(),
            crate::event::TunnelRefusal::NoBody => "The dead dig nothing.".into(),
            crate::event::TunnelRefusal::Unskilled => {
                format!("You do not know the rock well enough: tunnelling takes Mining {}.", crate::content::TUNNEL_MINING)
            }
            crate::event::TunnelRefusal::TooLittle => "Shoring a tunnel takes 20 planks and 10 iron.".into(),
        },
        Outcome::Entangled { harm } => {
            format!("Vines creep over your feet while you stand there, and tighten ({harm} health). You tear free, slowly.")
        }
        Outcome::ShadowDuplicate => "Your reflection in the still water does not move when you do. Then it steps out.".into(),
        Outcome::HeardFighting { at } => format!("Blows ring through the rock: someone is fighting at {}.", place_name(game, *at)),
        Outcome::SetOut { load } => format!(
            "You set out as a caravan with {load} goods. Another land's market will pay a quarter more for them, but until you get there anyone may strike you outside a haven."
        ),
        Outcome::Delivered { bonus } => format!("Your caravan is delivered: the market paid {bonus} more for coming so far."),
        Outcome::CannotCaravan { why } => match why {
            crate::event::CaravanRefusal::NotAtHome => "Caravans set out from your own land's haven.".into(),
            crate::event::CaravanRefusal::TooLight => {
                format!("You carry too little to be worth the road: a caravan carries {} or more.", crate::content::CARAVAN_LOAD)
            }
            crate::event::CaravanRefusal::AlreadyOnTheRoad => "You are a caravan already.".into(),
        },
        Outcome::Critical { target } => format!("You find the gap in {}'s guard: a critical.", name_of(game, *target)),
        Outcome::CaveIn { harm } => format!("The roof gives way over the seam. Rock comes down on you ({harm} health)."),
        Outcome::Busy { .. } => "You are still busy.".into(),
        Outcome::NothingToGather => "There is nothing to gather here.".into(),
        Outcome::TooSparse { resource } => {
            format!("There is too little {} here to be worth working. Give it time.", resource.name())
        }
        Outcome::Gathered { resource, amount: 0, .. } => {
            format!("You work at the {} but come away with nothing worth keeping.", resource.name())
        }
        Outcome::Gathered { resource, amount, returns, .. } if *returns < 50 => format!(
            "You gather {amount} {}. You have worked this deposit hard: somewhere fresh would give more.",
            resource.name()
        ),
        Outcome::Gathered { resource, amount, .. } => format!("You gather {amount} {}.", resource.name()),
        Outcome::SkillRose { skill, level } => format!("Your {} improves to {level}.", skill.name()),
        Outcome::AttributeRose { attribute, level } => {
            format!("You feel your {} grow to {level}.", attribute.name())
        }
        Outcome::Drew { amount: 0, .. } => "You can hold no more ectoplasm.".into(),
        Outcome::Drew { amount, held } => format!("You draw {amount} ectoplasm from this place. You hold {held}."),
        Outcome::SpiritRose { tier } => format!("Your spirit has grown. You are a {} now.", tier.name()),
        Outcome::Bodiless => "You are a spirit. You have no hands for that.".into(),
        Outcome::NotDead => "You are alive. There is no body to go back to or give up.".into(),
        Outcome::CannotAttack { target, why } => cannot_attack(name_of(game, *target), *why),
        Outcome::Struck { target, damage } => format!("You strike {} for {damage}.", name_of(game, *target)),
        Outcome::Hurt { by, damage, health } => {
            format!("{} strikes you for {damage}. You have {health} health left.", name_of(game, *by))
        }
        Outcome::Died { by: Cause::Character(by), .. } => died(game, name_of(game, *by)),
        Outcome::Died { by: Cause::Creature(being), .. } => died(game, &capitalise(&being_name(game, *being, viewer))),
        Outcome::Died { by: Cause::Ascension, .. } => {
            "You give yourself to the land, body and all. Nothing of you is left behind, and the river takes you gently; your next life will remember this one.".into()
        }
        Outcome::CannotAscend { why: crate::combat::AscendRefusal::NotHere } => {
            "A life is given at your own land's shrine, or before the Behemoth.".into()
        }
        Outcome::CannotAscend { why: crate::combat::AscendRefusal::Unworthy } => "The land will not take an offering from you as you are.".into(),
        Outcome::LandBlessed { by } => format!(
            "{} has given their life for this land. For an hour its people, and their friends, strike harder and are harder to hurt here.",
            name_of(game, *by)
        ),
        Outcome::CameToRiver => "You are on the bank of the River of Souls, where every soul enters the afterlife. Shades drift here to be fought (attack shade), and ways lead from the bank into the lands of the living, where a spirit can practise the work (gather). Nothing leads back.".into(),
        Outcome::Battered { damage, health } => {
            format!("The storm catches you in the open and takes {damage} from you. You have {health} health left. A haven, or your own roof, would have kept it off.")
        }
        Outcome::Sparred { damage, left: 0 } => {
            format!("You strike the shade for {damage} and it comes apart like smoke. Another gathers where it stood.")
        }
        Outcome::Sparred { damage, left } => format!("You strike the shade for {damage}. It does not strike back ({left} health)."),
        Outcome::NoShade => "There is no shade here. Shades drift where the living do not work, and only a spirit can see them.".into(),
        Outcome::NoSuchCreature => "There is nothing like that here to fight.".into(),
        Outcome::HitCreature { being, damage: 0, .. } => format!(
            "Your blow glances off {}. You are not strong enough to hurt it yet.",
            being_name(game, *being, viewer),
        ),
        Outcome::HitCreature { being, damage, left } => {
            format!("You strike {} for {damage}. It has {left} health left.", being_name(game, *being, viewer))
        }
        Outcome::Slew { being: Being { kind: CreatureKind::Lurker, .. } } => {
            "The lurker sinks back into the black water. In time another will come.".into()
        }
        Outcome::Slew { being: Being { kind: CreatureKind::Behemoth, .. } } => {
            "The Behemoth comes down, and the land it fell on breathes again. Shards of tide-glass lie where it fell, for anyone.".into()
        }
        Outcome::Slew { being: Being { kind: CreatureKind::Sentinel, .. } } => {
            "The sentinel breaks and falls. The pass is open, until another rises to bar it.".into()
        }
        Outcome::Slew { being } => {
            format!("{} falls and is still. What it kept is there for the taking.", capitalise(&being_name(game, *being, viewer)))
        }
        Outcome::Mauled { by, damage, health } => format!(
            "{} strikes you for {damage}. You have {health} health left.",
            capitalise(&being_name(game, *by, viewer)),
        ),
        Outcome::BodyRose => "Far off, the body you left has risen, and stands guard over what you dropped.".into(),
        Outcome::RelicSealed => {
            "The relic here is sealed. It opens for its owner, or once the body it belongs to is gone or brought down.".into()
        }
        Outcome::Died { by: Cause::LongSleep, place, .. } => format!(
            "You slept too long. Your body has died where it lay at {}, and what you carried lies there. \
             You are a forgotten spirit now, with no body to go back to.",
            place_name(game, *place),
        ),
        Outcome::CannotReturn { why: ReturnRefusal::Unredeemed } => {
            "There is no giving up and starting again. Practise in the afterlife: gather where the living would work, or fight the shades where they do not, until you have come far enough in one skill (look says how far).".into()
        }
        Outcome::Unborn => "You have not lived yet. Every land was founded before you came, and nobody sent for you, so you begin as a spirit. Nothing can hurt you here, so practise: gather where the living would work. Reach level 10 in a skill and you will be born wherever the world has most need of people, already knowing it.".into(),
        Outcome::Practised { skill, level, needed } => {
            format!("Your {} comes on in the afterlife: {level} of the {needed} that will carry you back to the living.", skill.name())
        }
        Outcome::CannotBury { target } => format!("{}'s body does not lie here.", name_of(game, *target)),
        Outcome::Buried { target } => format!(
            "You lay {} in the ground, and what they dropped with them. While the grave is left alone, their next life will remember this one.",
            name_of(game, *target),
        ),
        Outcome::WasBuried { by } => format!(
            "{} has buried your body. While that grave is left alone the life you had is not lost: you will learn it again fast.",
            name_of(game, *by),
        ),
        Outcome::CannotReturn { why: ReturnRefusal::NoWayBack } => {
            "There is no going back into a body. That life is over; the way on is through the afterlife, and it comes out somewhere else.".into()
        }
        Outcome::Stirred => format!(
            "You stir, a spirit without a body. You have {} awake to redeem yourself: seek three memories of yourself where the shoreline can be worked, or be named at camp by the living.",
            span(REDEMPTION_CLOCK.saturating_sub(played(game, viewer))),
        ),
        Outcome::WentDormant => "You let go and lie dormant. Your time stops running until you wake.".into(),
        Outcome::Remembered { found, needed } => {
            format!("Something of who you were comes back to you here. That is {found} of {needed} memories.")
        }
        Outcome::NothingToRemember => "There is nothing of you to find here. Try another place where the shoreline can be worked.".into(),
        Outcome::NotForgotten => "Only a forgotten spirit has anything to look for.".into(),
        Outcome::CannotName { why: NameRefusal::NotAtShrine, .. } => {
            format!("Names are only heard at {}.", place_name(game, anchor_near(game, viewer)))
        }
        Outcome::CannotName { target, why: NameRefusal::NotForgotten } => {
            format!("{} is not forgotten.", name_of(game, *target))
        }
        Outcome::Named { target } => {
            format!("You speak {}'s name over the stones, and the tide gives them back.", name_of(game, *target))
        }
        Outcome::Redeemed { by: Some(by), life } => format!(
            "{} has spoken your name at {}. You walk out of the tide, whole and rested, into life {life}.",
            name_of(game, *by),
            place_name(game, home_of(game, viewer)),
        ),
        Outcome::Redeemed { by: None, life } => format!(
            "You remember who you were. You walk out of the tide at {}, whole and rested, into life {life}.",
            place_name(game, home_of(game, viewer)),
        ),
        Outcome::Faded { life } => format!(
            "Your time has run out. Who you were is gone, and your name is cut in the stones at {}. You walk out of the tide into life {life} with almost nothing.",
            place_name(game, home_of(game, viewer)),
        ),
        Outcome::Reborn { life } => format!(
            "You remember enough to live. You walk out of the tide at {}, whole and rested, into life {life}. Little of what you knew has come with you.",
            place_name(game, home_of(game, viewer)),
        ),
        Outcome::Warded { resource } => format!(
            "A ward lies on the {} here. It will not yield until it is pristine and at least half full again.",
            resource.name(),
        ),
        Outcome::CannotRite { why: RiteRefusal::NothingToMend } => "There is nothing here for a rite to mend.".into(),
        Outcome::CannotRite { why: RiteRefusal::NoNeed } => "The ground here is not hard pressed enough to need a rite.".into(),
        Outcome::CannotRite { why: RiteRefusal::Marked } => "The land will not answer you while it has you marked.".into(),
        Outcome::CannotRite { why: RiteRefusal::Warded } => "A ward already lies on this place.".into(),
        Outcome::CannotRite { why: RiteRefusal::NotAtShrine } => "The ancestors are called at a land's shrine, in its haven.".into(),
        Outcome::CannotRite { why: RiteRefusal::Unheard } => {
            "The dead fall silent when you speak. They will not hear one the Void sent back.".into()
        }
        Outcome::CannotRite { why: RiteRefusal::AlreadyJoined } => "Your voice is already in the rite. Wait for others to join it.".into(),
        Outcome::Communed { bloodlines } => format!(
            "You call on the ancestors. {bloodlines} of the {} bloodlines needed have joined; the rest have five minutes to answer (commune).",
            crate::content::ANCESTRAL_BLOODLINES
        ),
        Outcome::VaultUnsealed { share } => format!(
            "The voices of many bloods rise together, and the stone of the shrine gives way: the land's ancestral vault is open. Your share is {}. It takes its price from you: your strength, your rest and half your ectoplasm.",
            lot(*share)
        ),
        Outcome::AncestralDone { lifted } => format!(
            "The voices of many bloods rise together, and the land's dead are laid to rest ({lifted} lifted). It takes its price from you: your strength, your rest and half your ectoplasm."
        ),
        Outcome::RiteBegun => "You begin the rite. It needs a second voice: someone here must answer it soon.".into(),
        Outcome::RiteDone { with } => format!(
            "You answer {}'s rite. The ground eases, some of what was taken comes back, and a ward settles over the place.",
            name_of(game, *with),
        ),
        Outcome::RiteAnswered { by } => format!(
            "{} answers your rite. The ground eases, some of what was taken comes back, and a ward settles over the place.",
            name_of(game, *by),
        ),
        Outcome::CannotTend { target, why } => cannot_tend(name_of(game, *target), *why),
        Outcome::Tended { target, vigil } => format!(
            "You see to {} as they sleep. They can lie {} longer than they could alone.",
            name_of(game, *target),
            span(*vigil),
        ),
        Outcome::CannotTrade { why } => cannot_trade(game, viewer, *why),
        Outcome::NoGrave => "There is no grave here.".into(),
        Outcome::DugUp { owner, took } if *owner == viewer => format!(
            "You dig up your own grave and take back what was buried with you: {}. Whatever tied you to that life is broken. What it knew will come no faster to you now than to anyone.",
            pile(took),
        ),
        Outcome::DugUp { owner, took } => format!(
            "You dig up {}'s grave and take what was buried there: {}. It is robbery, and the land knows it.",
            name_of(game, *owner),
            pile(took),
        ),
        Outcome::Unearthed { fell, levels: 0 } => {
            format!("The grave had nothing of your {} left to take.", fell.name())
        }
        Outcome::Unearthed { fell, levels } => format!(
            "The grave keeps something of you all the same. Your {} falls by {levels}, and your Attunement rises by as much: less of the body, more of the spirit.",
            fell.name(),
        ),
        Outcome::GraveRobbed { by } => format!(
            "Something in you goes quiet. {} has dug up your grave, and the life that ended there is lost to you: what it knew will come no faster now than to anyone.",
            name_of(game, *by),
        ),
        Outcome::Hiring { reward, to } => format!(
            "You put up {} for whoever sees you safely to {}. The board holds it. Whoever takes the job must be standing with you (guard <your name>).",
            lot(*reward),
            place_name(game, *to),
        ),
        Outcome::Guarding { client, reward, to } => format!(
            "You take the job: see {} safely to {}, and {} is yours when you both stand there.",
            name_of(game, *client),
            place_name(game, *to),
            lot(*reward),
        ),
        Outcome::Guarded { by } => format!("{} has taken your escort job. Stay close.", name_of(game, *by)),
        Outcome::EscortOver { paid: true } => "You are where you were going, and your guard is paid.".into(),
        Outcome::EscortOver { paid: false } => "Your escort is over, unpaid. The reward waits for you at the board you put it up on.".into(),
        Outcome::EscortDone { client, reward: Some(reward) } => {
            format!("You have seen {} safely there. {} is yours.", name_of(game, *client), lot(*reward))
        }
        Outcome::EscortDone { client, reward: None } => format!("Your escort of {} has come to nothing. There is no pay.", name_of(game, *client)),
        Outcome::GuardLost => "Your guard is dead. The job is open again for anyone standing with you.".into(),
        Outcome::BountyPosted { on, reward } => format!(
            "You put {} on {}'s head. The board holds it for whoever kills them, and until someone does they can be struck anywhere but a haven.",
            lot(*reward),
            name_of(game, *on),
        ),
        Outcome::Hunted { reward } => format!("Word reaches you: there is a price on your head. {} to whoever kills you, and anyone may try, anywhere but a haven.", lot(*reward)),
        Outcome::BountyEarned { on, reward, at } => format!(
            "There was a price on {}'s head, and it is yours: {} waits for you at the board at {}. Killing for pay leaves its stain: the land's taint is on you for a while, and enough of it is a mark.",
            name_of(game, *on),
            lot(*reward),
            place_name(game, *at),
        ),
        Outcome::Posted { id, give, want } => {
            format!("You pin contract {} to the board: {} for {}. The board holds what you offered.", id.get(), lot(*give), lot(*want))
        }
        Outcome::Accepted { paid, got, .. } => format!("You pay {} and take {} from the board.", lot(*paid), lot(*got)),
        Outcome::Filled { id, by, earned } => format!(
            "{} has taken up your contract {}. {} is waiting for you at the board.",
            name_of(game, *by),
            id.get(),
            capitalise(&lot(*earned)),
        ),
        Outcome::Withdrew { id, back } => format!("You take contract {} down and have your {} back.", id.get(), lot(*back)),
        Outcome::Collected { spoils } => format!("You collect {} from the board.", pile(spoils)),
        Outcome::Took { spoils } => format!("You take {} from the ground.", pile(spoils)),
        Outcome::NothingToTake => "There is nothing lying here to take.".into(),
        Outcome::Asleep => "You are asleep. Wake first.".into(),
        Outcome::LayDown { .. } => "You settle down to sleep.".into(),
        Outcome::NotAsleep => "You are not asleep.".into(),
        Outcome::Woke { slept, rested, wasted } => woke(*slept, *rested, *wasted),
        Outcome::CannotRob { target, why } => cannot_rob(name_of(game, *target), *why),
        Outcome::Stole { target, spoils } => {
            format!("You go through {}'s pack and take {}.", name_of(game, *target), pile(spoils))
        }
        Outcome::Robbed => "Something stirs at the edge of your sleep. Your pack is lighter than it was.".into(),
        Outcome::StandingChanged { to: Standing::Marked, .. } => {
            "The land has marked you for what you have taken. Until it fades, your hauls are thin and anyone may challenge you in the wilds.".into()
        }
        Outcome::StandingChanged { to: Standing::Clean, .. } => "The land's mark on you has faded.".into(),
    }
}

/// What the viewer notices of someone else's action, if they are close
/// enough to see it.
fn witnessed(who: CharacterId, outcome: &Outcome, game: &Game, viewer: CharacterId, here: PlaceId) -> Option<String> {
    let actor = game.character(who)?;
    let name = actor.name();
    // A death is seen by everyone where the body falls, though the spirit
    // it leaves is not.
    if let Outcome::Died { by, place, .. } = outcome {
        return (*place == here).then(|| match by {
            Cause::Character(_) => format!("{name} dies. What they carried lies beside the body."),
            Cause::LongSleep => format!("{name} has slept too long and will not wake. What they carried lies where they lay."),
            Cause::Ascension => format!("{name} gives their life to the land. Nothing is left of them but a warmth in the air."),
            Cause::Creature(being) => {
                format!("{} kills {name}. What they carried lies beside the body.", capitalise(&being_name(game, *being, viewer)))
            }
        });
    }
    if !game.can_see(viewer, who) {
        return None;
    }
    match outcome {
        Outcome::Joined if actor.place() == here => Some(format!("{name} walks out of the tide, new to the shoreline.")),
        Outcome::Moved { from, to } if *to == here => {
            Some(format!("{name} arrives from {}.", place_name(game, *from)))
        }
        Outcome::Moved { from, to } if *from == here => {
            Some(format!("{name} leaves for {}.", place_name(game, *to)))
        }
        Outcome::BeganBreaking { faction, .. } if actor.place() == here => {
            Some(format!("{name} sets to breaking the marker of {faction}."))
        }
        Outcome::Claimed if actor.place() == here => Some(format!("{name} sets a boundary marker here.")),
        Outcome::Gathered { resource, .. } if actor.place() == here => {
            Some(format!("{name} gathers {}.", resource.name()))
        }
        Outcome::StandingChanged { to: Standing::Marked, .. } if actor.place() == here => {
            Some(format!("The land marks {name}."))
        }
        // A blow that lands on the viewer reaches them as their own `Hurt`.
        Outcome::Struck { target, .. } if actor.place() == here && *target != viewer => {
            Some(format!("{name} strikes {}.", name_of(game, *target)))
        }
        Outcome::HitCreature { being, .. } if actor.place() == here => {
            Some(format!("{name} strikes {}.", being_name(game, *being, viewer)))
        }
        Outcome::Slew { being } if actor.place() == here => {
            Some(format!("{name} brings down {}.", being_name(game, *being, viewer)))
        }
        Outcome::Mauled { by, .. } if actor.place() == here => {
            Some(format!("{} strikes {name}.", capitalise(&being_name(game, *by, viewer))))
        }
        Outcome::LandNamed { name: land } if actor.place() == here => Some(format!("{name} names this land {land}.")),
        Outcome::HouseNamed { name: house } if actor.place() == here => Some(format!("{name} names their house {house}.")),
        Outcome::RiteBegun if actor.place() == here => {
            Some(format!("{name} begins a rite over the ground here. It needs a second voice (rite)."))
        }
        Outcome::RiteDone { with } if actor.place() == here && *with != viewer => {
            Some(format!("{name} answers {}'s rite, and a ward settles over the place.", name_of(game, *with)))
        }
        Outcome::Tended { target, .. } if actor.place() == here => {
            Some(format!("{name} sees to {} as they sleep.", name_of(game, *target)))
        }
        Outcome::Posted { .. } if actor.place() == here => Some(format!("{name} pins a contract to the board.")),
        Outcome::Accepted { .. } if actor.place() == here => Some(format!("{name} takes a contract from the board.")),
        Outcome::Buried { target } if actor.place() == here => {
            Some(format!("{name} lays {}'s body in the ground.", name_of(game, *target)))
        }
        Outcome::Reborn { .. } | Outcome::Redeemed { .. } | Outcome::Faded { .. } if actor.place() == here => {
            Some(format!("{name} walks out of the tide, reborn."))
        }
        Outcome::Named { target } if actor.place() == here => {
            Some(format!("{name} speaks {}'s name over the stones.", name_of(game, *target)))
        }
        Outcome::LayDown { .. } if actor.place() == here => Some(format!("{name} settles down to sleep.")),
        Outcome::Woke { slept, .. } if actor.place() == here && slept.as_ticks() > 0 => {
            Some(format!("{name} wakes."))
        }
        Outcome::Stole { target, .. } if actor.place() == here => {
            Some(format!("{name} goes through {}'s pack.", name_of(game, *target)))
        }
        Outcome::Took { .. } if actor.place() == here => {
            Some(format!("{name} takes what was lying on the ground."))
        }
        _ => None,
    }
}

/// Describes the place the viewer is in.
pub fn place(game: &Game, viewer: CharacterId, now: Tick) -> String {
    let (Some(character), Some(here)) = (game.character(viewer), game.place_of(viewer)) else {
        return NOBODY.into();
    };
    let mut lines = Vec::new();
    lines.push(format!("{} [{}]", game.place_name(character.place()), here.safety.name()));
    lines.push(here.description.into());
    if character.is_spirit() {
        lines.push("You are a spirit. The living cannot see you, and the tide is nothing to you.".into());
    }
    let needed = crate::content::MEMORIES_TO_REDEEM;
    let practised = format!("Practised in the afterlife: level {} of {}.", character.best_practised(), character.afterlife_goal());
    match character.forgotten() {
        Some(forgotten) if forgotten.unborn => lines.push(format!("You have not lived yet. {practised}")),
        Some(forgotten) => lines.push(format!(
            "You are forgotten: {} of {needed} memories found, {} left awake.",
            forgotten.memories(),
            span(REDEMPTION_CLOCK.saturating_sub(forgotten.played)),
        )),
        None if character.is_spirit() => lines.push(practised),
        None => {}
    }
    if !character.is_spirit() && game.sign_at(character.place(), now) {
        lines.push("The dust here is stirred as if something unseen were pointing. The dead want you to notice this place.".into());
    }
    if let Some(biome) = game.hazard_for(character) {
        lines.push(biome.hazard().into());
    }
    if let Some(sign) = indicator(game, character.place()) {
        lines.push(sign.into());
    }
    if game.is_lit(character.place()) {
        lines.push("The air shimmers with spent spellwork: old writing shows plainly, and the moss is scorched pale.".into());
    }
    let zone = game.zone_at(character.place());
    if character.place() == zone.anchor() {
        if let Some(founder) = zone.founder() {
            let land = zone.name().map_or_else(|| "A land without a name yet".into(), String::from);
            let house = zone.house().map_or_else(String::new, |house| format!(" of House {house}"));
            let whose = if founder == viewer { "you".into() } else { format!("{}{house}", name_of(game, founder)) };
            lines.push(format!("{land}, founded by {whose}."));
        }
    }
    if game.era() != Era::Rebuilding {
        lines.push(format!("It is {}.", game.era().name()));
    }
    if let Some(faction) = game.factions().holding(character.place()) {
        let ours = if faction.has(viewer) { ", your faction" } else { "" };
        lines.push(format!("A boundary marker stands here: {}{ours} holds this ground.", faction.name));
        if faction.keep == character.place() {
            lines.push(format!("This house is the keep of {}.", faction.name));
        }
    } else if let Some(charter) = game.factions().all().iter().find(|charter| charter.keep == character.place() && !charter.is_formed()) {
        lines.push(format!("A charter lies open here: {}, {} signed.", charter.name, charter.signatories.len()));
    }
    for grave in game.graves_at(character.place()) {
        let whose = if grave.owner == viewer { "You lie".into() } else { format!("{} lies", name_of(game, grave.owner)) };
        lines.push(format!("{whose} buried here."));
    }
    let mood = game.balance().mood();
    if mood != Mood::Even {
        lines.push(format!("The world is {}.", mood.name()));
    }
    if zone.hall() == Some(character.place()) {
        let whose = zone.house().map_or_else(|| "this land".into(), |house| format!("House {house}"));
        let roof = if game.is_sheltered(character) { " Under its roof nobody can strike or rob you." } else { "" };
        lines.push(format!("The house of {whose} stands here.{roof}"));
    }
    if character.place() == zone.anchor() && !zone.shrine().is_empty() {
        let names: Vec<&str> = zone.shrine().iter().map(|epitaph| epitaph.name.as_str()).collect();
        lines.push(format!("Names cut in the stones: {}.", names.join(", ")));
    }
    if let Some(deposit) = &here.deposit {
        lines.push(format!(
            "The {} here is {} and looks {}.",
            deposit.resource.name(),
            abundance(deposit.node.stock(), deposit.node.capacity()),
            quality_name(deposit.node.quality()),
        ));
    }
    let others: Vec<String> = game
        .occupants(character.place())
        .iter()
        .filter(|&&id| id != viewer && game.can_see(viewer, id))
        .filter_map(|&id| game.character(id))
        // To a spirit, a sleeper is hardly there: an ethereal.
        .map(|other| match condition(other, now).map(|note| if character.is_spirit() && note == "asleep" { "an ethereal" } else { note }) {
            Some(note) => format!("{} ({note})", other.name()),
            None => other.name().into(),
        })
        .collect();
    if !others.is_empty() {
        lines.push(format!("Also here: {}.", others.join(", ")));
    }
    for (id, body) in game.bodies_at(character.place()) {
        lines.push(if id == viewer { "Your body lies here.".into() } else { format!("{}'s body lies here.", body.name()) });
    }
    if let Some(deposit) = here.deposit {
        if deposit.is_warded(now) {
            lines.push("A ward lies on this place: it yields only while it is pristine and at least half full.".into());
        } else if let Some(beginner) = deposit.rite_open(now).filter(|beginner| *beginner != viewer) {
            lines.push(format!("{} has begun a rite here. It needs a second voice (rite).", name_of(game, beginner)));
        }
    }
    // Ways that lead out of this land, or into one.
    let zone = game.zone_at(character.place());
    for exit in game.map().exits(character.place()).iter().filter(|exit| !zone.contains(exit.to)) {
        let beyond = game.zone_at(exit.to);
        lines.push(match beyond.founder() {
            Some(_) => format!(
                "The {} pass leads down into {}.",
                exit.label,
                beyond.name().map_or_else(|| "a land without a name".into(), String::from),
            ),
            None => format!("{} lies {}, where the lands meet.", place_name(game, exit.to), exit.label),
        });
    }
    let legends: Vec<String> = game
        .legends()
        .iter()
        .filter(|(_, _, land)| *land == character.place())
        .map(|&(who, deed, _)| format!("{}, who {}", name_of(game, who), deed_told(deed)))
        .collect();
    if !legends.is_empty() {
        lines.push(format!("Above the shrine the stars keep this land's legends: {}.", legends.join("; ")));
    }
    if game.lore_at(character.place()).is_some() {
        lines.push("Words are cut into a standing stone here (\"decipher\" to read them).".into());
    }
    if game.inscription_place(game.zone_index_of(character.place())) == Some(character.place()) {
        lines.push("A slab of old stone stands here, covered in a Ruin Inscription (\"decipher\" to read it).".into());
    }
    if Some(character.place()) == game.meeting_ground() && !game.shards().is_empty() {
        lines.push(monument(game));
    }
    for creature in game.creatures_at(character.place()) {
        lines.push(match creature.being.kind {
            CreatureKind::Lurker => format!("A lurker waits here, half in the water ({} health).", creature.health()),
            CreatureKind::Sentinel => format!("A sentinel bars the pass, taller than you and in no hurry ({} health).", creature.health()),
            CreatureKind::Grazer => format!(
                "A beast grazes here, wary but unafraid ({} health). It would give hides and meat to a hunter.",
                creature.health()
            ),
            CreatureKind::Behemoth => format!(
                "The Behemoth is here, and it has seen you ({} health). Blows land for a quarter for each bloodline that has struck it lately.",
                creature.health()
            ),
            kind @ (CreatureKind::Colossus | CreatureKind::Leviathan | CreatureKind::Overmind) => {
                let shard = game.shards().iter().find(|shard| shard.at == crate::shard::ShardAt::Guarded(creature.place));
                format!(
                    "{} guards {} here ({} health). It leaves be whoever leaves it be. Only {} together can bring it down.",
                    capitalise(&being_name(game, creature.being, viewer)),
                    shard.map_or("something", |shard| shard.biome.shard()),
                    creature.health(),
                    roles(kind),
                )
            }
            CreatureKind::BodyGuard => format!(
                "{} stands guard here ({} health).",
                capitalise(&being_name(game, creature.being, viewer)),
                creature.health(),
            ),
        });
    }
    for relic in game.relics_at(character.place()) {
        let tier = relic.tier();
        let article = if tier == RelicTier::Ancient { "An" } else { "A" };
        let whose = if relic.owner == viewer {
            "your own".into()
        } else if relic.owner == SPILT {
            "spilt from a broken vault".into()
        } else {
            format!("{}'s", name_of(game, relic.owner))
        };
        lines.push(if game.can_open(viewer, relic) {
            format!("{article} {} lies here, {whose}: {}.", tier.name(), pile(&relic.contents))
        } else {
            format!("{article} {} lies here, {whose}, sealed.", tier.name())
        });
    }
    let exits: Vec<String> = game
        .map()
        .exits(character.place())
        .iter()
        .map(|exit| match exit.passage {
            Passage::Open => exit.label.clone(),
            _ if game.is_lava(exit.to, now) => format!("{} (lava)", exit.label),
            _ if game.is_passable(&exit.passage, now) => format!("{} (clear)", exit.label),
            _ => format!("{} (under water)", exit.label),
        })
        .collect();
    lines.push(format!("Exits: {}.", exits.join(", ")));
    lines.join("\n")
}

/// Gives the numbers behind the deposit where the viewer stands and the
/// zone's health.
pub fn inspect(game: &Game, viewer: CharacterId) -> String {
    let Some(here) = game.place_of(viewer) else { return NOBODY.into() };
    let land = game.zone_at(game.character(viewer).map_or(game.anchor(), |you| you.place()));
    let zone = format!("{} vitality: {} of 100 ({}).", land.name().unwrap_or("Shoreline"), land.vitality(), land.health().name());
    match &here.deposit {
        Some(deposit) => format!(
            "{}: {} of {} left, {}.\nPressure {}% (wear {}%, bareness {}%).\n{zone}",
            capitalise(deposit.resource.name()),
            deposit.node.stock(),
            deposit.node.capacity(),
            quality_name(deposit.node.quality()),
            pressure_percent(&deposit.node),
            deposit.node.wear_percent(),
            deposit.node.bareness_percent(),
        ),
        None => format!("There is no deposit here.\n{zone}"),
    }
}

/// Lists the viewer's skills and attributes.
pub fn stats(game: &Game, viewer: CharacterId) -> String {
    let Some(character) = game.character(viewer) else { return NOBODY.into() };
    let mut lines = Vec::new();
    lines.push("Skills".into());
    for skill in SkillKind::ALL {
        lines.push(format!("  {:<11}{:>3}", capitalise(skill.name()), character.skill(skill).level()));
    }
    let (combat, trade) = character.skill_points();
    lines.push(format!(
        "  Points: combat {combat} of {}, professions {trade} of {}",
        crate::content::COMBAT_SKILL_CAP,
        crate::content::PROFESSION_SKILL_CAP
    ));
    lines.push("Attributes".into());
    for attribute in Attribute::ALL {
        lines.push(format!("  {:<11}{:>3}", attribute.name(), character.attribute(attribute).level()));
    }
    let began = match character.kept() {
        0 => String::new(),
        kept => format!("  (began with {kept}% of the last)"),
    };
    lines.push(format!("Essence      {} of {}", character.essence(), character.essence_capacity()));
    lines.push(format!("Resolve      {}{}", character.resolve(), if character.resolve() >= crate::content::RALLY_COST { " (enough to rally)" } else { "" }));
    lines.push(format!(
        "Stamina      {}{}",
        character.stamina(),
        if character.stamina() < crate::content::SPENT_BELOW { " (spent: every way takes twice as long; rest)" } else { "" }
    ));
    if character.thirst() > 0 {
        lines.push(format!("Thirst       {} (stamina cannot rise above {} until you drink at a haven)", character.thirst(), 100 - character.thirst()));
    }
    lines.push(format!(
        "Fortitude    {}{}",
        character.fortitude(),
        if character.is_mad() { " (mad: your hands shake and your aim wanders)" } else { "" }
    ));
    lines.push(match character.class() {
        Some(class) => format!("Class        {} (earned by how this life is lived)", class.name()),
        None => "Class        none yet: titles come with how a life is lived".into(),
    });
    let [first, second] = character.bloodline().leanings();
    lines.push(format!(
        "Bloodline    {} (learns {} and {} faster)",
        game.bloodline_name(character.bloodline()),
        first.name(),
        second.name(),
    ));
    let ((gift, gives), (wound, costs)) = (character.bloodline().passive(), character.bloodline().wound());
    lines.push(format!("Gift         {gift}: {gives}"));
    lines.push(format!("Wound        {wound}: {costs}"));
    lines.push(format!("Life         {:>3}{began}", character.life()));
    lines.push(format!("Ectoplasm    {:>3}  ({})", character.ectoplasm(), character.spirit_tier().name()));
    lines.push(format!("Health       {:>3} of {}", character.health(), character.max_health()));
    lines.push(format!("Carrying     {} of {}", character.carried_total(), character.capacity()));
    lines.push(format!("Rested       {:>3}", character.rested()));
    let standing = match character.standing() {
        Standing::Clean => "clean",
        Standing::Marked => "marked",
    };
    lines.push(format!("Taint        {:>3}  ({standing})", character.taint()));
    lines.join("\n")
}

/// Lists what the viewer carries.
pub fn pack(game: &Game, viewer: CharacterId) -> String {
    let Some(character) = game.character(viewer) else { return NOBODY.into() };
    let carried = Resource::ALL.map(|resource| character.carried(resource));
    let mut said = if carried.iter().all(|&amount| amount == 0) {
        String::from("You carry nothing.")
    } else {
        format!("You carry: {}.", pile(&carried))
    };
    if character.is_burdened() {
        said.push_str(&format!(
            " It is more than the {} you can carry without strain: every way out of the wild tires you twice over.",
            character.capacity()
        ));
    }
    let gear: Vec<String> =
        character.kit().iter().map(|worn| format!("a {}{} ({} uses left)", if worn.tuned { "soul-bound " } else { "" }, worn.gear.name(), worn.left)).collect();
    if !gear.is_empty() {
        said.push_str(&format!(" Gear: {}.", gear.join(", ")));
    }
    said
}

/// Amounts by resource, in pack order, as "12 heavy ore, 4 kelp".
fn pile(amounts: &[u64; Resource::ALL.len()]) -> String {
    let parts: Vec<String> = Resource::ALL
        .into_iter()
        .zip(amounts)
        .filter(|&(_, &amount)| amount > 0)
        .map(|(resource, amount)| format!("{amount} {}", resource.name()))
        .collect();
    parts.join(", ")
}

/// How long `viewer` has been awake as a forgotten spirit.
fn played(game: &Game, viewer: CharacterId) -> Duration {
    game.character(viewer).and_then(|you| you.forgotten()).map_or(Duration::ZERO, |forgotten| forgotten.played)
}

/// What the land itself shows of its state, with no one to say so (design
/// doc 9.1, ecosystem indicators): its dead weighing on it, or its ground
/// worked out.
fn indicator(game: &Game, place: PlaceId) -> Option<&'static str> {
    use crate::biome::Biome;
    let zone = game.zone_at(place);
    if zone.corruption() >= crate::content::INDICATOR_CORRUPTION {
        return Some(match zone.biome().unwrap_or_default() {
            Biome::Shoreline => "The tide pools here run red and muddy. Too many have died in this land.",
            Biome::Volcanic => "The vents smoke black, and the mountain grumbles. Too many have died in this land.",
            Biome::Caverns => "The crystal in the walls has dimmed. Too many have died in this land.",
            Biome::Wetlands => "The still pools show no stars tonight, only faces. Too many have died in this land.",
            Biome::SaltFlats => "The salt is stained grey, and the wind smells of iron. Too many have died in this land.",
            Biome::Forest => "The glowing fungus has gone dark in patches. Too many have died in this land.",
        });
    }
    (zone.health() == crate::types::Health::Collapsed)
        .then_some("Everything that grows or can be worked here looks spent. Something is taking too much from this land.")
}

/// A legendary deed, as it follows "who".
fn deed_told(deed: crate::Deed) -> String {
    match deed {
        crate::Deed::SlewBehemoth => "brought down the Behemoth".into(),
        crate::Deed::SlewGuardian(biome) => format!("brought down the guardian of {}", biome.shard()),
        crate::Deed::SetShard(biome) => format!("set {} into the monument", biome.shard()),
        crate::Deed::BoundShard(biome) => format!("bound themselves to {}", biome.shard()),
        crate::Deed::Ascended => "gave their life to bless the land".into(),
    }
}

/// The monument on the Meeting Ground: the relic's shards, and its keepers.
fn monument(game: &Game) -> String {
    use crate::shard::ShardAt;
    let set = game.shards().iter().filter(|shard| shard.at == ShardAt::Set).count();
    let bound = game.shards().iter().filter(|shard| matches!(shard.at, ShardAt::Bound(_))).count();
    let mut told = format!(
        "The monument stands here, with room for {} shards of the relic: {set} set, {bound} bound to a protector. When every shard is set or bound, the relic is whole (\"set\" sets the one you hold).",
        game.shards().len()
    );
    if game.in_paradox() {
        told.push_str(" The relic is whole, and the world is in the Paradox State.");
    }
    let keepers: Vec<String> =
        game.keepers().iter().map(|&(who, biome)| format!("{}, who set {}", name_of(game, who), biome.shard())).collect();
    if !keepers.is_empty() {
        told.push_str(&format!(" Statues stand for its keepers: {}.", keepers.join("; ")));
    }
    told
}

/// The bloodlines a guardian needs, as "Stone, Ash and Lunar".
fn roles(kind: CreatureKind) -> String {
    let names: Vec<String> = kind.roles().iter().map(|blood| capitalise(blood.key())).collect();
    match names.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    }
}

/// What to call a creature, as it would follow "you strike".
fn being_name(game: &Game, being: Being, viewer: CharacterId) -> String {
    match (being.kind, being.of) {
        (CreatureKind::Lurker, _) => "the lurker".into(),
        (CreatureKind::Sentinel, _) => "the sentinel".into(),
        (CreatureKind::Behemoth, _) => "the Behemoth".into(),
        (CreatureKind::Colossus, _) => "the Tectonic Colossus".into(),
        (CreatureKind::Leviathan, _) => "the Leviathan of the Deep".into(),
        (CreatureKind::Overmind, _) => "the Fungal Overmind".into(),
        (CreatureKind::Grazer, _) => "the grazing beast".into(),
        (CreatureKind::BodyGuard, Some(owner)) if owner == viewer => "your own body".into(),
        (CreatureKind::BodyGuard, Some(owner)) => format!("{}'s body", name_of(game, owner)),
        (CreatureKind::BodyGuard, None) => "a risen body".into(),
    }
}

/// The anchor of the territory `viewer` belongs to, where their lives begin.
fn home_of(game: &Game, viewer: CharacterId) -> PlaceId {
    game.character(viewer).map_or(game.anchor(), |you| you.home())
}

/// The anchor of the territory `viewer` is standing in.
fn anchor_near(game: &Game, viewer: CharacterId) -> PlaceId {
    game.zone_of(viewer).map_or(game.anchor(), |zone| zone.anchor())
}

fn name_of(game: &Game, who: CharacterId) -> &str {
    game.character(who).map_or("someone", |character| character.name())
}

/// What a land is called: its name, or its founder's, or nothing much.
fn land_name(game: &Game, anchor: PlaceId) -> String {
    let zone = game.zone_at(anchor);
    match (zone.name(), zone.founder()) {
        (Some(name), _) => name.into(),
        (None, Some(founder)) => format!("{}'s land", name_of(game, founder)),
        (None, None) => "the old shoreline".into(),
    }
}

/// An offer, as the thing offered.
const fn offer(dealing: Dealing) -> &'static str {
    match dealing {
        Dealing::Ally => "an alliance",
        Dealing::Truce => "a truce",
        Dealing::War => "war",
    }
}

/// News of what two lands have become to each other, with what it
/// means for the one hearing it.
fn pact_news(game: &Game, by: PlaceId, with: PlaceId, dealt: Dealt) -> String {
    let (by, with) = (land_name(game, by), land_name(game, with));
    match dealt {
        Dealt::Allied => format!(
            "{by} and {with} are allies. The sentinel in each land's pass will let the other's people by."
        ),
        Dealt::AtWar => format!(
            "{by} has declared war on {with}. Their people may strike each other anywhere but a haven, and every death on either side will sicken both lands."
        ),
        Dealt::Peace => format!("{by} and {with} have made a truce. The war between them is over."),
        Dealt::Parted => format!("{by} has left its alliance with {with}. The sentinels will not know each other's people now."),
        Dealt::Offered => format!("{by} has made {with} an offer."),
    }
}

/// What everyone is told when one era gives way to another.
const fn era_changed(to: Era) -> &'static str {
    match to {
        Era::Rebuilding => "The Era of Rebuilding begins. The lands are well and nobody is at war: what is built now costs a quarter less, and every founder takes twice the share of the trade at their board.",
        Era::Conflict => "The Era of Conflict begins. The lands are over-worked or at war. Every blow struck teaches twice what it did, and anyone outside their own land can be struck down anywhere but a haven.",
        Era::VoidConsumption => "The Void Consumption begins. The lands are failing everywhere. Whatever is put down in the wild is back before the blood is dry, anyone outside their own land is fair game, a haven shelters only its own people, and the dead walk where the living can see them, learning fast and drawing from the land.",
    }
}

/// What everyone hears of the Behemoth.
fn behemoth_news(game: &Game, place: PlaceId, news: BehemothNews) -> String {
    let land = land_name(game, game.zone_at(place).anchor());
    match news {
        BehemothNews::Risen => format!(
            "The Void has made a Behemoth. It walks {land}, near {}. It will take people of many bloodlines together to bring it down.",
            place_name(game, place)
        ),
        BehemothNews::Fed => format!("The Behemoth has ended a life in {land}, and is the stronger for it. Every land feels it."),
        BehemothNews::Fell => format!("The Behemoth has fallen in {land}, and that land breathes again."),
    }
}

/// What everyone is told when the world itself changes.
const fn mood_changed(to: Mood) -> &'static str {
    match to {
        Mood::Parched => "There has been too much peace. The springs have failed and the fields are waste. Nothing taken from the ground comes back now, and the creatures of the wild are dying where they lie.",
        Mood::Dry => "The world is going still. Water runs thin, and what is taken from the ground comes back slowly.",
        Mood::Even => "The world settles. Water runs as it should, and the weather is only weather.",
        Mood::Restless => "The world is restless with war. The rivers are loud, the tide comes harder, and storms will take their share from the ground and from anyone caught in the open. Whatever lives out there is quicker to anger.",
        Mood::Raging => "There has been too much war. The rivers are in flood, the mountains smoke, and the storms will leave little standing.",
    }
}

fn cannot_deal(why: PactRefusal) -> &'static str {
    match why {
        PactRefusal::NotFounder => "Only the founder of a land speaks for it, and you did not found yours.",
        PactRefusal::NotOnMeetingGround => "Lands deal with each other on the Meeting Ground and nowhere else. It lies beyond the pass.",
        PactRefusal::NoSuchLand => "No land goes by that name, and no founder either.",
        PactRefusal::OwnLand => "That is your own land.",
        PactRefusal::AtWar => "You are at war with them. There must be a truce first.",
        PactRefusal::AlreadyAllied => "You are allies already.",
        PactRefusal::AlreadyAtWar => "You are at war with them already.",
        PactRefusal::NoPact => "There is nothing between your lands to end.",
    }
}

/// The one thing most worth knowing about someone at a glance.
pub fn condition(character: &crate::Character, now: Tick) -> Option<&'static str> {
    if character.is_spirit() {
        Some("spirit")
    } else if character.is_asleep(now) {
        Some("asleep")
    } else if character.standing() == Standing::Marked {
        Some("marked")
    } else {
        None
    }
}

/// What a character is told on dying, which depends on how their spirit
/// stands to the body.
fn died(game: &Game, killer: &str) -> String {
    let onward = match game.river() {
        Some(_) => "Your spirit is carried to the River of Souls, where every soul enters the afterlife.",
        None => "Your spirit is carried off to the haven.",
    };
    format!(
        "{killer} has killed you. What you carried lies beside your body, and there is no going back to either: \
         that life is over. {onward} Practise there until you have come far enough to live again, somewhere else, as someone new."
    )
}

/// World time as `h:mm:ss`, without the tide.
fn time_of_day(now: Tick) -> String {
    let seconds = now.get();
    format!("{}:{:02}:{:02}", seconds / 3_600, seconds / 60 % 60, seconds % 60)
}

fn woke(slept: Duration, rested: u32, wasted: u32) -> String {
    if slept.as_ticks() == 0 {
        return "You are on your feet again before sleep comes.".into();
    }
    let how = match rested {
        90.. => "well rested",
        40..=89 => "somewhat rested",
        _ => "still tired",
    };
    let woke = format!("You wake after {}, {how}.", span(slept));
    if wasted == 0 {
        woke
    } else {
        format!("{woke} You have lain too long. Your body has wasted, though it will remember its strength faster than it first learned it.")
    }
}

/// A length of time in its two largest units: "3 days 4 hours".
fn span(time: Duration) -> String {
    const UNITS: [(u64, &str); 4] = [(86_400, "day"), (3_600, "hour"), (60, "minute"), (1, "second")];
    let mut left = time.as_ticks();
    let mut parts: Vec<String> = Vec::new();
    for (size, name) in UNITS {
        let count = left / size;
        left %= size;
        if count > 0 && parts.len() < 2 {
            parts.push(format!("{count} {name}{}", if count == 1 { "" } else { "s" }));
        }
    }
    if parts.is_empty() {
        "no time".into()
    } else {
        parts.join(" ")
    }
}

fn cannot_rob(name: &str, why: RobRefusal) -> String {
    match why {
        RobRefusal::Yourself => "Your pack is already yours.".into(),
        RobRefusal::NotHere => format!("{name} is not here."),
        RobRefusal::Awake => format!("{name} is awake."),
        RobRefusal::Haven => "Sleepers are safe here.".into(),
        RobRefusal::NothingToSteal => format!("{name} carries nothing."),
    }
}

/// The Contract Board as someone standing at it reads it.
pub fn board(game: &Game, viewer: CharacterId) -> String {
    let Some(character) = game.character(viewer) else { return NOBODY.into() };
    let zone = game.zone_at(character.place());
    if character.place() != zone.anchor() {
        return cannot_trade(game, viewer, TradeRefusal::NotAtBoard);
    }
    let mut lines: Vec<String> = zone
        .board()
        .contracts()
        .iter()
        .map(|contract| {
            let whose = if contract.by == viewer { "yours".into() } else { format!("from {}", name_of(game, contract.by)) };
            format!("  {}: {} for {} ({whose})", contract.id.get(), lot(contract.give), lot(contract.want))
        })
        .collect();
    lines.insert(0, if lines.is_empty() { "The Contract Board is bare.".into() } else { "The Contract Board:".into() });
    let hunted: Vec<String> = zone
        .board()
        .bounties()
        .iter()
        .map(|bounty| {
            let marked = game.character(bounty.on).is_some_and(|on| on.standing() == Standing::Marked);
            let newcomer = game.character(bounty.on).is_some_and(crate::Character::is_newcomer);
            let note = match (marked, newcomer) {
                (true, _) => ", marked",
                (false, true) => ", a newcomer: the land will mark whoever takes this",
                (false, false) => "",
            };
            format!("  {} for the death of {}{note}", lot(bounty.reward), name_of(game, bounty.on))
        })
        .collect();
    if !hunted.is_empty() {
        lines.push("Bounties:".into());
        lines.extend(hunted);
    }
    let wanted: Vec<String> = game
        .escorts()
        .iter()
        .filter(|job| job.posted_at == zone.anchor() && job.guard.is_none())
        .map(|job| format!("  {} wants seeing safely to {}: {}", name_of(game, job.client), place_name(game, job.to), lot(job.reward)))
        .collect();
    if !wanted.is_empty() {
        lines.push("Escorts wanted:".into());
        lines.extend(wanted);
    }
    let orders: Vec<String> = game
        .orders()
        .iter()
        .map(|order| {
            format!(
                "  {}: {} wanted at {}, paying {} (from {})",
                order.id.get(),
                lot(order.want),
                place_name(game, order.keep),
                lot(order.pay),
                name_of(game, order.by)
            )
        })
        .collect();
    if !orders.is_empty() {
        lines.push("Supply orders (\"supply <number>\" at the keep):".into());
        lines.extend(orders);
    }
    let cleansing: Vec<String> = game
        .cleansings()
        .iter()
        .filter(|cleansing| cleansing.land == zone.anchor())
        .map(|cleansing| format!("  {}: {} for lifting this land's corruption, shared by the rite's voices", cleansing.id.get(), lot(cleansing.reward)))
        .collect();
    if !cleansing.is_empty() {
        lines.push("Cleansing wanted:".into());
        lines.extend(cleansing);
    }
    let owed = zone.board().owed_to(viewer);
    if owed.iter().any(|&amount| amount > 0) {
        lines.push(format!("Waiting for you to collect: {}.", pile(&owed)));
    }
    lines.join("\n")
}

/// An amount of something, as "30 kelp".
fn cannot_barter(why: crate::market::BarterRefusal) -> &'static str {
    use crate::market::BarterRefusal;
    match why {
        BarterRefusal::NoMarket => "There is no market here. Every land's haven has one.",
        BarterRefusal::DoNotHave => "You do not carry that much.",
        BarterRefusal::Pointless => "That is no trade at all.",
        BarterRefusal::NotEnough => "The market would not give you even one for that. Offer more, or want something cheaper here.",
    }
}

/// What the market where `viewer` stands pays and asks, good by good.
pub fn market(game: &Game, viewer: CharacterId) -> String {
    let Some(character) = game.character(viewer) else { return NOBODY.into() };
    let zone = game.zone_at(character.place());
    if character.place() != zone.anchor() {
        return cannot_barter(crate::market::BarterRefusal::NoMarket).into();
    }
    let market = game.market_at(character.place());
    let mut lines = alloc::vec![String::from("The market (what the next one is worth: a common good at home is worth 1. The market keeps a tenth of what it pays):")];
    for resource in Resource::ALL {
        let worth = market.price(resource);
        let note = if market.yields(resource) { ", of this land" } else { "" };
        lines.push(format!(
            "  {}: {}.{:02} ({} here{note})",
            resource.name(),
            worth / 100,
            worth % 100,
            market.stock(resource)
        ));
    }
    lines.push("\"barter 50 ore for iron\" sells a lot for as much of another good as it pays.".into());
    lines.push("\"lock\" and \"unlock\", as founder, close your house to all but those you \"key\" (and \"unkey\").".into());
    lines.push("\"tunnel north\", in the caverns beside a lair, digs past it to the open ground beyond, for everyone.".into());
    lines.push("\"caravan\", at your haven with 100 goods or more, sets out for another land's market: it pays a quarter more, but you are fair game on the road.".into());
    lines.join("\n")
}

fn lot(lot: Lot) -> String {
    format!("{} {}", lot.amount, lot.resource.name())
}

fn cannot_swear(why: FactionRefusal) -> &'static str {
    match why {
        FactionRefusal::NotAtAHouse => "A charter is opened in a house, and nowhere else.",
        FactionRefusal::NoScroll => "A charter is written on a Charter Scroll: you need 20 driftwood to make one.",
        FactionRefusal::NotAtKeep => "That is done at the faction's keep, the house its charter was opened in.",
        FactionRefusal::NoSuchCharter => "There is no charter of that name.",
        FactionRefusal::Sworn => "You are sworn to a faction already, or have signed a charter. Forsake it first.",
        FactionRefusal::Oathbreaker => "You broke an oath. Nobody will take yours yet.",
        FactionRefusal::Name(_) => "That name will not do: it is taken, or too short, too long or not made of words.",
        FactionRefusal::NotSworn => "You are sworn to no faction.",
        FactionRefusal::NotFormed => "Your charter has not been signed by enough yet.",
        FactionRefusal::CannotHoldHere => "A marker cannot stand here: not in a haven, a lair or a house.",
        FactionRefusal::Held => "A faction holds this ground already.",
        FactionRefusal::VaultShort => "The vault cannot pay for a marker.",
        FactionRefusal::NothingToGive => "You are not carrying that much.",
        FactionRefusal::NothingToBreak => "No faction holds this ground.",
        FactionRefusal::OwnMarker => "That is your own faction's marker.",
        FactionRefusal::AlreadyBreaking => "Someone is breaking this marker already.",
        FactionRefusal::KeepHolds => "A keep holds outside the siege window. It opens for the last two hours of every day.",
        FactionRefusal::TooFewBesiegers => {
            "A keep is besieged by people of three bloodlines standing at it together, none sworn to it. Bring others."
        }
    }
}

/// What a faction's member hears of it.
fn faction_news(game: &Game, faction: &str, news: FactionNews, viewer: CharacterId) -> Option<String> {
    let who = |id: CharacterId| if id == viewer { String::from("You") } else { String::from(name_of(game, id)) };
    Some(match news {
        FactionNews::Formed => format!("Enough have signed. {faction} is a faction now, and its keep is held."),
        FactionNews::Joined(member) if member == viewer => return None,
        FactionNews::Joined(member) => format!("{} swears to {faction}.", name_of(game, member)),
        FactionNews::Left(member) if member == viewer => return None,
        FactionNews::Left(member) => format!("{} has broken their oath to {faction}. You may strike them for it.", name_of(game, member)),
        FactionNews::Claimed(place) => format!("{faction} holds {} now.", place_name(game, place)),
        FactionNews::Trespass { who: stranger, place } => {
            format!("{} has come onto {faction}'s ground at {}.", name_of(game, stranger), place_name(game, place))
        }
        FactionNews::Breaking { who: breaker, place } if breaker == viewer => {
            let _ = place;
            return None;
        }
        FactionNews::Breaking { who: breaker, place } => {
            format!("{} is breaking {faction}'s marker at {}.", name_of(game, breaker), place_name(game, place))
        }
        FactionNews::MarkerBroken { by, place } => {
            format!("{} broke {faction}'s marker at {}. That ground is nobody's.", who(by), place_name(game, place))
        }
        FactionNews::UpkeepPaid { amount } => format!("{faction}'s vault pays {amount} ore for its markers."),
        FactionNews::Dissolved(Dissolution::Exhausted) => format!(
            "{faction}'s vault could not pay for its markers. The faction is no more; half the vault spills at its keep, and nobody will take your oath for a week."
        ),
        FactionNews::Dissolved(Dissolution::Betrayed(traitor)) if traitor == viewer => return None,
        FactionNews::Dissolved(Dissolution::Betrayed(traitor)) => format!(
            "{} has betrayed {faction}, and it is no more. Half the vault spills at its keep. You may strike them for it.",
            name_of(game, traitor)
        ),
        FactionNews::Dissolved(Dissolution::Broken(by)) => format!(
            "{} broke the marker at {faction}'s keep, and the faction is no more. Half the vault spills there, and nobody will take your oath for a week.",
            who(by)
        ),
    })
}

/// The most lines of a land's history the `history` view shows.
const HISTORY_SHOWN: usize = 20;

/// The latest of the viewer's land's history.
pub fn history(game: &Game, viewer: CharacterId) -> String {
    use crate::zone::Chronicle;
    let Some(character) = game.character(viewer) else { return NOBODY.into() };
    let land = game.zone_at(character.home());
    let entries = land.history();
    if entries.is_empty() {
        return "Nothing has happened in your land yet that anyone remembers.".into();
    }
    let skip = entries.len().saturating_sub(HISTORY_SHOWN);
    let mut lines = alloc::vec![format!("The history of {}:", land_name(game, land.anchor()))];
    for entry in &entries[skip..] {
        let line = match entry.what {
            Chronicle::Raised => "the house was raised".into(),
            Chronicle::Ruined => "the house fell to ruin, forgotten".into(),
            Chronicle::Born { who, life: 1 } => format!("{} was born", name_of(game, who)),
            Chronicle::Born { who, life } => format!("{} was born again, life {life}", name_of(game, who)),
            Chronicle::Died { who, by: Cause::Character(killer) } => format!("{} was killed by {}", name_of(game, who), name_of(game, killer)),
            Chronicle::Died { who, by: Cause::Creature(being) } => {
                format!("{} was killed by {}", name_of(game, who), being_name(game, being, viewer))
            }
            Chronicle::Died { who, by: Cause::LongSleep } => format!("{} slept too long and did not wake", name_of(game, who)),
            Chronicle::Died { who, by: Cause::Ascension } => format!("{} gave their life to bless the land", name_of(game, who)),
            Chronicle::Revelation => "the relic was made whole, and the Paradox State began".into(),
            Chronicle::Erupted => "its mountain erupted".into(),
            Chronicle::Met { other } => format!("its people met the people of {} for the first time", land_name(game, other)),
            Chronicle::Faded { who } => format!("{} faded, and their name is on the shrine", name_of(game, who)),
        };
        lines.push(format!("  {}: {line}", clock(entry.at)));
    }
    lines.join("\n")
}

/// How a faction stands, as one of its members sees it.
pub fn faction(game: &Game, viewer: CharacterId) -> String {
    let Some(faction) = game.factions().of(viewer) else {
        return match game.factions().oathbreaker(viewer) {
            Some(broken) => format!("You are sworn to no faction. You broke an oath; nobody will take yours until {}.", clock(broken.until)),
            None => "You are sworn to no faction.".into(),
        };
    };
    let names: Vec<&str> = faction.members.iter().map(|&member| name_of(game, member)).collect();
    let mut lines = Vec::new();
    if faction.is_formed() {
        lines.push(format!("You are sworn to {}, whose keep is {}.", faction.name, place_name(game, faction.keep)));
        lines.push(format!("Sworn: {}.", names.join(", ")));
        let held: Vec<&str> = faction.claims.iter().map(|claim| place_name(game, claim.place)).collect();
        lines.push(format!("It holds {}.", held.join(", ")));
        lines.push(format!(
            "The vault holds {}. It owes {} {} at {}.",
            pile(&faction.vault),
            faction.upkeep(),
            crate::content::UPKEEP_PER_CLAIM.0.name(),
            clock(faction.upkeep_due)
        ));
    } else {
        lines.push(format!(
            "You have signed the charter of {}, at {}: {} signed, of {} bloodlines. It needs five, of three.",
            faction.name,
            place_name(game, faction.keep),
            faction.signatories.len(),
            faction.bloodlines()
        ));
        lines.push(format!("Signed: {}.", names.join(", ")));
    }
    lines.join("\n")
}

fn cannot_found(why: FoundRefusal) -> String {
    use eq_naming::Problem;
    match why {
        FoundRefusal::NotFounder => "Only the founder of a land can do that, and you did not found yours.".into(),
        FoundRefusal::AlreadyNamed => "It has its name already. Names are for good.".into(),
        FoundRefusal::AlreadyHere => "Someone of that name is already in the world.".into(),
        FoundRefusal::NotKin => "Nobody of your land goes by that name.".into(),
        FoundRefusal::TooManyInvites => "You have as many invitations waiting as a founder may.".into(),
        FoundRefusal::CannotStandHere => {
            "A house is raised in your own land, somewhere that is not a haven already and is nothing's lair.".into()
        }
        FoundRefusal::HouseStands => "Your land has its house already.".into(),
        FoundRefusal::CannotAfford => "A house takes 40 driftwood and 20 ore (a quarter less in the Era of Rebuilding), and you are not carrying that.".into(),
        FoundRefusal::Name(Problem::TooShort) => "That name is too short.".into(),
        FoundRefusal::Name(Problem::TooLong) => "That name is too long.".into(),
        FoundRefusal::Name(Problem::BadCharacter(bad)) => {
            format!("A name is made of letters, apostrophes and hyphens. \"{bad}\" is none of those.")
        }
        FoundRefusal::Name(Problem::Blocked) => "This world will not carry that name.".into(),
        FoundRefusal::Name(Problem::Taken) => "That name is already taken.".into(),
    }
}

fn cannot_tend(name: &str, why: TendRefusal) -> String {
    match why {
        TendRefusal::Yourself => "You cannot keep vigil over yourself.".into(),
        TendRefusal::NotHere => format!("{name} is not here."),
        TendRefusal::Awake => format!("{name} is awake and needs no tending."),
        TendRefusal::Enough => format!("{name} has been tended as much as tending can help."),
    }
}

fn cannot_trade(game: &Game, viewer: CharacterId, why: TradeRefusal) -> String {
    match why {
        TradeRefusal::NotAtBoard => format!("The Contract Board is at {}.", place_name(game, anchor_near(game, viewer))),
        TradeRefusal::NoSuchContract => "There is no contract with that number on the board.".into(),
        TradeRefusal::CannotPay => "You do not carry enough for that.".into(),
        TradeRefusal::YourOwn => "That contract is your own. Withdraw it if you want it back.".into(),
        TradeRefusal::NotYours => "That contract is not yours to take down.".into(),
        TradeRefusal::TooMany => "You have as many contracts up as one person may.".into(),
        TradeRefusal::Empty => "A contract has to offer something and ask something.".into(),
        TradeRefusal::NothingOwed => "The board holds nothing for you.".into(),
        TradeRefusal::AlreadyHiring => "You have asked for an escort already. Dismiss it first (dismiss).".into(),
        TradeRefusal::NotHiring => "There is no escort job there to take or give up.".into(),
        TradeRefusal::NoSuchPlace => "An escort is to another land, by its name or its founder's, or to the Meeting Ground (\"ground\").".into(),
        TradeRefusal::OnYourself => "Nobody puts a price on their own head.".into(),
        TradeRefusal::TooLittle(least) => format!("A price on that head has to be at least {least}. Newcomers cost more than they are worth."),
        TradeRefusal::NoFaction => "Only someone sworn to a formed faction puts up a supply order: the goods go to its keep.".into(),
        TradeRefusal::NotRefined => "A supply order is for refined goods: iron, planks or rope.".into(),
        TradeRefusal::NotAtKeep => "An order is delivered at the keep it is for.".into(),
        TradeRefusal::NothingToCleanse => "This land carries no corruption to lift.".into(),
    }
}

fn cannot_attack(name: &str, why: Refusal) -> String {
    match why {
        Refusal::Yourself => "You think better of it.".into(),
        Refusal::NotHere => format!("{name} is not here."),
        Refusal::Haven => "Nobody can be harmed here.".into(),
        Refusal::Unmarked => {
            format!("{name} carries no mark. Out here you may only challenge those the land has marked.")
        }
    }
}

/// World time and the state of the tide, for a prompt.
pub fn clock(now: Tick) -> String {
    let tide = if TIDE.is_within(now, LOW_TIDE) { "low tide" } else { "high tide" };
    format!("{} {tide}", time_of_day(now))
}

fn place_name(game: &Game, id: PlaceId) -> &str {
    game.place_name(id)
}

fn deposit_changed(resource: Resource, from: Quality, to: Quality) -> String {
    let name = resource.name();
    if to < from {
        return format!("The {name} here has recovered. It looks {} again.", quality_name(to));
    }
    match to {
        Quality::Healthy => format!("The {name} here is starting to show the work done on it."),
        Quality::Worn => format!("The {name} here is worn. What is taken now is poorer for it."),
        _ => format!("The {name} here is stripped. There is little of worth left to take."),
    }
}

const fn vitality_changed(from: Health, to: Health) -> &'static str {
    match (from, to) {
        (_, Health::Collapsed) => {
            "The shoreline is failing. The water smells wrong and nothing grows back as it should."
        }
        (Health::Peak, _) => "The shoreline feels less alive than it did.",
        (_, Health::Balanced) => "The shoreline is steadying.",
        (_, Health::Peak) => "The shoreline is thriving again.",
    }
}

const fn quality_name(quality: Quality) -> &'static str {
    match quality {
        Quality::Pristine => "pristine",
        Quality::Healthy => "healthy",
        Quality::Worn => "worn",
        Quality::Depleted => "stripped",
    }
}

const fn abundance(stock: u32, capacity: u32) -> &'static str {
    if stock < MIN_WORKABLE_STOCK {
        "all but gone"
    } else if stock * 3 >= capacity * 2 {
        "plentiful"
    } else if stock * 3 >= capacity {
        "thinning"
    } else {
        "sparse"
    }
}

fn capitalise(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// How the crossing at `place` is told: the tide on the shoreline, and
/// each biome's own cycle elsewhere.
fn crossing_at(game: &Game, place: eq_world_graph::PlaceId) -> (&'static str, &'static str, &'static str) {
    game.zone_at(place).biome().unwrap_or_default().crossing()
}

/// A crossing's reason for being shut, without its advice: "under water".
fn shut(closed: &'static str) -> String {
    let reason = closed.split(". ").next().unwrap_or(closed);
    format!("{}.", reason.trim_end_matches('.'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use eq_events::World;

    const ASH: CharacterId = CharacterId::new(0);
    const BRYN: CharacterId = CharacterId::new(1);

    fn apply(game: &mut Game, command: Command, tick: u64) -> Vec<Event> {
        let mut events = Vec::new();
        game.apply(&command, Tick::new(tick), &mut events);
        events
    }

    #[test]
    fn the_starting_place_reads_well() {
        let text = place(&Game::new(1, &["Ash"]), ASH, Tick::ZERO);
        assert!(text.starts_with("Tidewatch Camp [haven]"));
        assert!(text.ends_with("Exits: north, east, south."));
        assert!(!text.contains("Also here"));
    }

    #[test]
    fn the_beach_shows_the_state_of_the_cave_mouth() {
        let mut game = Game::new(1, &["Ash"]);
        apply(&mut game, Command::go(ASH, "east"), 0);
        assert!(place(&game, ASH, Tick::new(100)).contains("cave (clear)"));
        assert!(place(&game, ASH, Tick::new(700)).contains("cave (under water)"));
        assert!(place(&game, ASH, Tick::new(100)).contains("driftwood here is plentiful and looks pristine"));
    }

    #[test]
    fn others_in_the_same_place_are_listed() {
        let mut game = Game::new(1, &["Ash", "Bryn", "Cole"]);
        assert!(place(&game, ASH, Tick::ZERO).contains("Also here: Bryn, Cole."));
        apply(&mut game, Command::go(BRYN, "north"), 0);
        assert!(place(&game, ASH, Tick::ZERO).contains("Also here: Cole."));
    }

    #[test]
    fn you_see_others_come_go_and_work_only_where_you_stand() {
        let mut game = Game::new(1, &["Ash", "Bryn"]);
        let leaving = apply(&mut game, Command::go(BRYN, "north"), 0);
        assert_eq!(event(&leaving[0], &game, ASH).unwrap(), "Bryn leaves for Ore Ledge.");
        assert_eq!(event(&leaving[0], &game, BRYN).unwrap(), "You make your way to Ore Ledge.");

        let working = apply(&mut game, Command::gather(BRYN), 30);
        assert_eq!(event(&working[0], &game, ASH), None);

        let arriving = apply(&mut game, Command::go(ASH, "north"), 30);
        assert_eq!(event(&arriving[0], &game, BRYN).unwrap(), "Ash arrives from Tidewatch Camp.");
        let working = apply(&mut game, Command::gather(BRYN), 60);
        assert_eq!(event(&working[0], &game, ASH).unwrap(), "Bryn gathers heavy ore.");
    }

    #[test]
    fn distant_events_stay_silent_but_the_zone_is_felt_everywhere() {
        let game = Game::new(1, &["Ash"]);
        let far = Event::PassageChanged { place: PlaceId::new(4), label: "out".into(), open: false };
        assert_eq!(event(&far, &game, ASH), None);
        let zone = Event::VitalityChanged { anchor: game.anchor(), from: Health::Peak, to: Health::Balanced };
        assert!(event(&zone, &game, ASH).is_some());
    }

    #[test]
    fn an_empty_haul_is_not_reported_as_zero() {
        let haul = Event::Character {
            who: ASH,
            outcome: Outcome::Gathered { resource: Resource::Kelp, amount: 0, quality: Quality::Depleted, returns: 100 },
        };
        assert!(event(&haul, &Game::new(1, &["Ash"]), ASH).unwrap().contains("nothing worth keeping"));
    }

    #[test]
    fn spans_read_naturally() {
        assert_eq!(span(Duration::hours(8)), "8 hours");
        assert_eq!(span(Duration::days(3) + Duration::hours(4) + Duration::minutes(9)), "3 days 4 hours");
        assert_eq!(span(Duration::seconds(61)), "1 minute 1 second");
        assert_eq!(span(Duration::ZERO), "no time");
    }

    #[test]
    fn waking_says_how_it_went() {
        assert_eq!(woke(Duration::hours(8), 100, 0), "You wake after 8 hours, well rested.");
        assert_eq!(woke(Duration::hours(1), 20, 0), "You wake after 1 hour, still tired.");
        assert!(woke(Duration::days(9), 100, 30).contains("lain too long"));
        assert!(woke(Duration::ZERO, 50, 0).contains("before sleep comes"));
    }

    #[test]
    fn clock_shows_time_and_tide() {
        assert_eq!(clock(Tick::new(0)), "0:00:00 low tide");
        assert_eq!(clock(Tick::new(3_725)), "1:02:05 low tide");
        assert_eq!(clock(Tick::new(600)), "0:10:00 high tide");
    }

    #[test]
    fn pack_and_stats_start_empty() {
        let game = Game::new(1, &["Ash"]);
        assert_eq!(pack(&game, ASH), "You carry nothing.");
        assert!(stats(&game, ASH).contains("Mining       0"));
        assert!(inspect(&game, ASH).contains("Shoreline vitality: 100 of 100 (peak health)."));
    }

    #[test]
    fn views_for_a_missing_character_say_so() {
        let game = Game::new(1, &["Ash"]);
        let ghost = CharacterId::new(7);
        assert_eq!(place(&game, ghost, Tick::ZERO), NOBODY);
        assert_eq!(stats(&game, ghost), NOBODY);
        assert_eq!(pack(&game, ghost), NOBODY);
        assert_eq!(inspect(&game, ghost), NOBODY);
    }
}

