//! The Rocky Shoreline and every tuning number.
//!
//! All numbers are starting guesses. They live here, not in the rules, so
//! tuning is a matter of editing one file.

use eq_clock::{Cycle, Duration};
use eq_meter::Bands;
use eq_nodes::{Node, NodeConfig};
use eq_skills::Rules;
use eq_world_graph::{Graph, Passage, PlaceId};

use crate::bots::Leg;
use crate::creature::CreatureKind;
use crate::types::{Attribute, Deposit, Health, Place, Resource, Safety, SkillKind, Standing};

/// How long it takes to walk between places.
pub const TRAVEL_TIME: Duration = Duration::seconds(30);

/// How long one gathering action takes.
pub const GATHER_TIME: Duration = Duration::seconds(5);

/// Units one gathering action tries to take, before the random extra.
pub const BASE_EFFORT: u32 = 10;

/// How much less each haul at the same deposit gives its gatherer, in
/// percent of a full one, for every haul they took there lately.
pub const WORKED_OUT_STEP_PERCENT: u32 = 15;

/// The least a haul gives however worked out the gatherer is.
pub const WORKED_OUT_FLOOR_PERCENT: u32 = 10;

/// How long away from a deposit takes one haul's weariness off it.
pub const WORKED_OUT_FADES_EVERY: Duration = Duration::minutes(1);

/// A gathering action takes `BASE_EFFORT` plus `0..EFFORT_SPREAD` units.
pub const EFFORT_SPREAD: u64 = 3;

/// The least stock a deposit needs before it is worth working. Stops
/// anyone picking a deposit clean one unit at a time.
pub const MIN_WORKABLE_STOCK: u32 = BASE_EFFORT;

/// Skill experience per unit taken.
pub const SKILL_XP_PER_UNIT: u64 = 1;

/// Attribute experience per unit taken, before the tier bonus.
pub const ATTRIBUTE_XP_PER_UNIT: u64 = 1;

/// Tiers that make up one whole in the tier bonus: `1 + tier / 10`.
pub const TIERS_PER_WHOLE: u64 = 10;

/// Percentage points of yield per level of the governing attribute.
pub const YIELD_PERCENT_PER_LEVEL: u64 = 1;

/// Taint gained per haul from a deposit under full pressure. A haul from
/// a deposit under half pressure gains half this, and so on. Hauls from a
/// deposit under no pressure gain none: careful players stay clean.
pub const TAINT_AT_FULL_PRESSURE: u32 = 10;

/// How long one point of taint takes to fade.
pub const TAINT_FADES_EVERY: Duration = Duration::seconds(30);

/// The share of their yield a fully tainted character loses, as a
/// percentage. The loss grows evenly with taint.
pub const YIELD_LOST_AT_FULL_TAINT: u32 = 75;

/// Taint bands. A marked character is fair game in the wilderness once
/// combat exists; until then the mark is only recorded and shown.
pub const STANDING_BANDS: Bands<Standing, 1> = Bands::new(Standing::Clean, [(50, Standing::Marked)]);

/// How fast a wasted skill or attribute comes back, up to its old peak,
/// as a percentage of the normal pace. Wide on purpose: a returning
/// player should be weak for an evening, not set back a month.
pub const MUSCLE_MEMORY_PERCENT: u32 = 400;

/// How long it takes to settle down before sleep begins. Being struck in
/// that time leaves you standing.
pub const SETTLE_TIME: Duration = Duration::seconds(30);

/// How long a character can be awake before the rested bonus is spent.
pub const RESTED_LASTS: Duration = Duration::hours(15);

/// How long asleep it takes to be fully rested from nothing.
pub const FULL_REST: Duration = Duration::hours(8);

/// The extra skill and attribute experience a fully rested character
/// earns, as a percentage. It shrinks evenly as the rest wears off.
pub const RESTED_BONUS_PERCENT: u64 = 50;

/// How long anyone can sleep before the body starts to waste.
pub const FORGIVING_STRETCH: Duration = Duration::days(3);

/// Past the forgiving stretch, how long asleep costs one level of every
/// body skill and attribute.
pub const ATROPHY_EVERY: Duration = Duration::hours(6);

/// Atrophy stops at this share of each peak, as a percentage. The body
/// wastes to a floor, never to nothing.
pub const ATROPHY_FLOOR_PERCENT: u32 = 50;

/// How long a character whose player has dropped away stays on their
/// feet before they slump down to sleep where they stand. Long enough
/// to ride out a lost connection; short enough that leaving is no way
/// out of a fight.
pub const DISCONNECT_GRACE: Duration = Duration::seconds(120);

/// What a founder may call their land or their house.
pub const LAND_NAME_RULES: eq_naming::Rules = eq_naming::Rules { shortest: 3, longest: 24, words: true };

/// What a person may be called.
pub const PERSON_NAME_RULES: eq_naming::Rules = eq_naming::Rules { shortest: 3, longest: 16, words: false };

/// Words no land or house in this world may carry. Empty for now: a
/// server that opens its doors to strangers fills this in.
pub const BLOCKED_NAMES: [&str; 0] = [];

/// How many invitations a founder may have waiting at once.
pub const MOST_INVITES: usize = 12;

/// How long one's part in a Restoration Rite takes.
pub const RITE_TIME: Duration = Duration::seconds(30);

/// How long a rite one person has begun waits for a second to answer.
pub const RITE_WINDOW: Duration = Duration::seconds(90);

/// How much of a deposit's strain a finished rite lifts, as a
/// percentage of all it could bear. The rite also brings a deposit
/// less than half full up to half.
pub const RITE_MENDS_PERCENT: u32 = 50;

/// How hard pressed a deposit must be before a rite can be held over
/// it. Rites are for what has been stripped, not for topping up.
pub const RITE_NEEDS_PRESSURE: u32 = 50;

/// How long a finished rite's ward lies on the deposit. While it does,
/// the deposit yields only when it is pristine and at least half full,
/// and no new rite can be held there.
pub const WARD_TIME: Duration = Duration::minutes(15);


/// How many contracts one person may have on the board at once.
pub const MOST_CONTRACTS_EACH: usize = 3;

/// How long it takes to pin up, take down, accept or collect at the board.
pub const BOARD_TIME: Duration = Duration::seconds(10);

/// How long it takes to tend a sleeper.
pub const TEND_TIME: Duration = Duration::minutes(1);

/// How much longer a sleeper lasts for each tending.
pub const VIGIL_PER_TENDING: Duration = Duration::days(1);

/// The most that tending can add to one sleep. With it, a sleeper who
/// is looked after lasts four weeks, not two.
pub const MOST_VIGIL: Duration = Duration::days(14);

/// How many times over a tending by someone of the sleeper's own land
/// counts.
pub const KIN_VIGIL_TIMES: u64 = 2;

/// How long it takes to bury a body.
pub const BURY_TIME: Duration = Duration::minutes(1);

/// How long anyone can sleep before the body dies where it lies.
pub const LONG_SLEEP: Duration = Duration::days(14);

/// How long a forgotten spirit has to redeem itself before it fades.
/// Only time spent awake as a spirit counts, so nobody comes back to
/// find the matter already settled.
pub const REDEMPTION_CLOCK: Duration = Duration::hours(10);

/// How many memories a forgotten spirit must recover to be redeemed.
pub const MEMORIES_TO_REDEEM: u32 = 3;

/// How long it takes a forgotten spirit to search one place for a memory.
pub const SEEK_TIME: Duration = Duration::minutes(10);

/// How long it takes to speak a forgotten name at the shrine.
pub const NAME_TIME: Duration = Duration::minutes(1);

/// The share of each skill and attribute a faded character's next life
/// keeps, as a percentage. Less than an ordinary rebirth.
pub const FADED_CARRYOVER_PERCENT: u32 = 5;

/// Taint for going through the pack of a sleeper the land has not
/// marked. Enough to be marked for it at once.
pub const TAINT_FOR_ROBBING: i64 = 50;

/// The most health a character can have.
pub const MAX_HEALTH: i64 = 100;

/// Every this much Vigor adds one to the most health a body holds.
pub const VIGOR_PER_HEALTH: u64 = 5;

/// How much anyone can carry before it is a burden.
pub const CARRY_BASE: u64 = 200;

/// How much more each point of Vigor lets them carry without strain.
pub const CARRY_PER_VIGOR: u64 = 4;

/// How long one exchange of blows takes the attacker.
pub const ATTACK_TIME: Duration = Duration::seconds(3);

/// Health a blow takes before anything else is counted.
pub const BASE_DAMAGE: u32 = 12;

/// A blow adds `0..DAMAGE_SPREAD` to its base.
pub const DAMAGE_SPREAD: u64 = 7;

/// Percentage points of damage per level of the attacker's Vigor.
pub const DAMAGE_PERCENT_PER_VIGOR: u32 = 1;

/// Levels of the defender's Resilience that turn aside one percent of a blow.
pub const RESILIENCE_PER_PERCENT_RESISTED: u32 = 2;

/// The most of a blow that Resilience can turn aside, as a percentage.
pub const MOST_DAMAGE_RESISTED: u32 = 50;

/// The share of their damage a fully tainted character loses, as a
/// percentage. A clean challenger has the better of a marked one.
pub const DAMAGE_LOST_AT_FULL_TAINT: u32 = 50;

/// How often health mends by itself.
pub const HEALTH_MENDS_EVERY: Duration = Duration::seconds(10);

/// Health mended each time in the wilderness and in contested places.
pub const MENDING: i64 = 1;

/// Health mended each time in a haven.
pub const HAVEN_MENDING: i64 = 5;

/// How long a body lies where it fell before it rises as a guard over
/// what its owner dropped.
pub const CORPSE_TIME: Duration = Duration::minutes(10);

/// How long a body its spirit never came back for stands as a Body
/// Guard, counted from when it rose.
pub const GUARD_LASTS: Duration = Duration::minutes(50);

/// A Body Guard has its owner's strength, toughness and health raised
/// to this percentage.
pub const GUARD_THREAT_PERCENT: u32 = 120;

/// A sentinel's health. Sentinels bar the passes out of each land.
pub const SENTINEL_HEALTH: i64 = 300;

/// How hard a sentinel hits and how much it shrugs off, on the scale of
/// a character's Vigor and Resilience.
pub const SENTINEL_MIGHT: u32 = 35;

/// A blow that would take this much health or less from a sentinel
/// glances off and takes none. This is what makes the pass a matter of
/// strength and not of numbers: someone new cannot hurt a sentinel at
/// all, so no crowd of newcomers can get past one. Measured
/// (`the_pass_is_a_matter_of_strength_or_of_company`): Vigor and
/// Resilience near 75 pass alone; two near 45 together, or three near
/// 30, at the cost of one of them; nobody new, in any number.
pub const SENTINEL_HIDE: u32 = 16;

/// A lurker's health.
pub const LURKER_HEALTH: i64 = 60;

/// How long after a lurker is brought down another takes its lair.
pub const LURKER_RETURNS: Duration = Duration::minutes(30);

/// How often a creature strikes while it has someone to strike. It
/// also waits this long after someone walks in before its first blow.
pub const CREATURE_BLOW_EVERY: Duration = Duration::seconds(6);



/// The share of each skill and attribute that carries into a new life
/// by itself, as a percentage. Nothing does: death gives nothing away.
/// Lineage and ectoplasm can still buy a share.
pub const REBIRTH_CARRYOVER_PERCENT: u32 = 0;

/// The level a spirit must reach in any one skill in the afterlife
/// before it lives again.
pub const AFTERLIFE_LEVEL: u32 = 10;

/// How much further a spirit must go for each death it has died. The
/// afterlife asks more each time, and gives more back: whatever is
/// practised there comes into the next life whole.
pub const AFTERLIFE_LEVEL_PER_DEATH: u32 = 5;

/// The most the afterlife ever asks.
pub const MOST_AFTERLIFE_LEVEL: u32 = 50;

/// How much faster those born to a bloodline learn the attributes it
/// leans toward, as a percentage of the usual pace.
pub const BLOODLINE_LEARNING_PERCENT: u64 = 125;

/// The share of a deposit's strain lifted by a rite in which two
/// bloodlines join, as a percentage. One bloodline alone lifts
/// [`RITE_MENDS_PERCENT`].
pub const MIXED_RITE_MENDS_PERCENT: u32 = 100;

/// How many levels move when someone's grave is dug up: out of the
/// strongest thing their body has, and into Attunement.
pub const GRAVE_SHIFT: u32 = 5;

/// The taint that comes with being paid for a killing, whoever was
/// killed. Two fifths of the way to the land's mark: it fades in ten
/// minutes, but three paid killings in a row and the hunter is marked,
/// and fair game in turn.
pub const TAINT_FOR_BLOOD_MONEY: i64 = 20;

/// The least a bounty may pay, in units of whatever it pays in.
pub const LEAST_BOUNTY: u64 = 10;

/// The least a bounty on a newcomer may pay. It is meant to be more
/// than a newcomer is worth: possible, and not worth it.
pub const LEAST_BOUNTY_ON_NEWCOMER: u64 = 100;

/// A character in their first life with no skill at this level yet is
/// a newcomer.
pub const NEWCOMER_BELOW_LEVEL: u32 = 10;

/// How often the pacts between lands push the balance of the world.
pub const BALANCE_EVERY: Duration = Duration::hours(1);

/// How far each standing war pushes the world toward fury, and each
/// standing alliance toward stillness, every [`BALANCE_EVERY`].
pub const LEAN_PER_PACT: i64 = 1;

/// How far the world is pushed at once when a war is declared (toward
/// fury) or an alliance or a truce is made (toward stillness).
pub const LEAN_PER_DEALING: i64 = 10;

/// How often a storm comes, when the world is roused enough for storms.
pub const STORM_EVERY: Duration = Duration::minutes(20);

/// What raising a land's house takes from its founder's pack.
pub const HOUSE_COST: [(Resource, u64); 2] = [(Resource::Driftwood, 40), (Resource::Ore, 20)];

/// The health of the Behemoth the Void makes.
pub const BEHEMOTH_HEALTH: i64 = 6_000;

/// How hard it hits, on the scale of Vigor.
pub const BEHEMOTH_MIGHT: u32 = 80;

/// How much it shrugs off, on the scale of Resilience.
pub const BEHEMOTH_TOUGHNESS: u32 = 40;

/// A blow worth this much or less glances off it: a quarter of a strong
/// one does, half of one does not.
pub const BEHEMOTH_HIDE: u32 = 8;

/// How long the blows of a bloodline count toward bringing it down.
pub const BLOODLINE_WINDOW: Duration = Duration::minutes(10);

/// How often it moves on to a neighbouring place.
pub const BEHEMOTH_ROAMS_EVERY: Duration = Duration::minutes(10);

/// How long after one falls another can rise, while the Void lasts.
pub const BEHEMOTH_RETURNS: Duration = Duration::hours(1);

/// How much of its health it takes back from each life it ends.
pub const BEHEMOTH_FEEDS_PERCENT: i64 = 10;

/// How much tide-glass it leaves when it falls.
pub const BEHEMOTH_SHARDS: u64 = 100;

/// A shard guardian's health: half the Behemoth's, for three bloodlines
/// rather than four.
pub const GUARDIAN_HEALTH: i64 = 3_000;

/// How hard a guardian hits.
pub const GUARDIAN_MIGHT: u32 = 60;

/// How much a guardian shrugs off.
pub const GUARDIAN_TOUGHNESS: u32 = 30;

/// A blow that would take this much or less glances off a guardian.
pub const GUARDIAN_HIDE: u32 = 6;

/// How much of its land's rare ground a fallen guardian leaves.
pub const GUARDIAN_HOARD: u64 = 60;

/// While no Lunar clears the Overmind's spore haze, one blow in this many
/// lands on someone else.
pub const SPORE_MISS_EVERY: u64 = 3;

/// How long Dominion over a shard makes its holder strike harder.
pub const DOMINION_LASTS: Duration = Duration::hours(6);

/// How much harder a holder of Dominion strikes, in percent.
pub const SHARD_STRIKE_PERCENT: u32 = 150;

/// What wringing out a shard costs its land.
pub const DOMINION_CORRUPTION: i64 = 30;

/// How long a land given its shard in Harmony has its deposits renewed.
pub const HARMONY_LASTS: Duration = Duration::days(1);

/// How much of a blow a land's people take in it while a protector is
/// bound to a shard for them, in percent.
pub const PROTECTOR_GUARD_PERCENT: u32 = 85;

/// How long the Paradox State lasts after the Full Revelation.
pub const PARADOX_LASTS: Duration = Duration::hours(72);

/// How much harder everyone strikes in the Paradox State, in percent.
pub const PARADOX_STRIKE_PERCENT: u32 = 150;

/// How much more every haul yields in the Paradox State, in percent.
pub const PARADOX_YIELD_PERCENT: u64 = 200;

/// How many times longer a body lies in the Paradox State.
pub const PARADOX_CORPSE_TIMES: u64 = 3;

/// The world's siege cycle: once a day.
pub const SIEGE_CYCLE: Duration = Duration::days(1);

/// How long the siege window stays open at the end of each cycle, when
/// keeps can be broken and shelter nobody.
pub const SIEGE_WINDOW: Duration = Duration::hours(2);

/// How many bloodlines must stand together to besiege a keep.
pub const SIEGE_BLOODLINES: usize = 3;

/// What cutting a ward glyph at a keep takes.
pub const KEEP_WARD_COSTS: &[(crate::types::Resource, u64)] =
    &[(crate::types::Resource::Mirrorsand, 3), (crate::types::Resource::Lumincrystal, 2)];

/// How long a keep's ward glyph lasts.
pub const KEEP_WARD_LASTS: Duration = Duration::days(1);

/// How long a ram takes to break a keep.
pub const RAM_BREAK_TIME: Duration = Duration::minutes(3);

/// The corruption at which a land shows the weight of its dead.
pub const INDICATOR_CORRUPTION: i64 = 6;

/// The Attunement it takes to read the stones of a land not of your blood.
pub const DECIPHER_ATTUNEMENT: u32 = 20;

/// How long deciphering a stone takes.
pub const DECIPHER_TIME: Duration = Duration::minutes(2);

/// What a land's hidden vault holds of its rare ground.
pub const VAULT_HOARD: u64 = 40;

/// What each voice of the rite that unseals a land's ancestral vault is given
/// of the land's rare ground.
pub const ANCESTRAL_VAULT_SHARE: u64 = 15;

/// How much more a faction's members gather and strike in a land whose
/// whole text their library holds, in percent.
pub const LIBRARY_PERCENT: u32 = 110;

/// What leaving a wild place costs in Stamina, before Resilience.
pub const STAMINA_PER_WAY: u64 = 4;

/// How much Stamina comes back at each mending, resting.
pub const STAMINA_MENDS: u64 = 10;

/// Below this Stamina, someone is spent and every way takes twice as long.
pub const SPENT_BELOW: u64 = 10;

/// The corruption at which a land wears down the wits of the living in it.
pub const MADNESS_AT: i64 = 10;

/// How much Mental Fortitude such a land wears down at each mending.
pub const FORTITUDE_WEARS: u64 = 5;

/// How much Mental Fortitude comes back at each mending anywhere else.
pub const FORTITUDE_MENDS: u64 = 5;

/// Below this Mental Fortitude, someone is mad.
pub const MAD_BELOW: u64 = 20;

/// How much of a haul or a blow the mad manage, in percent.
pub const MAD_PERCENT: u32 = 75;

/// How much more a class's synergy gives, in percent.
pub const CLASS_PERCENT_UP: u32 = 110;

/// How much a Vanguard takes of a blow, in percent.
pub const CLASS_PERCENT_DOWN: u32 = 90;

/// How many places in their land a founder may name.
pub const LANDMARKS_PER_LAND: usize = 3;

/// How often lands at peak health draw grazers.
pub const FAUNA_EVERY: Duration = Duration::minutes(30);

/// The most grazers a land holds at once.
pub const FAUNA_MOST: usize = 2;

/// How long a grazer stays before moving on.
pub const FAUNA_STAYS: Duration = Duration::hours(2);

/// A grazer's health.
pub const GRAZER_HEALTH: i64 = 30;

/// The hides a grazer gives up.
pub const GRAZER_HIDES: u64 = 2;

/// The meat a grazer gives up.
pub const GRAZER_MEAT: u64 = 6;

/// How often the Void invades lands heavy with their dead.
pub const INVASION_EVERY: Duration = Duration::hours(1);

/// The corruption at which the Void invades a land.
pub const INVASION_AT: i64 = 10;

/// How often each biome's second hazard flares.
pub const FLARE_EVERY: Duration = Duration::minutes(20);

/// How long a flare lasts.
pub const FLARE_LASTS: Duration = Duration::minutes(5);

/// What a Salt Flats dust storm scours when it rises.
pub const DUST_HARM: u32 = 5;

/// What the Caverns' gas takes when it rises.
pub const GAS_HARM: u32 = 10;

/// The corruption of the land a body falls in that sends its soul back of
/// the Seventh.
pub const SEVENTH_AT: i64 = 20;

/// How many units of a haul turn up one unit of its land's own common
/// ground alongside.
pub const BYPRODUCT_EVERY: u64 = 10;

/// The hides a lurker gives up (a sentinel twice as many).
pub const LURKER_HIDES: u64 = 3;

/// The meat a lurker gives up (a sentinel twice as much).
pub const LURKER_MEAT: u64 = 4;

/// What a piece of meat mends.
pub const MEAT_MENDS: i64 = 10;

/// How long eating takes.
pub const EAT_TIME: Duration = Duration::seconds(10);

/// How many deaths in one land within `DYING_WINDOW` make it decay.
pub const DYING_DEATHS: usize = 12;

/// The window the Dying World counts deaths in.
pub const DYING_WINDOW: Duration = Duration::hours(48);

/// How long an Ecosystem Decay Event lasts.
pub const DECAY_LASTS: Duration = Duration::days(1);

/// How many of a decaying land's open places wraiths cross onto.
pub const DECAY_WRAITHS: usize = 2;

/// The corruption at which spirit storms sweep a land.
pub const SPIRIT_STORM_CORRUPTION: i64 = 10;

/// How often spirit storms come to lands heavy with their dead.
pub const SPIRIT_STORM_EVERY: Duration = Duration::minutes(30);

/// What share of a spirit's ectoplasm a spirit storm scatters, in percent.
pub const SPIRIT_STORM_SCATTERS: u64 = 10;

/// How long the Spirit Shards a storm leaves double every draw in its land.
pub const SPIRIT_SHARDS_LAST: Duration = Duration::minutes(10);

/// The level both attributes of an interconnection threshold must reach.
pub const THRESHOLD: u32 = 50;

/// Finesse is divided by this for a blow's chance of being critical, in
/// percent: 20% at Finesse 100.
pub const CRITICAL_FINESSE_DIVISOR: u64 = 5;

/// What a critical lands for, in percent of the blow.
pub const CRITICAL_PERCENT: u32 = 150;

/// What each critical restores to someone past Precision Focus, in Mental Fortitude.
pub const FOCUS_RESTORES: u64 = 5;

/// The Willpower at which the Overmind's spores cannot turn a blow.
pub const CLEAR_HEAD_WILLPOWER: u32 = 30;

/// What working a bloodline's practice costs, in ectoplasm.
pub const PRACTICE_COST: u64 = 20;

/// How long before a practice can be worked again.
pub const PRACTICE_REST: Duration = Duration::minutes(10);

/// How much taint the Tidal's Fluid Conduit eases.
pub const CONDUIT_CLEANSES: i64 = 10;

/// How much longer a marker under Forge-Bound Will holds out.
pub const FORGE_HOLDS: Duration = Duration::minutes(5);

/// How much of a land's corruption an Ash pyre eases.
pub const PYRE_LIFTS: i64 = 3;

/// What burning the body of someone blameless taints the burner.
pub const PYRE_TAINT: i64 = 20;

/// How long a Lunar mirror waits for a blow.
pub const MIRROR_LASTS: Duration = Duration::minutes(1);

/// How long a Nomadic traced path speeds those on it.
pub const TRACE_LASTS: Duration = Duration::minutes(10);

/// How long the Leviathan's whirlpool holds whoever it strikes.
pub const WHIRLPOOL_HOLDS: Duration = Duration::seconds(10);

/// A blow that takes this much or more is a heavy one, and opens a
/// bloodline's wound.
pub const HEAVY_BLOW: u32 = 20;

/// Tidal, Ebb and Flow: how hard their blows land while the tide is in,
/// in percent.
pub const TIDAL_HIGH_TIDE_PERCENT: u32 = 115;

/// Tidal, Brine Corruption: how long a heavy blow leaves them bleeding.
pub const BLEED_LASTS: Duration = Duration::minutes(1);

/// Covenant, Structural Integrity: how hard blows land on them in a
/// house, in percent.
pub const COVENANT_IN_HOUSE_PERCENT: u32 = 90;

/// Covenant, Petrifying Stasis: at or below this health their limbs
/// stiffen and every way takes twice as long.
pub const STASIS_AT_HEALTH: u32 = 20;

/// Ash, Cinder Renewal: how much of what they are missing allies mend
/// when one of the Ash line kills or is killed beside them, in percent.
pub const CINDER_RENEWAL_PERCENT: u32 = 8;

/// Stone, Earthen Mass: their blows count this share of their
/// Resilience as Vigor (one part in this many).
pub const EARTHEN_MASS_DIVISOR: u32 = 4;

/// Stone, Fissure Cracks: how long a heavy blow stops all mending.
pub const CRACKS_LAST: Duration = Duration::minutes(2);

/// Lunar, Fragile Focus: how much of their ectoplasm a heavy blow
/// scatters, in percent.
pub const FRAGILE_FOCUS_PERCENT: u64 = 20;

/// Nomadic, Endless Horizon: how long a way out of the wild takes them,
/// in percent of the usual.
pub const NOMADIC_TRAVEL_PERCENT: u64 = 80;

/// Nomadic, Restless Soul: how long they can stay in a haven before it
/// stops mending them any faster than the wild.
pub const RESTLESS_AFTER: Duration = Duration::minutes(5);

/// Silt-Forming: how hard the blows of the Tidal and the Stone land
/// where they stand together, in percent.
pub const SILT_PERCENT: u32 = 115;

/// Silt-Forming: how long the way out takes them, in percent.
pub const SILT_SLOWS_PERCENT: u64 = 150;

/// Wildfire Trail: how long the way out of the wild takes the Ash and
/// the Nomadic together, in percent.
pub const WILDFIRE_TRAVEL_PERCENT: u64 = 67;

/// Wildfire Trail: how much of the deposit they leave behind burns, in
/// percent of its stock.
pub const WILDFIRE_SCORCH_PERCENT: u32 = 5;

/// Glyph Ward: how often it takes one ectoplasm from a Lunar in it.
pub const GLYPH_WARD_FEEDS_EVERY: Duration = Duration::minutes(1);

/// How long a house can stand with nobody of its land setting foot in
/// it before it falls to ruin.
pub const HOUSE_ABANDONED_AFTER: Duration = Duration::days(7);

/// How much of what built a house lies in its ruins, in percent.
pub const RUIN_SALVAGE_PERCENT: u64 = 50;

/// How much health a crashing tide takes from anyone caught on the
/// shore when it comes in, in a raging world. Never the last of it.
pub const TIDE_CRASH_HARM: u32 = 10;

/// How much a spirit's draw takes from the deposit it draws at, while
/// the Spirit Layer bleeds into the world in the Void.
pub const VOID_DRAW_TAKES: u32 = 5;

/// How much a living tap of the leylines takes from the deposit.
pub const TAP_TAKES: u32 = 10;

/// How long raising a house takes.
pub const RAISE_TIME: Duration = Duration::minutes(5);

/// How many must sign a charter before it becomes a faction.
pub const CHARTER_SIGNATORIES: usize = 5;

/// How many different bloodlines must be among those who sign it.
pub const CHARTER_BLOODLINES: usize = 3;

/// How long signing a charter, or giving to a vault, takes.
pub const SIGN_TIME: Duration = Duration::seconds(10);

/// What the Charter Scroll a charter is written on costs whoever opens
/// it: driftwood pulped into vellum.
pub const CHARTER_SCROLL: (Resource, u64) = (Resource::Driftwood, 20);

/// Upkeep grows faster than the markers: on top of each marker's own, a
/// faction pays one more for every this many pairs of markers it holds.
pub const UPKEEP_SPRAWL: u64 = 20;

/// How much light each practice worked or glyph cut adds to its land.
pub const LIGHT_PER_SPELL: u64 = 1;

/// The most light a land can hold.
pub const MOST_LIGHT: u64 = 10;

/// The light at which a land is lit.
pub const LIT_AT: u64 = 3;

/// How often a land's light fades by one.
pub const LIGHT_FADES_EVERY: Duration = Duration::hours(1);

/// How much each way out of the Salt Flats' open dries an outsider.
pub const DEHYDRATES: u64 = 5;

/// The driest anyone gets: the most their Stamina's ceiling falls.
pub const MOST_THIRST: u64 = 50;

/// How much harder a caravan is struck in the Salt Flats' open, where
/// there is no cover, in percent.
pub const CARAVAN_EXPOSED_PERCENT: u32 = 125;

/// How long a way takes an outsider in the caverns' total darkness with no
/// light, in percent.
pub const DARK_TRAVEL_PERCENT: u64 = 150;

/// How often a fight underground can draw a lurker in one land, and how
/// long the lurker stays.
pub const ECHO_DRAWS_EVERY: Duration = Duration::minutes(10);

/// The Essence anyone can hold, before their Attunement adds half of itself.
pub const ESSENCE_BASE: u64 = 50;

/// The Essence that comes back at every mending, before Attunement.
pub const ESSENCE_MENDS: u64 = 1;

/// Every this much Attunement brings back one more Essence at every mending.
pub const ATTUNEMENT_PER_ESSENCE: u64 = 25;

/// The Resolve every blow struck or taken raises.
pub const RESOLVE_PER_BLOW: u64 = 5;

/// Every this much Willpower raises the Resolve a blow taken gives by one more.
pub const WILLPOWER_PER_RESOLVE: u64 = 20;

/// The Resolve a rally spends.
pub const RALLY_COST: u64 = 50;

/// What a rally mends.
pub const RALLY_MENDS: u32 = 20;

/// What the route guards on the Meeting Ground do to whoever strikes
/// someone who was not fair game there, in the Era of Rebuilding.
pub const ROUTE_GUARD_HARM: u32 = 25;

/// What shoring a tunnel round a lair takes.
pub const TUNNEL_COST: &[(Resource, u64)] = &[(Resource::Planks, 20), (Resource::Iron, 10)];

/// How many lairs in a row a tunnel can be dug past.
pub const TUNNEL_REACH: usize = 3;

/// How long digging a tunnel takes.
pub const TUNNEL_TIME: Duration = Duration::minutes(30);

/// The Mining it takes to dig a tunnel, for anyone not of the Stone line.
pub const TUNNEL_MINING: u32 = 30;

/// What the shaken roof does to an outsider who digs a tunnel.
pub const TUNNEL_HARM: u32 = 20;

/// What the Volcanic Highlands' heat drains from an outsider in the open at every mending.
pub const HEAT_DRAINS: u64 = 3;

/// How long an outsider may stand still in the open of the Forest or the
/// Wetlands before the vines or the mirrors take them.
pub const LINGER_AFTER: Duration = Duration::minutes(10);

/// What the Forest's vines take from someone they entangle.
pub const VINES_HARM: u32 = 5;

/// How long the vines hold someone.
pub const VINES_HOLD: Duration = Duration::seconds(30);

/// The most nocturnal lurkers a lit land draws at once.
pub const NOCTURNAL_MOST: usize = 2;

/// How fast a lit land's deposits regrow, in percent of their pace.
pub const LIT_GROWTH_PERCENT: u32 = 75;

/// How much a caravan must carry to set out.
pub const CARAVAN_LOAD: u64 = 100;

/// What a caravan's barter at another land's market pays, in percent.
pub const CARAVAN_PERCENT: u64 = 125;

/// What a boundary marker costs the vault to set.
pub const MARKER_COST: (Resource, u64) = (Resource::Ore, 20);

/// How long setting a boundary marker takes.
pub const CLAIM_TIME: Duration = Duration::minutes(1);

/// What each marker costs the vault, every [`UPKEEP_EVERY`]: refined
/// iron, as the design doc has it (worth 10 ore). A vault that cannot pay
/// for all of them ends the faction.
pub const UPKEEP_PER_CLAIM: (Resource, u64) = (Resource::Iron, 1);

/// What a member making gear at their own faction's keep saves on each
/// part of the recipe (never below one).
pub const KEEP_CRAFT_SAVES: u64 = 1;

/// How often a faction's vault pays for its markers.
pub const UPKEEP_EVERY: Duration = Duration::days(1);

/// How long breaking a marker takes. The breaker is marked by the land
/// the moment they begin, and every member is warned.
pub const BREAK_TIME: Duration = Duration::minutes(10);

/// How long an oathbreaker waits before anyone will take their oath
/// again, and those they turned their back on may strike them.
pub const OATHBREAKER_LASTS: Duration = Duration::days(7);

/// How much of the vault spills at the keep when a faction ends. The
/// rest is lost.
pub const VAULT_SPILLS_PERCENT: u64 = 50;

/// The health of a shade: what a spirit can fight for practice where
/// the living do not work. Another takes its place as it falls.
pub const SHADE_HEALTH: u32 = 40;

/// What one blow is worth toward fighting, to the living and to
/// spirits alike. Set so that fighting shades takes a spirit about as
/// long to reach [`AFTERLIFE_LEVEL`] as gathering does.
pub const FIGHTING_XP_PER_BLOW: u64 = 3;

/// How many levels of fighting add one percent to a blow.
pub const FIGHTING_PER_PERCENT_DAMAGE: u64 = 2;

/// What one draw is worth toward the skill a spirit practises: as
/// much as one good haul is worth to the living.
pub const AFTERLIFE_XP_PER_DRAW: u64 = 10;

/// How long one draw of ectoplasm takes a spirit.
pub const DRAW_TIME: Duration = Duration::seconds(10);

/// The most ectoplasm a spirit can hold.
pub const MOST_ECTOPLASM: u64 = 500;

/// Ectoplasm spent at rebirth for each extra percent of the old life kept.
pub const ECTOPLASM_PER_PERCENT: u64 = 20;

/// The most that ectoplasm can add to an inheritance, in percent.
pub const MOST_ECTOPLASM_BONUS_PERCENT: u32 = 15;

/// Levels of Lineage for each extra percent of the old life kept.
pub const LINEAGE_PER_PERCENT: u32 = 2;

/// The most of an old life that any rebirth can keep, in percent.
pub const MOST_CARRYOVER_PERCENT: u32 = 50;

/// Lineage experience for each life lived to its end. Lineage is the
/// one attribute that is never cut back at rebirth.
pub const LINEAGE_XP_PER_LIFE: u64 = 2_400;

/// How many times its share the attribute of the place of death keeps:
/// die on the ore and the next life remembers the ore.
pub const DEATH_PLACE_CARRYOVER_TIMES: u32 = 2;

/// Attunement experience for each level the body wastes in too long a
/// sleep. The spirit grows as the body fails.
pub const AFFINITY_XP_PER_WASTED_LEVEL: u64 = 480;

/// Ectoplasm ever drawn at which each spirit tier is reached.
pub const SPIRIT_TIER_AT: [u64; 4] = [0, 100, 400, 1_000];

/// Vitality a zone loses for each death in it. Small on purpose: one
/// death is a scratch, and it takes a massacre to sicken a zone.
pub const CORRUPTION_PER_DEATH: i64 = 2;

/// Vitality a zone loses when a sleeper dies in it, by a blow or by
/// sleeping too long. Less than a waking death, so sleepers cannot be
/// farmed to sicken a zone.
pub const CORRUPTION_PER_SLEEPER_DEATH: i64 = 1;

/// How long one point of corruption takes to fade.
pub const CORRUPTION_FADES_EVERY: Duration = Duration::minutes(2);

/// How long it takes to pick up what lies on the ground.
pub const TAKE_TIME: Duration = Duration::seconds(5);

/// How skills grow: about a hundred units gathered for the first level.
pub const SKILL_RULES: Rules = Rules { cap: 100, xp_per_level: 100, relearning_percent: MUSCLE_MEMORY_PERCENT };

/// The most skill points anyone may hold across all combat skills (design doc 2.2).
pub const COMBAT_SKILL_CAP: u32 = 300;

/// The most skill points anyone may hold across all profession skills (design doc 2.2).
pub const PROFESSION_SKILL_CAP: u32 = 500;

/// How much less raw goods a master of the craft wastes refining, in
/// percent at skill 100.
pub const CRAFT_SAVES_PERCENT: u64 = 20;

/// How attributes grow: about twelve hundred units for the first
/// level. Set so that someone working a land alone, day and night,
/// takes about 24 days to bring an attribute to its cap (Mikey,
/// 2026-11-17; it was 250, and five days).
pub const ATTRIBUTE_RULES: Rules =
    Rules { cap: 100, xp_per_level: 1200, relearning_percent: MUSCLE_MEMORY_PERCENT };

/// The tide: twenty minutes from one low water to the next.
pub const TIDE: Cycle = Cycle::new(Duration::minutes(20));

/// How long the tide stays low at the start of each cycle.
pub const LOW_TIDE: Duration = Duration::minutes(10);

/// Zone vitality bands, from the design document.
pub const VITALITY_BANDS: Bands<Health, 2> =
    Bands::new(Health::Collapsed, [(31, Health::Balanced), (81, Health::Peak)]);

impl Health {
    /// Regrowth points every deposit gains per tick.
    ///
    /// A collapsed zone barely regrows: left alone it takes about an hour
    /// to climb back to balanced. Restoration rites, when they exist, are
    /// meant to be the fast way out.
    pub const fn growth(self) -> u32 {
        match self {
            Self::Peak => 60,
            Self::Balanced => 40,
            Self::Collapsed => 1,
        }
    }

    /// The zone's effect on every yield, as a percentage.
    pub const fn yield_percent(self) -> u32 {
        match self {
            Self::Peak => 125,
            Self::Balanced => 100,
            Self::Collapsed => 50,
        }
    }

    /// The name shown to players.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Peak => "peak health",
            Self::Balanced => "balanced",
            Self::Collapsed => "collapsed",
        }
    }
}

impl Resource {
    /// The skill that gathering this trains.
    pub const fn skill(self) -> SkillKind {
        match self {
            Self::Ore | Self::Tideglass | Self::Pyregem | Self::Lumincrystal | Self::Fossil | Self::Iron => SkillKind::Mining,
            Self::Driftwood | Self::Kelp | Self::Mirrorsand | Self::Heartwood | Self::Planks | Self::Rope => SkillKind::Foraging,
            Self::Obsidian | Self::Sulphur | Self::BogIron => SkillKind::Mining,
            Self::Salt | Self::Resin => SkillKind::Foraging,
            // Hunting is fighting; tanning is the hunter's craft.
            Self::Hide | Self::Meat | Self::Leather => SkillKind::Fighting,
        }
    }

    /// Difficulty tier. Higher tiers give more attribute experience.
    pub const fn tier(self) -> u64 {
        match self {
            Self::Driftwood | Self::Kelp | Self::Meat => 0,
            Self::Ore | Self::Hide | Self::Obsidian | Self::Sulphur | Self::BogIron | Self::Salt | Self::Resin => 1,
            Self::Iron | Self::Planks | Self::Rope | Self::Leather => 2,
            Self::Tideglass | Self::Pyregem | Self::Lumincrystal | Self::Mirrorsand | Self::Fossil | Self::Heartwood => 3,
        }
    }

    /// The attributes that gathering this trains. The first one also
    /// raises the yield.
    pub const fn attributes(self) -> &'static [Attribute] {
        match self {
            Self::Ore => &[Attribute::Vigor, Attribute::Resilience],
            Self::Driftwood | Self::Kelp => &[Attribute::Finesse],
            // Each rare thing trains what its biome's bloodline leans to.
            Self::Tideglass => &[Attribute::Vigor, Attribute::Attunement],
            Self::Pyregem => &[Attribute::Vigor, Attribute::Willpower],
            Self::Lumincrystal => &[Attribute::Resilience, Attribute::Lineage],
            Self::Mirrorsand => &[Attribute::Attunement, Attribute::Willpower],
            Self::Fossil => &[Attribute::Finesse, Attribute::Lineage],
            Self::Heartwood => &[Attribute::Resilience, Attribute::Vigor],
            // Refining trains what the design doc's professions name:
            // Metallurgy, Masonry, Weaving.
            Self::Iron => &[Attribute::Vigor, Attribute::Willpower],
            Self::Planks => &[Attribute::Resilience, Attribute::Vigor],
            Self::Rope => &[Attribute::Finesse, Attribute::Resilience],
            // Fauna Hunting, and Weaving & Tanning.
            Self::Hide | Self::Meat => &[Attribute::Finesse, Attribute::Willpower],
            Self::Leather => &[Attribute::Finesse, Attribute::Resilience],
            // Each land's own common ground trains what working it trains.
            Self::Obsidian | Self::Sulphur | Self::BogIron => &[Attribute::Vigor, Attribute::Resilience],
            Self::Salt => &[Attribute::Finesse],
            Self::Resin => &[Attribute::Attunement, Attribute::Finesse],
        }
    }

    const fn node(self) -> NodeConfig {
        match self {
            Self::Ore => NodeConfig { capacity: 360, regrow_cost: 67, strain_per_unit: 3, recovery_every: 2 },
            Self::Driftwood => {
                NodeConfig { capacity: 240, regrow_cost: 100, strain_per_unit: 4, recovery_every: 2 }
            }
            Self::Kelp => NodeConfig { capacity: 450, regrow_cost: 33, strain_per_unit: 2, recovery_every: 2 },
            // Every rare thing is as scarce and slow as tide-glass.
            Self::Tideglass | Self::Pyregem | Self::Lumincrystal | Self::Mirrorsand | Self::Fossil | Self::Heartwood => {
                NodeConfig { capacity: 120, regrow_cost: 200, strain_per_unit: 7, recovery_every: 3 }
            }
            // Refined goods are made, and hides and meat hunted, never
            // found; no place holds them.
            Self::Iron
            | Self::Planks
            | Self::Rope
            | Self::Leather
            | Self::Hide
            | Self::Meat
            | Self::Obsidian
            | Self::Sulphur
            | Self::BogIron
            | Self::Salt
            | Self::Resin => NodeConfig { capacity: 0, regrow_cost: 1, strain_per_unit: 1, recovery_every: 1 },
        }
    }
}

/// Where the passes out of every founder's land lead: the one place
/// where people of different lands meet. The richest ground in the
/// world, and nobody's.
pub(crate) const fn meeting_ground() -> Place {
    place(
        "The Meeting Ground",
        "A wide bowl of wind-scoured stone where the passes come together. Tide-glass stands out of the ground in ribs taller than a man. Nothing here belongs to anyone.",
        Safety::Contested,
        Some(Resource::Tideglass),
        (0, 0),
        None,
    )
}

/// Where every soul enters the afterlife: the unborn, the forgotten
/// who wake, and the dead once their bodies are lost to them. The
/// living cannot come here. Ways lead from its bank into every land.
pub(crate) const fn river_of_souls() -> Place {
    place(
        "The River of Souls",
        "A slow grey river with no far bank. Souls come ashore here and stand a while, remembering how to want things. Shades drift along the water's edge.",
        Safety::Haven,
        None,
        (0, 0),
        None,
    )
}

/// The name of the way from the Meeting Ground back into the land that
/// was founded `nth` (counting the first as 0).
pub(crate) fn pass_label(nth: usize) -> alloc::string::String {
    const ORDINALS: [&str; 12] =
        ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth"];
    ORDINALS.get(nth).map_or_else(|| alloc::format!("pass{}", nth + 1), |word| (*word).into())
}

pub(crate) const fn place(
    name: &'static str,
    description: &'static str,
    safety: Safety,
    resource: Option<Resource>,
    position: (i32, i32),
    lair: Option<CreatureKind>,
) -> Place {
    let deposit = match resource {
        Some(resource) => Some(Deposit { resource, node: Node::new(resource.node()), warded_until: eq_clock::Tick::ZERO, rite_begun: None }),
        None => None,
    };
    Place { name, description, safety, deposit, lair, position }
}

/// Builds the Rocky Shoreline and returns it with the starting place.
///
/// ```text
///                 High Shelf
///                     |
///                 Ore Ledge
///                     |
///              Tidewatch Camp -- Shingle Beach -- Kelp Shallows ~~ Outer Reef
///                     |               ~
///                 Wrack Line      Tidal Cave
///                     |               |
///                 Stony Spit      Deep Grotto
///
///   ~ passable only at low tide
/// ```
///
/// Each place's `position` matches this drawing, one step per row and
/// column, with the camp at `(2, 2)`.
pub fn rocky_shoreline() -> (Graph<Place>, PlaceId) {
    let mut map = Graph::new();
    let mut add = |name, description, safety, resource, position| {
        // The grotto is the one lair on the shoreline.
        let lair = (name == "Deep Grotto").then_some(CreatureKind::Lurker);
        map.add_place(place(name, description, safety, resource, position, lair))
    };

    let camp = add(
        "Tidewatch Camp",
        "A ring of sea-worn stones around a fire pit, above the reach of the tide. Nothing here will harm you.",
        Safety::Haven,
        None,
        (2, 2),
    );
    let ledge = add(
        "Ore Ledge",
        "A shelf of dark rock runs along the foot of the cliff, veined with heavy ore. A goat track climbs on to the north.",
        Safety::Buffer,
        Some(Resource::Ore),
        (2, 1),
    );
    let shelf = add(
        "High Shelf",
        "A broad step in the cliff above the ledge, where the ore runs in thick dark seams.",
        Safety::Buffer,
        Some(Resource::Ore),
        (2, 0),
    );
    let beach = add(
        "Shingle Beach",
        "Grey pebbles slope down to the water. Driftwood lies tangled along the wrack line, and a cave mouth gapes in the headland.",
        Safety::Buffer,
        Some(Resource::Driftwood),
        (3, 2),
    );
    let shallows = add(
        "Kelp Shallows",
        "Knee-deep water over flat rock, thick with swaying kelp. Further east the reef shows black at low water.",
        Safety::Buffer,
        Some(Resource::Kelp),
        (4, 2),
    );
    let reef = add(
        "Outer Reef",
        "Black rock at the edge of the deep water, heavy with kelp. The sea covers the way back at high tide.",
        Safety::Contested,
        Some(Resource::Kelp),
        (5, 2),
    );
    let cave = add(
        "Tidal Cave",
        "A dripping hollow that the sea takes back with every tide. Tide-glass glints in the walls, and a crack leads down.",
        Safety::Contested,
        Some(Resource::Tideglass),
        (3, 3),
    );
    let grotto = add(
        "Deep Grotto",
        "A chamber below the tide line, its walls thick with tide-glass. Something lives in the black water. The only way out is up.",
        Safety::Contested,
        Some(Resource::Tideglass),
        (3, 4),
    );
    let wrack = add(
        "Wrack Line",
        "A long drift of weed and sea-bleached timber thrown up by the winter storms.",
        Safety::Buffer,
        Some(Resource::Driftwood),
        (2, 3),
    );
    let spit = add(
        "Stony Spit",
        "A finger of broken rock reaching into the sea. Ore shows where the waves have split the stone.",
        Safety::Buffer,
        Some(Resource::Ore),
        (2, 4),
    );

    let tidal = Passage::Cyclic { cycle: TIDE, open_for: LOW_TIDE };
    let links = [
        (camp, "north", ledge, "south", Passage::Open),
        (ledge, "north", shelf, "south", Passage::Open),
        (camp, "east", beach, "west", Passage::Open),
        (beach, "east", shallows, "west", Passage::Open),
        (shallows, "east", reef, "west", tidal),
        (beach, "cave", cave, "out", tidal),
        (cave, "down", grotto, "up", Passage::Open),
        (camp, "south", wrack, "north", Passage::Open),
        (wrack, "south", spit, "north", Passage::Open),
    ];
    for (a, label_a, b, label_b, passage) in links {
        map.connect_both(a, label_a, b, label_b, passage).expect("both places were just added");
    }
    (map, camp)
}

/// A walk round the whole shoreline from camp and back, visiting every
/// deposit: both ore shelves, the beach, the cave and grotto, the
/// shallows and reef, then the wrack line and the spit.
///
/// The two ways back across the tide are waited for; the ways in are
/// skipped when flooded.
pub const CIRCUIT: &[Leg] = &[
    Leg::go("north"),
    Leg::go("north"),
    Leg::go("south"),
    Leg::go("south"),
    Leg::go("east"),
    Leg::go("cave"),
    Leg::go("down"),
    Leg::go("up"),
    Leg::wait_for("out"),
    Leg::go("east"),
    Leg::go("east"),
    Leg::wait_for("west"),
    Leg::go("west"),
    Leg::go("west"),
    Leg::go("south"),
    Leg::go("south"),
    Leg::go("north"),
    Leg::go("north"),
];

/// How to walk from camp to each of the nine deposits: Ore Ledge, High
/// Shelf, Shingle Beach, Kelp Shallows, Outer Reef, Tidal Cave, Deep
/// Grotto, Wrack Line and Stony Spit.
pub const DEPOSIT_ROUTES: [&[Leg]; 9] = [
    &[Leg::go("north")],
    &[Leg::go("north"), Leg::go("north")],
    &[Leg::go("east")],
    &[Leg::go("east"), Leg::go("east")],
    &[Leg::go("east"), Leg::go("east"), Leg::go("east")],
    &[Leg::go("east"), Leg::go("cave")],
    &[Leg::go("east"), Leg::go("cave"), Leg::go("down")],
    &[Leg::go("south")],
    &[Leg::go("south"), Leg::go("south")],
];

/// What each biome does to those in it (`game::biomes`). Its hazard falls
/// on outsiders in the open; its boon on everyone.
///
/// The Volcanic heat drains an outsider's health no lower than this.
pub const HEAT_FLOOR: i64 = 25;
/// Leaving a wild place in the Wetlands takes an outsider this long, in
/// percent of the usual.
pub const MUD_TRAVEL_PERCENT: u64 = 200;
/// Leaving a wild place on the Salt Flats takes anyone this long, in
/// percent of the usual.
pub const SALT_FLATS_TRAVEL_PERCENT: u64 = 75;
/// The Volcanic heat loosens ore, and the Forest is rich in wood and kelp:
/// hauls of those there are this big, in percent of the usual.
pub const RICH_YIELD_PERCENT: u64 = 125;
/// Underground, an outsider who has dug this many hauls running at one
/// seam brings the roof down with the next.
pub const CAVE_IN_AFTER_HAULS: u32 = 2;
/// What a cave-in takes, never the last of anyone's health.
pub const CAVE_IN_HARM: u32 = 15;

/// How long a barter at the market takes.
pub const BARTER_TIME: Duration = Duration::seconds(30);

/// How often every market drifts back toward its usual stock.
pub const MARKET_DRIFT_EVERY: Duration = Duration::hours(1);

/// The corruption at which a volcanic land erupts: five deaths in quick
/// succession, faster than corruption fades.
pub const ERUPTION_AT: i64 = 10;

/// How long a mountain rests after erupting before it can erupt again.
pub const ERUPTION_REST: Duration = Duration::hours(6);

/// How many of a volcanic land's wild places an eruption covers in lava.
pub const ERUPTION_FLOWS: usize = 2;

/// How long lava bars the living, before it cools to fresh ground.
pub const ERUPTION_COOLS: Duration = Duration::minutes(20);

/// What lava does to whoever it covers.
pub const ERUPTION_HARM: u32 = 30;

/// Infamy (`game::infamy`): what striking the blameless in the wilderness
/// earns. Each blow struck at someone who was not fair game earns this.
pub const INFAMY_PER_BLOW: u32 = 10;
/// Killing someone who was not fair game earns this, on top of the blow.
pub const INFAMY_FOR_KILLING: u32 = 50;
/// At this much infamy someone is an outlaw: no haven shelters them, and
/// hunting them costs nothing.
pub const OUTLAW_AT: u32 = 100;
/// The most infamy anyone holds.
pub const MOST_INFAMY: u32 = 300;
/// Infamy fades by one this often: an outlaw who stops is pardoned in
/// about a day.
pub const INFAMY_FADES_EVERY: Duration = Duration::minutes(10);

/// Ancestral Rites (`game::ancestral`): at a land's shrine, this many
/// bloodlines together lift all that the dead have cost the land.
pub const ANCESTRAL_BLOODLINES: usize = 3;
/// How long someone who has joined an Ancestral Rite waits for the rest.
pub const ANCESTRAL_WAIT: Duration = Duration::minutes(5);
/// What completing one costs every voice in it: health (never the last of
/// it), all their rest, and this share of their ectoplasm, in percent.
pub const ANCESTRAL_HEALTH_COST: u32 = 30;
/// See [`ANCESTRAL_HEALTH_COST`].
pub const ANCESTRAL_ECTOPLASM_PERCENT: u64 = 50;

/// What the spirit tiers can do (`game::haunting`), and what it costs in
/// ectoplasm: what is spent is not there to buy back the old life.
///
/// A Wandering Phantom's sign stays where it was left this long.
pub const BECKON_LASTS: Duration = Duration::minutes(10);
/// What leaving a sign costs.
pub const BECKON_COST: u64 = 5;
/// A Spirit Sentinel's shield takes this much of the blows that land on
/// the living one it covers...
pub const SHIELD_ABSORBS: u32 = 25;
/// ...for this long at most.
pub const SHIELD_LASTS: Duration = Duration::minutes(10);
/// What a shield costs.
pub const SHIELD_COST: u64 = 20;
/// An Ancestral Aspect takes a body for a moment and strikes this hard...
pub const MANIFEST_STRIKES: u32 = 40;
/// ...once in this long...
pub const MANIFEST_EVERY: Duration = Duration::days(1);
/// ...at this cost.
pub const MANIFEST_COST: u64 = 100;

/// Ascension (`game::ascension`): someone who gives their life at their
/// land's shrine, or before the Behemoth, blesses the land this long...
pub const ASCENSION_LASTS: Duration = Duration::hours(1);
/// ...in which its people, and their allies, strike this hard...
pub const ASCENDED_STRIKE_PERCENT: u32 = 125;
/// ...and take this much of every blow, in percent.
pub const ASCENDED_GUARD_PERCENT: u32 = 75;

/// A contract nobody has accepted comes down after this long, and what it
/// held waits at the board for its poster to collect.
pub const CONTRACT_LASTS: Duration = Duration::days(2);

/// Crafting (`game::crafting`): refining a batch, or making a piece of
/// gear, takes this long.
pub const CRAFT_TIME: Duration = Duration::seconds(20);
/// A pick or a hatchet makes the hauls it is for this big, in percent.
pub const TOOL_YIELD_PERCENT: u64 = 125;
/// A blade adds this to every blow.
pub const BLADE_DAMAGE: u32 = 5;
/// Mail lets this much of a blow through, in percent.
pub const MAIL_PERCENT: u32 = 80;

/// How much harder a blade with a glyph cut in strikes, on top of the blade.
pub const BLADE_GLYPH_DAMAGE: u32 = 5;

/// How much of a blow lands on mail with a ward cut in, in percent.
pub const MAIL_WARD_PERCENT: u32 = 65;

/// How much a draught mends.
pub const DRAUGHT_MENDS: i64 = 50;

/// How much of its land's corruption a cleanser eases.
pub const CLEANSER_LIFTS: i64 = 5;

/// How much blasting a deposit with powder taints whoever does it.
pub const POWDER_TAINT: i64 = 30;

/// The most brews anyone carries at once.
pub const MOST_BREWS: usize = 5;

/// Soul-Relic Tuning: what binding a piece of gear to the soul costs, in
/// ectoplasm. A tuned piece is not lost at death.
pub const TUNING_COST: u64 = 100;
