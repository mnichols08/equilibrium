//! What the world reports as having happened.

use alloc::string::String;
use alloc::vec::Vec;

use eq_clock::{Duration, Tick};
use eq_nodes::Quality;
use eq_world_graph::PlaceId;

use crate::character::CharacterId;
use crate::board::{ContractId, Lot, TradeRefusal};
use crate::combat::{FoundRefusal, NameRefusal, Refusal, ReturnRefusal, RiteRefusal, RobRefusal, TendRefusal};
use crate::balance::Mood;
use crate::creature::{BehemothNews, Being};
use crate::era::Era;
use crate::faction::{FactionNews, FactionRefusal};
use crate::pact::{Dealing, Dealt, PactRefusal};
use crate::spirit::SpiritTier;
use crate::types::{Attribute, Cause, Health, Passing, Resource, SkillKind, Standing};

/// What came of one character's action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// They came into the world.
    Joined,
    /// They are the first in a new territory, made for them. It has no
    /// name until they give it one.
    Founded,
    /// Something only a founder can do was not done.
    CannotFound {
        /// Why not.
        why: FoundRefusal,
    },
    /// They named their land.
    LandNamed {
        /// The name, as the world will keep it.
        name: String,
    },
    /// They named their house.
    HouseNamed {
        /// The name, as the world will keep it.
        name: String,
    },
    /// They invited someone to their land.
    Invited {
        /// The name invited, as the world will keep it.
        name: String,
    },
    /// They came into the world uninvited after its lands were all
    /// founded, and so begin as a spirit that has not yet lived.
    Unborn,
    /// There is no body of that person's here to bury.
    CannotBury {
        /// Whose body they meant.
        target: CharacterId,
    },
    /// They buried someone's body.
    Buried {
        /// Whose.
        target: CharacterId,
    },
    /// Their body was buried. Their next life will remember this one.
    WasBuried {
        /// Who buried them.
        by: CharacterId,
    },
    /// They walked from one place to another.
    Moved {
        /// Where they left.
        from: PlaceId,
        /// Where they arrived.
        to: PlaceId,
    },
    /// There is no exit with that label where they stand.
    NoSuchExit {
        /// What was asked for.
        label: String,
    },
    /// The exit exists but cannot be used right now.
    ExitClosed {
        /// The exit's label.
        label: String,
    },
    /// The Colossus's walls hold them: none it fights can leave.
    Walled,
    /// The Overmind's spores turned their blow onto someone else here.
    Spored {
        /// Whom it landed on.
        friend: CharacterId,
    },
    /// A shard could not be taken down that path.
    CannotShard {
        /// Why not.
        why: crate::shard::ShardRefusal,
    },
    /// They took their shard down a path.
    Pathed {
        /// Whose biome's shard.
        biome: crate::biome::Biome,
        /// Which path.
        path: crate::shard::ShardPath,
    },
    /// They took up a shard of the relic.
    TookShard {
        /// Whose biome's.
        biome: crate::biome::Biome,
    },
    /// Lava covers where the exit leads, and the living cannot go there
    /// until it cools.
    LavaBars {
        /// The exit's label.
        label: String,
    },
    /// They are still finishing their last action.
    Busy {
        /// When they will be free.
        until: Tick,
    },
    /// There is no deposit where they stand.
    NothingToGather,
    /// The deposit has too little stock to be worth working.
    TooSparse {
        /// What would have been gathered.
        resource: Resource,
    },
    /// They gathered something.
    Gathered {
        /// What was gathered.
        resource: Resource,
        /// How much went into the pack.
        amount: u64,
        /// The deposit's quality when the work began.
        quality: Quality,
        /// How much of a full haul it was, in percent: less the more
        /// they have worked this deposit lately.
        returns: u32,
    },
    /// A skill reached a new level.
    SkillRose {
        /// Which skill.
        skill: SkillKind,
        /// The new level.
        level: u32,
    },
    /// An attribute reached a new level.
    AttributeRose {
        /// Which attribute.
        attribute: Attribute,
        /// The new level.
        level: u32,
    },
    /// As a spirit, they got better at something by practising it in
    /// the afterlife.
    Practised {
        /// Which skill.
        skill: SkillKind,
        /// The level reached in the afterlife.
        level: u32,
        /// The level at which they live again.
        needed: u32,
    },
    /// Their soul came to the River of Souls, where the afterlife begins.
    CameToRiver,
    /// As a spirit, they struck a shade.
    Sparred {
        /// The damage done.
        damage: u32,
        /// The shade's health afterwards. At 0 it is gone and another
        /// has taken its place.
        left: u32,
    },
    /// There is no shade here: the living work this place, or the one
    /// asking is alive.
    NoShade,
    /// As a spirit, they drew ectoplasm from the place they are in.
    Drew {
        /// How much they drew.
        amount: u64,
        /// How much they now hold.
        held: u64,
    },
    /// They reached a new spirit tier.
    SpiritRose {
        /// The tier reached.
        tier: SpiritTier,
    },
    /// They are a spirit and have no hands for that.
    Bodiless,
    /// They are alive, so there is no body to return to or give up.
    NotDead,
    /// They were not allowed to attack.
    CannotAttack {
        /// Who they meant to attack.
        target: CharacterId,
        /// Why not.
        why: Refusal,
    },
    /// They landed a blow.
    Struck {
        /// Who they hit.
        target: CharacterId,
        /// The health it took.
        damage: u32,
    },
    /// They took a blow.
    Hurt {
        /// Who hit them.
        by: CharacterId,
        /// The health it took.
        damage: u32,
        /// The health they have left.
        health: u32,
    },
    /// There is no such creature where they stand.
    NoSuchCreature,
    /// They struck a creature.
    HitCreature {
        /// What they hit.
        being: Being,
        /// The health it took.
        damage: u32,
        /// The health the creature has left.
        left: u32,
    },
    /// They brought a creature down.
    Slew {
        /// What it was.
        being: Being,
    },
    /// A storm caught them without shelter.
    Battered {
        /// The health it took.
        damage: u32,
        /// The health they have left.
        health: u32,
    },
    /// A creature struck them.
    Mauled {
        /// What struck them.
        by: Being,
        /// The health it took.
        damage: u32,
        /// The health they have left.
        health: u32,
    },
    /// Their body lay too long and rose without them as a Body Guard.
    BodyRose,
    /// The relics here are sealed against them.
    RelicSealed,
    /// They died. Everything they carried is on the ground beside the
    /// body, and they are a spirit now.
    Died {
        /// What killed them.
        by: Cause,
        /// Where the body lies.
        place: PlaceId,
        /// How the spirit stands to the body.
        passing: Passing,
        /// When the body will be lost if the spirit has not returned.
        lost_at: Tick,
    },
    /// They could not return to their body.
    CannotReturn {
        /// Why not.
        why: ReturnRefusal,
    },
    /// Their body was lost or given up, and they began a new life.
    Reborn {
        /// Which life this is, counting the first as 1.
        life: u32,
    },
    /// A forgotten spirit stirred and is awake. Its clock is running.
    Stirred,
    /// A forgotten spirit went dormant. Its clock has stopped.
    WentDormant,
    /// A forgotten spirit recovered a memory of itself.
    Remembered {
        /// How many it has now.
        found: u32,
        /// How many it needs.
        needed: u32,
    },
    /// There is no memory to find here, or this spirit already found it.
    NothingToRemember,
    /// Only a forgotten spirit can do that.
    NotForgotten,
    /// They could not speak a name at the shrine.
    CannotName {
        /// Whose name they meant to speak.
        target: CharacterId,
        /// Why not.
        why: NameRefusal,
    },
    /// A founder gave their bloodline its name.
    BloodlineNamed {
        /// The name.
        name: String,
    },
    /// A founder raised their land's house where they stand.
    HouseRaised,
    /// A founder's dealing with another land came to nothing.
    CannotDeal {
        /// Why not.
        why: PactRefusal,
    },
    /// A founder made another land an offer that waits for its answer.
    Offered {
        /// The haven of the land it was made to.
        land: PlaceId,
        /// What was offered: an alliance or a truce.
        dealing: Dealing,
    },
    /// Another land's founder has made this founder's land an offer.
    WasOffered {
        /// The haven of the land that made it.
        land: PlaceId,
        /// What was offered: an alliance or a truce.
        dealing: Dealing,
    },
    /// They spoke a forgotten spirit's name at the shrine.
    Named {
        /// Whose name it was.
        target: CharacterId,
    },
    /// A forgotten spirit was redeemed and began a new life.
    Redeemed {
        /// Who spoke their name, or `None` if they found their own way.
        by: Option<CharacterId>,
        /// Which life this is, counting the first as 1.
        life: u32,
    },
    /// A forgotten spirit ran out of time. The character it was is gone;
    /// a new life begins with almost nothing.
    Faded {
        /// Which life this is, counting the first as 1.
        life: u32,
    },
    /// The deposit is warded and is not thriving, so it would not yield.
    Warded {
        /// What they hoped to gather.
        resource: Resource,
    },
    /// They could not hold a rite.
    CannotRite {
        /// Why not.
        why: RiteRefusal,
    },
    /// They began a rite. It needs a second person to answer it.
    RiteBegun,
    /// They answered a rite another had begun, and it is done: the
    /// deposit is mended and warded.
    RiteDone {
        /// Who began it.
        with: CharacterId,
    },
    /// A rite they began was answered and is done.
    RiteAnswered {
        /// Who answered.
        by: CharacterId,
    },
    /// They could not tend a sleeper.
    CannotTend {
        /// Who they meant to tend.
        target: CharacterId,
        /// Why not.
        why: TendRefusal,
    },
    /// They tended a sleeper.
    Tended {
        /// Whom.
        target: CharacterId,
        /// How much extra sleep the sleeper now has in hand.
        vigil: Duration,
    },
    /// Something they tried at the Contract Board was not allowed.
    CannotTrade {
        /// Why not.
        why: TradeRefusal,
    },
    /// There is no grave here to dig up.
    NoGrave,
    /// They dug up a grave and took what was in it.
    DugUp {
        /// Whose grave it was. Their own, perhaps.
        owner: CharacterId,
        /// How much of each resource they took, in pack order.
        took: [u64; Resource::ALL.len()],
    },
    /// Their grave was dug up, by them or by someone else, and it has
    /// changed them: the body is the less for it, the spirit the more.
    Unearthed {
        /// Which of Vigor, Finesse and Resilience fell.
        fell: Attribute,
        /// How many levels left it, and went to Attunement.
        levels: u32,
    },
    /// Someone dug up their grave. The life that ended there is lost
    /// to them: what it knew no longer comes back fast.
    GraveRobbed {
        /// Who did it.
        by: CharacterId,
    },
    /// They put up a reward for an escort.
    Hiring {
        /// What it pays.
        reward: Lot,
        /// Where they are going.
        to: PlaceId,
    },
    /// They took someone's escort job.
    Guarding {
        /// Who they are seeing safely there.
        client: CharacterId,
        /// What it pays.
        reward: Lot,
        /// Where to.
        to: PlaceId,
    },
    /// Someone took their escort job.
    Guarded {
        /// Who.
        by: CharacterId,
    },
    /// The escort they asked for is over. Unpaid, the reward waits for
    /// them at the board it was put up on.
    EscortOver {
        /// Whether the guard was paid: they arrived together.
        paid: bool,
    },
    /// They saw their client safely there and were paid, or the job
    /// came to nothing.
    EscortDone {
        /// Who they were guarding.
        client: CharacterId,
        /// What they were paid, if they were.
        reward: Option<Lot>,
    },
    /// The one guarding them is dead. The job is open again.
    GuardLost,
    /// They put a price on someone's head.
    BountyPosted {
        /// Whose head.
        on: CharacterId,
        /// What it pays.
        reward: Lot,
    },
    /// Someone has put a price on their head.
    Hunted {
        /// What their death now pays.
        reward: Lot,
    },
    /// They killed someone with a price on their head. The reward waits
    /// for them at the board where it was posted.
    BountyEarned {
        /// Whose head it was.
        on: CharacterId,
        /// What it paid.
        reward: Lot,
        /// The haven whose board holds it.
        at: PlaceId,
    },
    /// They pinned a contract to the board.
    Posted {
        /// Its number.
        id: ContractId,
        /// What it offers.
        give: Lot,
        /// What it asks.
        want: Lot,
    },
    /// They accepted a contract: paid its price and took what it held.
    Accepted {
        /// Its number.
        id: ContractId,
        /// What they paid.
        paid: Lot,
        /// What they got.
        got: Lot,
    },
    /// A contract of theirs was accepted. The price waits at the board.
    Filled {
        /// Its number.
        id: ContractId,
        /// Who accepted it.
        by: CharacterId,
        /// What is waiting for them.
        earned: Lot,
    },
    /// They took down a contract of their own and had back what it held.
    Withdrew {
        /// Its number.
        id: ContractId,
        /// What came back.
        back: Lot,
    },
    /// They collected what the board held for them.
    Collected {
        /// How much of each resource, in pack order.
        spoils: [u64; Resource::ALL.len()],
    },
    /// Digging an outsider's third haul running at one seam underground
    /// brought the roof down on them.
    CaveIn {
        /// The health it took.
        harm: u32,
    },
    /// Something a spirit tried to do to the living was not done.
    CannotHaunt {
        /// Why not.
        why: crate::spirit::HauntRefusal,
    },
    /// They left a sign where they stand.
    Beckoned,
    /// They shielded someone living.
    Shielded {
        /// Whom.
        target: CharacterId,
    },
    /// A spirit shielded them.
    ShieldedBy {
        /// Who.
        by: CharacterId,
    },
    /// They took a body for a moment and struck.
    Manifested {
        /// Whom they struck.
        target: CharacterId,
        /// How hard it landed.
        damage: u32,
    },
    /// They could not give their life for the land.
    CannotAscend {
        /// Why not.
        why: crate::combat::AscendRefusal,
    },
    /// Someone gave their life to bless the land they stand in.
    LandBlessed {
        /// Who gave it.
        by: CharacterId,
    },
    /// A contract of theirs nobody accepted has come down. What it held
    /// waits at the board for them to collect.
    ContractExpired {
        /// Its number.
        id: ContractId,
        /// What it held.
        give: Lot,
        /// The board's place.
        at: PlaceId,
    },
    /// Something could not be refined or made.
    CannotCraft {
        /// Why not.
        why: crate::combat::CraftRefusal,
    },
    /// Working a deposit turned up some of its land's own common ground.
    TurnedUp {
        /// What.
        resource: Resource,
        /// How much.
        amount: u64,
    },
    /// They named a place in their land.
    LandmarkNamed {
        /// What they named it.
        name: String,
    },
    /// They named the Seventh.
    SeventhNamed {
        /// Its name.
        name: String,
    },
    /// Only the first of the Seventh names it, once.
    CannotNameSeventh,
    /// They brought down a beast and took its hides and meat.
    Skinned {
        /// Hides taken.
        hides: u64,
        /// Meat taken.
        meat: u64,
    },
    /// They ate, and mended.
    Ate {
        /// Health after.
        health: u32,
    },
    /// They have no meat to eat.
    NothingToEat,
    /// They cut a ward glyph at their keep.
    WardedKeep {
        /// Until when it holds.
        until: Tick,
    },
    /// A spirit storm scattered some of their ectoplasm.
    StormScattered {
        /// How much.
        lost: u64,
    },
    /// The stone could not be read, or the journal given.
    CannotDecipher {
        /// Why.
        why: crate::lore::LoreRefusal,
    },
    /// They read a Lore Shard into their journal.
    ReadLore {
        /// Which.
        id: crate::lore::LoreId,
        /// How many of that land's text they have read now.
        read: u8,
    },
    /// They read a land's Ruin Inscription.
    ReadInscription {
        /// The land's haven.
        land: PlaceId,
        /// Whether they found its hidden vault.
        vault: bool,
    },
    /// They gave their faction's library what their journal held.
    Donated {
        /// How many shards were new to it.
        shards: u32,
    },
    /// Their practice was refused.
    CannotPractice {
        /// Why.
        why: crate::bloodline::PracticeRefusal,
    },
    /// They worked their bloodline's practice.
    Practiced {
        /// Whose practice.
        blood: crate::bloodline::Bloodline,
        /// How many it touched.
        touched: u32,
    },
    /// Something could not be brewed, used or cut.
    CannotBrew {
        /// Why not.
        why: crate::alchemy::AlchemyRefusal,
    },
    /// They brewed something.
    Brewed {
        /// What.
        brew: crate::alchemy::Brew,
    },
    /// They drank or used something brewed.
    UsedBrew {
        /// What.
        brew: crate::alchemy::Brew,
        /// What it brought them, if it was gathered.
        gained: u64,
    },
    /// They cut a glyph into gear.
    Inscribed {
        /// Into what.
        gear: crate::crafting::Gear,
    },
    /// They put up a supply order.
    Ordered {
        /// Its number.
        id: ContractId,
        /// What it wants.
        want: Lot,
        /// What it pays.
        pay: Lot,
    },
    /// They delivered a supply order and were paid.
    Supplied {
        /// Its number.
        id: ContractId,
        /// What they delivered.
        gave: Lot,
        /// What they were paid.
        paid: Lot,
    },
    /// They put up a cleansing contract.
    CleansingPosted {
        /// Its number.
        id: ContractId,
        /// What it pays.
        reward: Lot,
    },
    /// A cleansing contract paid them their share; it waits at its board.
    CleansingPaid {
        /// Their share.
        reward: Lot,
    },
    /// The market would not barter.
    CannotBarter {
        /// Why not.
        why: crate::market::BarterRefusal,
    },
    /// They bartered at the market.
    Bartered {
        /// What they sold.
        gave: Lot,
        /// What they got for it.
        got: Lot,
    },
    /// They refined a batch.
    Refined {
        /// What was used.
        used: Lot,
        /// What it became.
        made: Lot,
    },
    /// They made a piece of gear.
    Crafted {
        /// What.
        gear: crate::crafting::Gear,
    },
    /// They bound a piece of their gear to their soul.
    Tuned {
        /// What.
        gear: crate::crafting::Gear,
    },
    /// Beaten down with Resolve in them, they rallied.
    Rallied {
        /// What it mended.
        mended: u32,
    },
    /// The route guards on the Meeting Ground struck them for an unjust blow.
    RouteGuardsStruck {
        /// The health it took.
        harm: u32,
    },
    /// They locked their house, or opened it again.
    HouseLocked {
        /// Locked or not.
        locked: bool,
    },
    /// They gave someone a key to their house, or took it back.
    Keyed {
        /// Whom.
        name: String,
        /// Given or taken back.
        given: bool,
    },
    /// They dug a tunnel round a lair.
    Tunnelled {
        /// Where it comes out.
        to: PlaceId,
        /// What the shaken roof took from them.
        harm: u32,
    },
    /// They could not dig a tunnel.
    CannotTunnel {
        /// Why not.
        why: TunnelRefusal,
    },
    /// The Forest's vines entangled them for standing still.
    Entangled {
        /// The health it took.
        harm: u32,
    },
    /// A shadow of them stepped out of the Wetlands' mirrors.
    ShadowDuplicate,
    /// A fight rang through the rock of the caves they are in.
    HeardFighting {
        /// Where.
        at: PlaceId,
    },
    /// They set out from home as a caravan.
    SetOut {
        /// How much they carry.
        load: u64,
    },
    /// Their caravan reached another land's market, and was paid more.
    Delivered {
        /// How much more it paid.
        bonus: u64,
    },
    /// They could not set out as a caravan.
    CannotCaravan {
        /// Why not.
        why: CaravanRefusal,
    },
    /// Their blow found the gap in a guard and landed as a critical.
    Critical {
        /// Whom.
        target: CharacterId,
    },
    /// A piece of their gear wore through and broke.
    GearBroke {
        /// What.
        gear: crate::crafting::Gear,
    },
    /// They added their voice to an Ancestral Rite.
    Communed {
        /// How many bloodlines the rite holds now.
        bloodlines: usize,
    },
    /// An Ancestral Rite they were in was completed: the land's dead are
    /// laid to rest, and it cost them.
    AncestralDone {
        /// The corruption lifted from the land.
        lifted: i64,
    },
    /// An Ancestral Rite they were in unsealed the land's old vault.
    VaultUnsealed {
        /// Their share of what was in it.
        share: crate::board::Lot,
    },
    /// Striking someone who was not fair game earned them infamy.
    Infamy {
        /// How much they have now.
        infamy: u32,
    },
    /// Their infamy has made them an outlaw.
    Outlawed,
    /// Their infamy has faded below an outlaw's.
    Pardoned,
    /// They picked up what lay on the ground.
    Took {
        /// How much of each resource, in pack order.
        spoils: [u64; Resource::ALL.len()],
    },
    /// There was nothing on the ground to pick up.
    NothingToTake,
    /// They are asleep and must wake before doing that.
    Asleep,
    /// They settled down to sleep.
    LayDown {
        /// When sleep begins, if nothing disturbs them first.
        asleep_at: Tick,
    },
    /// They tried to wake but were not lying down.
    NotAsleep,
    /// They woke, or got up before sleep came.
    Woke {
        /// How long they slept. Zero if sleep never came.
        slept: Duration,
        /// How rested they now are, 0 to 100.
        rested: u32,
        /// Levels lost across body skills and attributes to lying too long.
        wasted: u32,
    },
    /// They were not allowed to rob someone.
    CannotRob {
        /// Whose pack they meant to go through.
        target: CharacterId,
        /// Why not.
        why: RobRefusal,
    },
    /// They went through a sleeper's pack.
    Stole {
        /// Whose pack it was.
        target: CharacterId,
        /// How much of each resource they took, in pack order.
        spoils: [u64; Resource::ALL.len()],
    },
    /// Their pack was emptied while they slept. They do not learn by whom.
    Robbed,
    /// Their taint carried them from one standing to another.
    StandingChanged {
        /// Their standing before.
        from: Standing,
        /// Their standing now.
        to: Standing,
    },
    /// A charter, an oath or a marker could not be dealt with.
    CannotSwear {
        /// Why not.
        why: FactionRefusal,
    },
    /// They opened a charter here and signed it first.
    CharterOpened {
        /// What it is called.
        name: String,
    },
    /// They signed a charter: as one of its signatories while it is
    /// unformed, as a member once it is.
    Signed {
        /// What it is called.
        name: String,
        /// How many have signed it before it was formed, them included.
        signatories: usize,
        /// How many bloodlines are among them.
        bloodlines: usize,
    },
    /// They put this into their faction's vault.
    Gave {
        /// What.
        lot: Lot,
    },
    /// They set their faction's marker where they stand.
    Claimed,
    /// They broke their oath, or took back their signature.
    Forsook {
        /// What they turned their back on.
        name: String,
        /// Whether it had been formed: only a formed faction makes an
        /// oathbreaker.
        formed: bool,
    },
    /// They set to breaking a faction's marker.
    BeganBreaking {
        /// Whose.
        faction: String,
        /// When it will give, if they are still at it.
        done_at: Tick,
    },
    /// They broke a faction's marker, and the ore that went into it is theirs.
    BrokeMarker {
        /// Whose it was.
        faction: String,
        /// What came out of it.
        spoils: Lot,
    },
}

impl Outcome {
    /// Whether this is the world saying no: the action was not taken, and
    /// nothing changed but the telling of it.
    ///
    /// Every outcome is named here, so a new one must be placed on one
    /// side or the other before the game builds.
    pub const fn is_refusal(&self) -> bool {
        match self {
            Self::CannotHaunt { .. }
            | Self::CannotCraft { .. }
            | Self::CannotBarter { .. }
            | Self::CannotCaravan { .. }
            | Self::CannotTunnel { .. }
            | Self::CannotAscend { .. }
            | Self::CannotFound { .. }
            | Self::CannotBury { .. }
            | Self::NoSuchExit { .. }
            | Self::ExitClosed { .. }
            | Self::LavaBars { .. }
            | Self::Walled
            | Self::NothingToEat
            | Self::CannotNameSeventh
            | Self::CannotShard { .. }
            | Self::CannotBrew { .. }
            | Self::CannotPractice { .. }
            | Self::CannotDecipher { .. }
            | Self::Busy { .. }
            | Self::NothingToGather { .. }
            | Self::TooSparse { .. }
            | Self::NoShade { .. }
            | Self::Bodiless { .. }
            | Self::NotDead { .. }
            | Self::CannotAttack { .. }
            | Self::NoSuchCreature { .. }
            | Self::CannotReturn { .. }
            | Self::NothingToRemember { .. }
            | Self::NotForgotten { .. }
            | Self::CannotName { .. }
            | Self::CannotDeal { .. }
            | Self::Warded { .. }
            | Self::CannotRite { .. }
            | Self::CannotTend { .. }
            | Self::CannotTrade { .. }
            | Self::NoGrave { .. }
            | Self::NothingToTake { .. }
            | Self::Asleep { .. }
            | Self::NotAsleep { .. }
            | Self::CannotRob { .. }
            | Self::CannotSwear { .. } => true,
            Self::Joined { .. }
            | Self::Founded { .. }
            | Self::LandNamed { .. }
            | Self::HouseNamed { .. }
            | Self::Invited { .. }
            | Self::Unborn { .. }
            | Self::Buried { .. }
            | Self::WasBuried { .. }
            | Self::Moved { .. }
            | Self::Gathered { .. }
            | Self::SkillRose { .. }
            | Self::AttributeRose { .. }
            | Self::Practised { .. }
            | Self::CameToRiver { .. }
            | Self::Sparred { .. }
            | Self::Drew { .. }
            | Self::SpiritRose { .. }
            | Self::Struck { .. }
            | Self::Hurt { .. }
            | Self::HitCreature { .. }
            | Self::Slew { .. }
            | Self::Battered { .. }
            | Self::Mauled { .. }
            | Self::BodyRose { .. }
            | Self::RelicSealed { .. }
            | Self::Died { .. }
            | Self::Reborn { .. }
            | Self::Stirred { .. }
            | Self::WentDormant { .. }
            | Self::Remembered { .. }
            | Self::BloodlineNamed { .. }
            | Self::HouseRaised { .. }
            | Self::Offered { .. }
            | Self::WasOffered { .. }
            | Self::Named { .. }
            | Self::Redeemed { .. }
            | Self::Faded { .. }
            | Self::RiteBegun { .. }
            | Self::RiteDone { .. }
            | Self::RiteAnswered { .. }
            | Self::Tended { .. }
            | Self::DugUp { .. }
            | Self::Unearthed { .. }
            | Self::GraveRobbed { .. }
            | Self::Hiring { .. }
            | Self::Guarding { .. }
            | Self::Guarded { .. }
            | Self::EscortOver { .. }
            | Self::EscortDone { .. }
            | Self::GuardLost { .. }
            | Self::BountyPosted { .. }
            | Self::Hunted { .. }
            | Self::BountyEarned { .. }
            | Self::Posted { .. }
            | Self::Accepted { .. }
            | Self::Filled { .. }
            | Self::Withdrew { .. }
            | Self::Collected { .. }
            | Self::CaveIn { .. }
            | Self::Refined { .. }
            | Self::Bartered { .. }
            | Self::Ordered { .. }
            | Self::Brewed { .. }
            | Self::Practiced { .. }
            | Self::ReadLore { .. }
            | Self::StormScattered { .. }
            | Self::WardedKeep { .. }
            | Self::Skinned { .. }
            | Self::TurnedUp { .. }
            | Self::Ate { .. }
            | Self::SeventhNamed { .. }
            | Self::LandmarkNamed { .. }
            | Self::ReadInscription { .. }
            | Self::Donated { .. }
            | Self::UsedBrew { .. }
            | Self::Inscribed { .. }
            | Self::Supplied { .. }
            | Self::CleansingPosted { .. }
            | Self::CleansingPaid { .. }
            | Self::Spored { .. }
            | Self::TookShard { .. }
            | Self::Pathed { .. }
            | Self::Crafted { .. }
            | Self::Tuned { .. }
            | Self::GearBroke { .. }
            | Self::Critical { .. }
            | Self::SetOut { .. }
            | Self::HeardFighting { .. }
            | Self::Entangled { .. }
            | Self::Tunnelled { .. }
            | Self::HouseLocked { .. }
            | Self::RouteGuardsStruck { .. }
            | Self::Rallied { .. }
            | Self::Keyed { .. }
            | Self::ShadowDuplicate
            | Self::Delivered { .. }
            | Self::ContractExpired { .. }
            | Self::LandBlessed { .. }
            | Self::Beckoned { .. }
            | Self::Shielded { .. }
            | Self::ShieldedBy { .. }
            | Self::Manifested { .. }
            | Self::Communed { .. }
            | Self::AncestralDone { .. }
            | Self::VaultUnsealed { .. }
            | Self::Infamy { .. }
            | Self::Outlawed { .. }
            | Self::Pardoned { .. }
            | Self::Took { .. }
            | Self::LayDown { .. }
            | Self::Woke { .. }
            | Self::Stole { .. }
            | Self::Robbed { .. }
            | Self::StandingChanged { .. }
            | Self::CharterOpened { .. }
            | Self::Signed { .. }
            | Self::Gave { .. }
            | Self::Claimed { .. }
            | Self::Forsook { .. }
            | Self::BeganBreaking { .. }
            | Self::BrokeMarker { .. } => false,
        }
    }
}

/// Something that happened in the world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Something one character did or experienced.
    Character {
        /// Who it happened to.
        who: CharacterId,
        /// What happened.
        outcome: Outcome,
    },
    /// Two lands changed how they stand to each other. Everyone who
    /// belongs to either hears of it, wherever they are.
    Pact {
        /// The haven of the land whose founder spoke last.
        by: PlaceId,
        /// The haven of the other land.
        with: PlaceId,
        /// What they are to each other now.
        dealt: Dealt,
    },
    /// The world itself changed, pushed by the peace and war between
    /// its lands. Everyone feels it.
    MoodChanged {
        /// What it was like.
        from: Mood,
        /// What it is like now.
        to: Mood,
    },
    /// The world passed from one era into another. Everyone knows it.
    EraChanged {
        /// The era that ended.
        from: Era,
        /// The era that began.
        to: Era,
    },
    /// A storm tore at everything that can be worked. Everyone feels it.
    Storm,
    /// A volcanic land erupted: its corruption is gone, and lava covers
    /// some of its wild places. Everyone standing in the land feels it.
    Erupted {
        /// The land's haven.
        anchor: PlaceId,
        /// The places lava now covers.
        places: Vec<PlaceId>,
    },
    /// A land began to die (an Ecosystem Decay Event), or recovered.
    /// Everyone standing in it feels it.
    Decay {
        /// The land's haven.
        anchor: PlaceId,
        /// Whether it began.
        began: bool,
    },
    /// A spirit storm swept a land heavy with its dead. Everyone standing
    /// in it feels it.
    SpiritStorm {
        /// The land's haven.
        anchor: PlaceId,
    },
    /// The siege window opened or shut. Everyone hears.
    SiegeWindow {
        /// Whether it opened.
        open: bool,
    },
    /// The relic was made whole and the Paradox State began, or the
    /// Paradox State passed. Everyone feels it.
    Revelation {
        /// Whether it began.
        began: bool,
    },
    /// Something happened to a shard of the relic. Everyone hears.
    Shard {
        /// Which shard, by its biome.
        biome: crate::biome::Biome,
        /// Where.
        place: PlaceId,
        /// What.
        news: crate::shard::ShardNews,
    },
    /// The lava over a place has cooled to fresh ground. Those there see it.
    LavaCooled {
        /// Where.
        place: PlaceId,
    },
    /// Frontier Convergence: living people of two founded lands met for the
    /// first time. The whole world hears of it.
    Converged {
        /// The haven of the land whose person arrived.
        first: PlaceId,
        /// The haven of the land whose person was there.
        second: PlaceId,
        /// Where they met.
        place: PlaceId,
    },
    /// A land's house fell to ruin. Its people hear of it, wherever they are.
    HouseRuined {
        /// The land's haven.
        anchor: PlaceId,
        /// Where the house stood.
        place: PlaceId,
    },
    /// The Behemoth rose, fed or fell. Everyone hears of it.
    Behemoth {
        /// Where.
        place: PlaceId,
        /// What happened.
        news: BehemothNews,
    },
    /// Something happened to a faction. Everyone sworn to it hears,
    /// wherever they are.
    Faction {
        /// What it is called.
        name: String,
        /// Who was sworn to it when it happened.
        members: alloc::vec::Vec<CharacterId>,
        /// What happened.
        news: FactionNews,
    },
    /// A command named a character who does not exist.
    UnknownCharacter {
        /// The id that was asked for.
        who: CharacterId,
    },
    /// A deposit became more or less worn.
    DepositChanged {
        /// Where the deposit is.
        place: PlaceId,
        /// What it gives.
        resource: Resource,
        /// Its quality before.
        from: Quality,
        /// Its quality now.
        to: Quality,
    },
    /// The zone moved from one vitality band to another.
    VitalityChanged {
        /// The anchor of the zone it happened in.
        anchor: PlaceId,
        /// The band before.
        from: Health,
        /// The band now.
        to: Health,
    },
    /// A creature came into the world.
    CreatureAppeared {
        /// Where.
        place: PlaceId,
        /// What it is.
        being: Being,
    },
    /// A creature left the world without being brought down.
    CreatureGone {
        /// Where it stood.
        place: PlaceId,
        /// What it was.
        being: Being,
    },
    /// A cyclic exit opened or closed.
    PassageChanged {
        /// The place the exit leaves.
        place: PlaceId,
        /// The exit's label.
        label: String,
        /// Whether it is now open.
        open: bool,
    },
}

/// Why someone could not set out as a caravan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaravanRefusal {
    /// Caravans set out from their own land's haven.
    NotAtHome,
    /// They carry too little to be worth the road.
    TooLight,
    /// They are a caravan already.
    AlreadyOnTheRoad,
}

/// Why someone could not dig a tunnel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TunnelRefusal {
    /// Tunnels are dug in the caverns, and nowhere else.
    NotUnderground,
    /// There is no way of that name here.
    NoSuchWay,
    /// That way leads into no lair.
    NoLair,
    /// There is no open ground beyond the lair to dig to.
    NoWayBeyond,
    /// A tunnel leaves here already.
    AlreadyTunnelled,
    /// The dead dig nothing.
    NoBody,
    /// They do not know enough of mining.
    Unskilled,
    /// They do not carry the shoring.
    TooLittle,
}
