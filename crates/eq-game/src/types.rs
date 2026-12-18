//! The nouns of the game.

use eq_nodes::Node;

/// Something that can be gathered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Resource {
    /// Heavy ore from the cliff foot.
    Ore,
    /// Sea-dried wood from the wrack line.
    Driftwood,
    /// Kelp from the shallows.
    Kelp,
    /// Tide-glass from the cave walls: the shoreline's rare ground.
    Tideglass,
    /// Pyre-gem from the vents of the Volcanic Highlands.
    Pyregem,
    /// Lumin-crystal from the deep Subterranean Caverns.
    Lumincrystal,
    /// Mirror-sand from the pools of the Reflective Wetlands.
    Mirrorsand,
    /// Fossil bone from the cracked floor of the Salt Flats.
    Fossil,
    /// Heartwood from the oldest trees of the Bioluminescent Forest.
    Heartwood,
    /// Iron, smelted from heavy ore.
    Iron,
    /// Planks, sawn from driftwood.
    Planks,
    /// Rope, twisted from kelp.
    Rope,
    /// A hide, taken from a beast brought down (Fauna Hunting).
    Hide,
    /// Meat, taken from a beast brought down. Eaten, it mends.
    Meat,
    /// Leather, tanned from hides (Weaving & Tanning).
    Leather,
    /// Obsidian, turned up with the ore of the Volcanic Highlands.
    Obsidian,
    /// Sulphur, turned up with the ore of the Subterranean Caverns.
    Sulphur,
    /// Bog iron, turned up with the ore of the Reflective Wetlands. It
    /// smelts richer than ore.
    BogIron,
    /// Salt, left on the kelp of the Salt Flats.
    Salt,
    /// Resin, oozing from the driftwood of the Bioluminescent Forest
    /// (Botanical Cleansing).
    Resin,
}

impl Resource {
    /// Every resource, in pack order.
    pub const ALL: [Self; 20] = [
        Self::Ore,
        Self::Driftwood,
        Self::Kelp,
        Self::Tideglass,
        Self::Pyregem,
        Self::Lumincrystal,
        Self::Mirrorsand,
        Self::Fossil,
        Self::Heartwood,
        Self::Iron,
        Self::Planks,
        Self::Rope,
        Self::Hide,
        Self::Meat,
        Self::Leather,
        Self::Obsidian,
        Self::Sulphur,
        Self::BogIron,
        Self::Salt,
        Self::Resin,
    ];

    /// What is refined from what is gathered.
    pub const REFINED: [Self; 4] = [Self::Iron, Self::Planks, Self::Rope, Self::Leather];

    /// Whether this is refined from something gathered, not gathered itself.
    pub const fn is_refined(self) -> bool {
        matches!(self, Self::Iron | Self::Planks | Self::Rope | Self::Leather)
    }

    /// The rare things, one to each biome, found deepest in a land.
    pub const RARE: [Self; 6] = [Self::Tideglass, Self::Pyregem, Self::Lumincrystal, Self::Mirrorsand, Self::Fossil, Self::Heartwood];

    /// Whether this is one of the rare things a land holds deepest in.
    pub const fn is_rare(self) -> bool {
        matches!(self, Self::Tideglass | Self::Pyregem | Self::Lumincrystal | Self::Mirrorsand | Self::Fossil | Self::Heartwood)
    }

    /// Position in [`Resource::ALL`].
    pub const fn index(self) -> usize {
        self as usize
    }

    /// The name shown to players.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ore => "heavy ore",
            Self::Driftwood => "driftwood",
            Self::Kelp => "kelp",
            Self::Tideglass => "tide-glass",
            Self::Pyregem => "pyre-gem",
            Self::Lumincrystal => "lumin-crystal",
            Self::Mirrorsand => "mirror-sand",
            Self::Fossil => "fossil bone",
            Self::Heartwood => "heartwood",
            Self::Iron => "iron",
            Self::Planks => "planks",
            Self::Rope => "rope",
            Self::Hide => "hides",
            Self::Meat => "meat",
            Self::Leather => "leather",
            Self::Obsidian => "obsidian",
            Self::Sulphur => "sulphur",
            Self::BogIron => "bog iron",
            Self::Salt => "salt",
            Self::Resin => "resin",
        }
    }
}

/// A skill trained by use.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SkillKind {
    /// Breaking rock.
    Mining,
    /// Collecting what grows and washes up.
    Foraging,
    /// Landing a blow where it counts.
    Fighting,
    /// Bringing down beasts and taking what they give (Fauna Hunting).
    Hunting,
    /// Smelting ore into iron and working it into gear.
    Metallurgy,
    /// Weaving rope and tanning hides (Weaving & Tanning).
    Weaving,
    /// Sawing planks, raising walls and building siege engines (Masonry & Siege).
    Masonry,
    /// Brewing draughts, cleansers and powder (Alchemy & Mutagens).
    Alchemy,
    /// Cutting glyphs and wards (Runeforging).
    Runeforging,
    /// Fighting with a blade.
    HeavyWeapons,
    /// Taking blows in mail.
    HeavyArmor,
    /// Taking blows and living (Shield and Defensive Arts).
    Defense,
    /// Fighting quick and light, without a blade (Dual Finesse Weapons).
    DualFinesse,
    /// Moving through the wild unseen (Stealth and Movement).
    Stealth,
    /// Running beasts down (Trapping and Tracking).
    Tracking,
    /// Working a bloodline's practice.
    EssenceManipulation,
    /// Drawing on the leylines (Elemental Weaving).
    ElementalWeaving,
    /// Reading the old writing and raising one's voice in the rites.
    AttunementFocus,
}

impl SkillKind {
    /// Every skill, in display order.
    pub const ALL: [Self; 18] = [
        Self::Mining,
        Self::Foraging,
        Self::Fighting,
        Self::Hunting,
        Self::Metallurgy,
        Self::Weaving,
        Self::Masonry,
        Self::Alchemy,
        Self::Runeforging,
        Self::HeavyWeapons,
        Self::HeavyArmor,
        Self::Defense,
        Self::DualFinesse,
        Self::Stealth,
        Self::Tracking,
        Self::EssenceManipulation,
        Self::ElementalWeaving,
        Self::AttunementFocus,
    ];

    /// Whether it is a combat skill, under the combat cap; the rest are
    /// profession skills, under theirs (design doc 2.2).
    pub const fn is_combat(self) -> bool {
        matches!(
            self,
            Self::Fighting
                | Self::HeavyWeapons
                | Self::HeavyArmor
                | Self::Defense
                | Self::DualFinesse
                | Self::Stealth
                | Self::Tracking
                | Self::EssenceManipulation
                | Self::ElementalWeaving
                | Self::AttunementFocus
        )
    }

    /// Position in [`SkillKind::ALL`].
    pub const fn index(self) -> usize {
        self as usize
    }

    /// The name shown to players.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Mining => "mining",
            Self::Foraging => "foraging",
            Self::Fighting => "fighting",
            Self::Hunting => "hunting",
            Self::Metallurgy => "metallurgy",
            Self::Weaving => "weaving",
            Self::Masonry => "masonry",
            Self::Alchemy => "alchemy",
            Self::Runeforging => "runeforging",
            Self::HeavyWeapons => "heavy arms",
            Self::HeavyArmor => "heavy armor",
            Self::Defense => "defense",
            Self::DualFinesse => "finesse arms",
            Self::Stealth => "stealth",
            Self::Tracking => "tracking",
            Self::EssenceManipulation => "essence",
            Self::ElementalWeaving => "elemental",
            Self::AttunementFocus => "focus",
        }
    }
}

/// One of the six core attributes.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Attribute {
    /// Strength and stamina.
    Vigor,
    /// Precision and speed.
    Finesse,
    /// Toughness.
    Resilience,
    /// Sensitivity to essence.
    Attunement,
    /// Mental fortitude.
    Willpower,
    /// The pull of the bloodline.
    Lineage,
}

impl Attribute {
    /// Every attribute, in display order.
    pub const ALL: [Self; 6] =
        [Self::Vigor, Self::Finesse, Self::Resilience, Self::Attunement, Self::Willpower, Self::Lineage];

    /// Position in [`Attribute::ALL`].
    pub const fn index(self) -> usize {
        self as usize
    }

    /// The name shown to players.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Vigor => "Vigor",
            Self::Finesse => "Finesse",
            Self::Resilience => "Resilience",
            Self::Attunement => "Attunement",
            Self::Willpower => "Willpower",
            Self::Lineage => "Lineage",
        }
    }
}

/// How safe a place is. Nothing reads this until sleeping and combat
/// arrive; it is recorded now so places never need reshaping.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Safety {
    /// No harm can come to anyone here.
    Haven,
    /// Wilderness near shelter.
    Buffer,
    /// Fully exposed.
    Contested,
}

impl Safety {
    /// The name shown to players.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Haven => "haven",
            Self::Buffer => "wilderness",
            Self::Contested => "contested",
        }
    }
}

/// The state of the zone as a whole, from its vitality.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Health {
    /// Vitality 0 to 30.
    Collapsed,
    /// Vitality 31 to 80.
    Balanced,
    /// Vitality 81 to 100.
    Peak,
}

/// How the land regards a character, from their taint.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Standing {
    /// Little or no taint. Cannot be attacked outside contested places.
    Clean,
    /// Enough taint that anyone may challenge them in the wilderness.
    Marked,
}

/// How a spirit stands to the body it left, decided at the moment of death.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Passing {
    /// Someone else was near. The spirit stays by the body and can soon
    /// return to it.
    Tethered,
    /// Nobody was near. The spirit is pulled to the zone's anchor and
    /// must make its own way back.
    Severed,
    /// The zone had collapsed. The spirit is pulled to the anchor and
    /// held there a while before it can go back.
    Corrupted,
    /// The body died in its sleep, unattended. There is nothing to go
    /// back to: the spirit must redeem itself or fade.
    Forgotten,
    /// They gave up their body entirely to bless their land: nothing is
    /// left of it, and the next life remembers this one.
    Ascended,
}

/// What killed someone.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cause {
    /// Another character.
    Character(crate::character::CharacterId),
    /// Sleeping until the body gave out.
    LongSleep,
    /// A creature.
    Creature(crate::creature::Being),
    /// They gave their life to bless their land.
    Ascension,
}

/// A resource node and what it gives.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deposit {
    /// What is gathered here.
    pub resource: Resource,
    /// The stock and its wear.
    pub node: Node,
    /// Until when a rite's ward lies on the deposit. A warded deposit
    /// yields only to careful hands.
    pub warded_until: eq_clock::Tick,
    /// Who has begun a rite here that nobody has yet answered, and when.
    pub rite_begun: Option<(crate::character::CharacterId, eq_clock::Tick)>,
}

impl Deposit {
    /// Whether the deposit could be worked without harm: it is pristine
    /// and at least half full. This is what a ward insists on.
    pub fn is_thriving(&self) -> bool {
        self.node.quality() == eq_nodes::Quality::Pristine && self.node.stock() * 2 >= self.node.capacity()
    }

    /// Whether the deposit is hard pressed enough for a rite and has no
    /// ward on it at `now`.
    pub fn needs_rite(&self, now: eq_clock::Tick) -> bool {
        !self.is_warded(now) && crate::haul::pressure_percent(&self.node) >= crate::content::RITE_NEEDS_PRESSURE
    }

    /// Whether a rite's ward lies on the deposit at `now`.
    pub fn is_warded(&self, now: eq_clock::Tick) -> bool {
        now < self.warded_until
    }

    /// Who has begun a rite here that is still waiting to be answered.
    pub fn rite_open(&self, now: eq_clock::Tick) -> Option<crate::character::CharacterId> {
        self.rite_begun
            .filter(|(_, begun)| now.since(*begun) <= crate::content::RITE_WINDOW)
            .map(|(who, _)| who)
    }
}

/// One location on the map.
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// Short name.
    pub name: &'static str,
    /// What a visitor sees.
    pub description: &'static str,
    /// How safe it is.
    pub safety: Safety,
    /// What can be gathered, if anything.
    pub deposit: Option<Deposit>,
    /// The creature that makes its home here, if any.
    pub lair: Option<crate::creature::CreatureKind>,
    /// Where it sits on a map seen from above: `x` grows east, `y` grows
    /// south. Only for drawing; the rules never read it.
    pub position: (i32, i32),
}
