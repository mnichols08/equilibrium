//! The six kinds of country a land can be.
//!
//! Every founded land is the country of its bloodline: the Tidal line's is
//! the Rocky Shoreline, the Ash line's the Volcanic Highlands, and so on.
//! A biome decides what a land is called and looks like, and the rare thing
//! that lies deepest in it. The common ground (ore, wood, kelp) is shared,
//! in the same amounts everywhere, so what the bots showed about a land's
//! carrying capacity holds in every biome.

use crate::bloodline::Bloodline;
use crate::types::Resource;

/// A kind of country.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Biome {
    /// Craggy coast, surging tides, flooded caves. The Tidal line's.
    #[default]
    Shoreline,
    /// Basalt, lava and sulphur. The Ash line's.
    Volcanic,
    /// Deep earth, crystal and underground rivers. The Stone line's.
    Caverns,
    /// Still marsh and mirror-lakes. The Lunar line's.
    Wetlands,
    /// Sun-baked plains and wind. The Nomadic line's.
    SaltFlats,
    /// Giant canopy and glowing fungus. The Covenant line's.
    Forest,
}

/// A place's name and what a visitor sees.
pub(crate) type Scene = (&'static str, &'static str);

/// The places a biome's lands are made of.
pub(crate) struct Scenes {
    pub havens: &'static [Scene],
    pub ore: &'static [Scene],
    pub wood: &'static [Scene],
    pub kelp: &'static [Scene],
    pub rare: &'static [Scene],
}

impl Biome {
    /// What working `resource` in a land of this biome turns up alongside,
    /// one for every `BYPRODUCT_EVERY` hauled: the land's own common ground.
    pub const fn byproduct(self, resource: Resource) -> Option<Resource> {
        match (self, resource) {
            (Self::Volcanic, Resource::Ore) => Some(Resource::Obsidian),
            (Self::Caverns, Resource::Ore) => Some(Resource::Sulphur),
            (Self::Wetlands, Resource::Ore) => Some(Resource::BogIron),
            (Self::SaltFlats, Resource::Kelp) => Some(Resource::Salt),
            (Self::Forest, Resource::Driftwood) => Some(Resource::Resin),
            _ => None,
        }
    }

    /// Every biome, in the order of the bloodlines whose country they are.
    pub const ALL: [Self; 6] = [Self::Shoreline, Self::Forest, Self::Volcanic, Self::Caverns, Self::Wetlands, Self::SaltFlats];

    /// The country of a bloodline.
    pub const fn of(bloodline: Bloodline) -> Self {
        match bloodline {
            Bloodline::Tidal => Self::Shoreline,
            Bloodline::Covenant => Self::Forest,
            Bloodline::Ash => Self::Volcanic,
            Bloodline::Stone => Self::Caverns,
            Bloodline::Lunar => Self::Wetlands,
            Bloodline::Nomadic => Self::SaltFlats,
        }
    }

    /// The name shown to players.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Shoreline => "the Rocky Shoreline",
            Self::Volcanic => "the Volcanic Highlands",
            Self::Caverns => "the Subterranean Caverns",
            Self::Wetlands => "the Reflective Wetlands",
            Self::SaltFlats => "the Salt Flats",
            Self::Forest => "the Bioluminescent Forest",
        }
    }

    /// The rare thing found deepest in a land of this biome.
    pub const fn rare(self) -> Resource {
        match self {
            Self::Shoreline => Resource::Tideglass,
            Self::Volcanic => Resource::Pyregem,
            Self::Caverns => Resource::Lumincrystal,
            Self::Wetlands => Resource::Mirrorsand,
            Self::SaltFlats => Resource::Fossil,
            Self::Forest => Resource::Heartwood,
        }
    }

    /// How the way to its rare ground is told as it opens and shuts on
    /// its cycle (the tide, on the shoreline): what is seen as it opens,
    /// as it shuts, and why it is shut.
    pub const fn crossing(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Shoreline => ("The tide draws back.", "The tide comes in.", "under water. Wait for the tide."),
            Self::Volcanic => ("The vent falls quiet.", "The vent breathes fire.", "full of fire. Wait for the vent to quiet."),
            Self::Caverns => ("The deep river sinks.", "The deep river rises.", "flooded. Wait for the river to fall."),
            Self::Wetlands => ("The mist lifts.", "The mist comes down.", "lost in the mist. Wait for it to lift."),
            Self::SaltFlats => ("The dust settles.", "A dust storm sweeps in.", "lost in the dust. Wait for it to settle."),
            Self::Forest => ("The canopy opens to the light.", "The canopy closes and the dark comes down.", "too dark to find. Wait for the light."),
        }
    }

    /// What a visitor not of its blood is warned of in the open.
    pub const fn hazard(self) -> &'static str {
        match self {
            Self::Shoreline => "The cold spray will not let your wounds close while the tide is in.",
            Self::Volcanic => "The heat is wearing you down. Those not of the Ash line do not last out here.",
            Self::Caverns => "The roof here is not to be trusted. Keep at one seam too long and it will come down.",
            Self::Wetlands => "The mud sucks at every step. Getting anywhere will take twice as long.",
            Self::SaltFlats => "There is no water out here. Your wounds will not close until you find shelter.",
            Self::Forest => "Vines creep over anything that lies still. Do not sleep out here.",
        }
    }

    /// The places its lands are made of. Each list is longer than one land
    /// needs, so names never repeat within a land.
    pub(crate) const fn scenes(self) -> Scenes {
        match self {
            Self::Shoreline => SHORELINE,
            Self::Volcanic => VOLCANIC,
            Self::Caverns => CAVERNS,
            Self::Wetlands => WETLANDS,
            Self::SaltFlats => SALT_FLATS,
            Self::Forest => FOREST,
        }
    }
}

const SHORELINE: Scenes = Scenes {
    havens: &[
        ("Hearthstone Hollow", "A sheltered dip in the ground around a ring of blackened stones. Nothing here will harm you."),
        ("Saltwind Camp", "A windbreak of piled stone above the high-water mark, with a fire pit in its lee. Nothing here will harm you."),
        ("Gull's Rest", "A flat shelf of turf where the birds do not bother to move for you. Nothing here will harm you."),
        ("Cairn Steading", "Three old cairns and the ground worn bare between them. Nothing here will harm you."),
        ("Low Fires", "A hollow under an overhang, its roof black with old smoke. Nothing here will harm you."),
        ("Stillwater Camp", "A patch of level ground beside a pool the tide never reaches. Nothing here will harm you."),
    ],
    ore: &[
        ("Iron Scar", "A long gash in the hillside where heavy ore shows dark against the pale rock."),
        ("Broken Stair", "Shelves of split stone climbing like steps, each one seamed with ore."),
        ("Rust Hollow", "A bowl of red-stained rock. Ore lies loose where the frost has cracked it out."),
        ("Black Shoulder", "A hump of dark stone standing clear of the turf, heavy with ore."),
        ("Crow Quarry", "An old face of rock, worked by someone long gone. The seams run on into the hill."),
    ],
    wood: &[
        ("Bone Strand", "A pale beach heaped with sea-bleached timber, tangled like a wreck."),
        ("Storm Rake", "A bank of weed and broken spars thrown high by the winter seas."),
        ("Timber Cove", "A notch in the shore where every tide leaves its wood behind."),
        ("Grey Tangle", "Driftwood lies here in drifts, silver and dry above the wet sand."),
    ],
    kelp: &[
        ("Green Flats", "Shallow water over level rock, thick with slow-moving kelp."),
        ("Weed Garden", "Kelp stands here like a wood under the water, stirring with the swell."),
        ("Drowned Meadow", "A wide shelf the sea barely covers, bright with weed."),
        ("Selkie Shallows", "Clear water to the knee, and kelp wherever the rock gives it a hold."),
    ],
    rare: &[
        ("Glass Throat", "A narrow sea cave whose walls catch the light. Tide-glass grows in every crack."),
        ("Singing Vault", "A chamber the swell breathes through. Tide-glass crusts the roof."),
        ("Mirror Deep", "Black water under a low roof, and tide-glass shining just below its surface."),
        ("Lantern Cave", "A hollow in the headland, lit green from under the water. The walls are bright with tide-glass."),
    ],
};

const VOLCANIC: Scenes = Scenes {
    havens: &[
        ("Ashfall Camp", "A ring of cooled basalt where the wind keeps the ash away. Nothing here will harm you."),
        ("Ember Hearth", "A hollow warmed from below, its floor too hot to sit on bare. Nothing here will harm you."),
        ("Cinder Steading", "Huts of black stone around a spring that steams. Nothing here will harm you."),
        ("The Glow", "A cave mouth lit by a slow river of fire far below. Nothing here will harm you."),
    ],
    ore: &[
        ("Basalt Stair", "Columns of black rock stand like organ pipes, their joints packed with heavy ore."),
        ("Slag Field", "Old flows broken into slabs. Ore glints where the crust has split."),
        ("Iron Vent", "A cold vent whose throat is lined with rust-red ore."),
        ("Obsidian Shelf", "Glassy black rock over a seam of dull, heavy ore."),
        ("Scoria Bank", "A slope of light, pitted stone, and ore beneath it."),
    ],
    wood: &[
        ("Charred Wood", "Trunks burned to the heart and left standing. The dead wood is dry and good."),
        ("Ash Copse", "Pale trees that grow only where the ground has burned. Fallen limbs lie everywhere."),
        ("Smoke Grove", "Twisted pines in a haze that never lifts, shedding wood as they die."),
        ("Burnt Fell", "A hillside of stumps, and the wood the fire left behind."),
    ],
    kelp: &[
        ("Sulphur Pools", "Yellow-rimmed pools where a tough green weed grows thick in the warm water."),
        ("Steam Meadow", "Warm ground under drifting steam, matted with fleshy weed."),
        ("Hot Springs", "Terraces of mineral crust, each pool choked with weed."),
        ("Moss Vents", "Soft green growth around a field of small, breathing vents."),
    ],
    rare: &[
        ("The Forge", "A chamber over living fire. Pyre-gems glow red in the walls, too hot to touch for long."),
        ("Ember Throat", "A vent that opens and shuts with the mountain's breath. Pyre-gems line its lip."),
        ("Red Chapel", "A domed cave lit from within by pyre-gem, like coals in a grate."),
        ("Cinder Well", "A shaft whose sides are studded with pyre-gem, warm as a hand."),
    ],
};

const CAVERNS: Scenes = Scenes {
    havens: &[
        ("Lampstead", "A dry chamber where someone keeps lamps burning. Nothing here will harm you."),
        ("The Hearthhold", "A cave with a chimney to the sky and a fire beneath it. Nothing here will harm you."),
        ("Deepwarden Hall", "Rough pillars hold up a low roof, and the air moves gently. Nothing here will harm you."),
        ("Stillstone", "A chamber where no water drips and no sound carries. Nothing here will harm you."),
    ],
    ore: &[
        ("The Lode", "A passage cut along a seam of heavy ore as wide as a door."),
        ("Pick Gallery", "Old workings with the marks of picks still sharp on the walls."),
        ("Iron Roots", "Ore runs through the rock here like the roots of a buried tree."),
        ("Slate Deep", "Thin grey layers of stone, and ore between them."),
        ("The Seam", "A low crawl along a band of dark, heavy ore."),
    ],
    wood: &[
        ("Root Hall", "The roots of the world above hang through the roof, dead and dry enough to cut."),
        ("Drowned Timbers", "Old pit props fallen from forgotten workings, still sound."),
        ("Stalk Garden", "Woody stalks of giant fungus, hard as oak when they fall."),
        ("Wreck Chamber", "A cave where an underground river leaves its wood."),
    ],
    kelp: &[
        ("Moss Gallery", "Soft pale moss carpets the floor and climbs the walls."),
        ("River Bend", "Where the black river slows, a blind weed grows thick in the shallows."),
        ("Drip Garden", "Every drip feeds a cushion of cave-moss."),
        ("Pale Meadow", "A wide floor of white moss that has never seen the sun."),
    ],
    rare: &[
        ("Crystal Throat", "A narrow way that floods when the deep river rises. Lumin-crystal lights it from within."),
        ("The Lantern Hall", "Lumin-crystal stands in clusters taller than a man, glowing blue."),
        ("Abyss Lip", "The edge of a drop with no bottom, crusted with lumin-crystal."),
        ("Star Vault", "A dome pricked with lumin-crystal like a night sky."),
    ],
};

const WETLANDS: Scenes = Scenes {
    havens: &[
        ("Stilt Camp", "Platforms on poles above the water, dry and still. Nothing here will harm you."),
        ("Birch Island", "A hump of firm ground ringed with silver birches. Nothing here will harm you."),
        ("Lantern Hold", "A ring of lamps that keeps the mist at bay. Nothing here will harm you."),
        ("The Dry Mound", "An old barrow above the marsh, its turf soft and dry. Nothing here will harm you."),
    ],
    ore: &[
        ("Bog Iron Beds", "Rust-brown lumps of bog iron lie in the peat, heavy as any ore."),
        ("Red Water", "Water stained by the ore beneath it, easy to dig from the bank."),
        ("Ironpool", "A pool whose bed is a crust of heavy ore."),
        ("Rust Fen", "Low ground where the ore comes up through the mud."),
        ("Cold Bank", "A bank of grey clay, seamed with ore."),
    ],
    wood: &[
        ("Silver Birches", "Thin white trees on tussocks, shedding branches into the water."),
        ("Willow Holt", "Old willows bent low, their fallen limbs lying in the reeds."),
        ("Snag Water", "Dead trunks standing in the still water, dry above the line."),
        ("Alder Carr", "A wet wood of alders, deep in fallen timber."),
    ],
    kelp: &[
        ("Lily Reach", "Water-lilies to the horizon, their cores thick and good."),
        ("Reed Bed", "Tall reeds over open water, and weed thick beneath them."),
        ("Green Mere", "A shallow lake whose bed is all weed."),
        ("Sedge Marsh", "Knee-deep in sedge and watergrass."),
    ],
    rare: &[
        ("The Mirror", "A lake so still it shows a second sky. Mirror-sand glitters on its floor, and the mist comes and goes."),
        ("Glass Shallows", "Clear water over a bed of mirror-sand that shows your face twice."),
        ("Twin Pool", "Two pools that reflect each other. The sand between them is mirror-bright."),
        ("Silver Hollow", "Mist pools in a hollow lined with mirror-sand."),
    ],
};

const SALT_FLATS: Scenes = Scenes {
    havens: &[
        ("Windbreak Camp", "A ring of tall stones that turns the wind. Nothing here will harm you."),
        ("The Well", "A deep well with a stone lid, and shade beside it. Nothing here will harm you."),
        ("Tent Ground", "Pegs and fire scars where travellers have always camped. Nothing here will harm you."),
        ("Shade Rock", "A single great rock, and the long shadow it throws. Nothing here will harm you."),
    ],
    ore: &[
        ("Flint Field", "Cracked earth strewn with flint and lumps of heavy ore."),
        ("Red Mesa", "A table of red rock, its sides banded with ore."),
        ("Iron Pan", "A dry lake whose crust is heavy with ore."),
        ("Broken Ground", "Earth split by the sun, ore showing in every crack."),
        ("Wind Scar", "Rock scoured bare by the wind to the ore beneath."),
    ],
    wood: &[
        ("Thorn Scrub", "Low, tough bushes, and the dead wood they drop."),
        ("Dry Wash", "A dry riverbed full of wood the last flood left."),
        ("Silk Bushes", "Wind-silk bushes, their old stems hard and dry."),
        ("Bleached Grove", "A dead orchard of white, wind-polished trees."),
    ],
    kelp: &[
        ("Salt Spring", "A spring where salt-grass grows thick and green."),
        ("Brine Marsh", "A sour marsh where a fleshy weed thrives."),
        ("Oasis", "Water under palms, and green things in the shallows."),
        ("Green Seep", "Water seeps from the rock, and weed grows wherever it runs."),
    ],
    rare: &[
        ("Bone Field", "Fossil bone lies in the cracked earth, huge and old. Dust storms come and go."),
        ("The Ribs", "The ribs of something vast stand out of the salt, turned to stone."),
        ("Skull Pan", "A white pan where fossil skulls lie half buried."),
        ("Old Bed", "The floor of a sea dry a thousand years, full of fossil bone."),
    ],
};

const FOREST: Scenes = Scenes {
    havens: &[
        ("Root Hollow", "A hollow among roots taller than a house, lit soft blue. Nothing here will harm you."),
        ("Glowcap Ring", "A ring of glowing mushrooms no beast will cross. Nothing here will harm you."),
        ("The Bower", "A clearing under one great tree, dry and still. Nothing here will harm you."),
        ("Lantern Glade", "A glade where the fungus glows like lamps. Nothing here will harm you."),
    ],
    ore: &[
        ("Mossy Outcrop", "A shoulder of rock through the forest floor, seamed with heavy ore."),
        ("Root Quarry", "Roots have split the rock here and laid its ore bare."),
        ("Stone Stair", "Steps of grey stone up through the trees, heavy with ore."),
        ("Iron Spring", "A rust-red spring, and ore in the rock it rises from."),
        ("Old Cutting", "Where someone once dug, and the seams run on."),
    ],
    wood: &[
        ("Windfall", "A giant fallen in a storm, and wood enough for a village."),
        ("Deadfall Glade", "Fallen branches thick on the ground under the canopy."),
        ("Bark Hollow", "Great sheets of bark and limbs shed by the giants above."),
        ("Twig Thicket", "Dense, dry undergrowth for the cutting."),
    ],
    kelp: &[
        ("Fungus Floor", "Soft glowing fungus underfoot, good to gather."),
        ("Spore Meadow", "A clearing of puffballs and fleshy caps."),
        ("Nectar Bank", "Flowers as big as plates, heavy with luminous nectar."),
        ("Moss Wood", "Moss hangs from every branch to the ground."),
    ],
    rare: &[
        ("The Heart Tree", "The oldest tree in the forest. Its fallen heartwood is dark and hard as iron. The canopy closes and opens with the light."),
        ("Elder Ring", "A ring of ancient trees around a stump of heartwood."),
        ("Grey Giant", "A dead giant, still standing, its heartwood exposed."),
        ("Deep Bower", "Where the light barely reaches, heartwood lies under the moss."),
    ],
};

#[cfg(test)]
mod tests {
    use super::*;

    const SAFE: &str = "Nothing here will harm you.";

    #[test]
    fn every_bloodline_has_a_country_of_its_own() {
        let countries: alloc::vec::Vec<Biome> = Bloodline::ALL.into_iter().map(Biome::of).collect();
        for biome in Biome::ALL {
            assert_eq!(countries.iter().filter(|&&country| country == biome).count(), 1, "{biome:?}");
        }
        for rare in Resource::RARE {
            assert_eq!(Biome::ALL.into_iter().filter(|biome| biome.rare() == rare).count(), 1, "{rare:?}");
        }
    }

    #[test]
    fn every_biome_has_enough_places_for_a_land() {
        for biome in Biome::ALL {
            let scenes = biome.scenes();
            assert!(!scenes.havens.is_empty(), "{biome:?}");
            assert!(scenes.ore.len() >= 3 && scenes.wood.len() >= 2 && scenes.kelp.len() >= 2 && scenes.rare.len() >= 2, "{biome:?}");
            assert!(scenes.havens.iter().all(|(_, description)| description.ends_with(SAFE)), "{biome:?}");
        }
    }
}
