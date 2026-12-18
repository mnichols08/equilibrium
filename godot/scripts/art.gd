## The game's art: sprites cut from the sheets in art/sheets by art/slice.py.
##
## Loaded straight from the PNG files, once each, so the project runs from a
## fresh clone without Godot's import step.
extends RefCounted

static var _cache: Dictionary = {}


## The sprite `name` from `sheet` ("ground", "gather", "people",
## "creatures", "places", "icons", "items"), or null if there is none.
static func sprite(sheet: String, name: String) -> Texture2D:
	var key := sheet + "/" + name
	if _cache.has(key):
		return _cache[key]
	var texture: Texture2D = null
	var image := _image("res://art/sprites/%s.png" % key)
	if image != null:
		image.generate_mipmaps()
		texture = ImageTexture.create_from_image(image)
	_cache[key] = texture
	return texture


## The picture at `path`: straight from the file where there is one (the
## project as it stands, even before Godot has imported it), and otherwise
## as Godot imported it (an exported game, such as the web build).
static func _image(path: String) -> Image:
	var file := ProjectSettings.globalize_path(path)
	if FileAccess.file_exists(file):
		return Image.load_from_file(file)
	if ResourceLoader.exists(path):
		var texture := load(path) as Texture2D
		if texture != null:
			var image := texture.get_image()
			if image.is_compressed():
				image.decompress()
			return image
	return null


## The ground a place stands on: its biome's, for what it holds.
static func ground(biome: String, resource: String, place_name: String) -> Texture2D:
	var by_biome := {
		"the Rocky Shoreline": {"": "shore_turf", "heavy ore": "shore_turf", "driftwood": "wet_sand", "kelp": "shallow_water"},
		"the Volcanic Highlands": {"": "ash", "heavy ore": "basalt", "driftwood": "ash", "kelp": "lava_crust"},
		"the Subterranean Caverns": {"": "cave_floor", "heavy ore": "cave_floor", "driftwood": "cave_floor", "kelp": "cave_floor"},
		"the Reflective Wetlands": {"": "marsh_mud", "heavy ore": "marsh_mud", "driftwood": "marsh_mud", "kelp": "still_water"},
		"the Salt Flats": {"": "steppe_grass", "heavy ore": "salt_flat", "driftwood": "steppe_grass", "kelp": "steppe_grass"},
		"the Bioluminescent Forest": {"": "forest_moss", "heavy ore": "leaf_litter", "driftwood": "leaf_litter", "kelp": "forest_moss"},
	}
	var rare := {
		"the Rocky Shoreline": "deep_water", "the Volcanic Highlands": "lava", "the Subterranean Caverns": "crystal_floor",
		"the Reflective Wetlands": "still_water", "the Salt Flats": "salt_flat", "the Bioluminescent Forest": "forest_moss",
	}
	if place_name == "The Meeting Ground":
		return sprite("ground", "steppe_grass")
	if place_name == "The River of Souls":
		return sprite("ground", "still_water")
	var biome_grounds: Dictionary = by_biome.get(biome, by_biome["the Rocky Shoreline"])
	if biome_grounds.has(resource):
		return sprite("ground", biome_grounds[resource])
	return sprite("ground", rare.get(biome, "deep_water"))


## The ground sheet as one texture, for the terrain shader: a 4x4 atlas.
static func ground_atlas() -> Texture2D:
	var key := "ground atlas"
	if not _cache.has(key):
		var image := _image("res://art/sheets/ground.jpg")
		image.generate_mipmaps()
		_cache[key] = ImageTexture.create_from_image(image)
	return _cache[key]


## Where in the ground atlas each kind of ground is, in the order of the
## sheet (see art/slice.py).
const GROUNDS := [
	"shore_turf", "wet_sand", "shallow_water", "deep_water",
	"basalt", "lava_crust", "lava", "ash",
	"cave_floor", "crystal_floor", "forest_moss", "leaf_litter",
	"marsh_mud", "still_water", "salt_flat", "steppe_grass",
]


## The atlas index of the ground for a place, as `ground` picks it.
static func ground_index(biome: String, resource: String, place_name: String) -> int:
	return GROUNDS.find(ground_name(biome, resource, place_name))


## The name of the ground a place stands on.
static func ground_name(biome: String, resource: String, place_name: String) -> String:
	var by_biome := {
		"the Rocky Shoreline": {"": "shore_turf", "heavy ore": "shore_turf", "driftwood": "wet_sand", "kelp": "wet_sand"},
		"the Volcanic Highlands": {"": "ash", "heavy ore": "basalt", "driftwood": "ash", "kelp": "lava_crust"},
		"the Subterranean Caverns": {"": "cave_floor", "heavy ore": "cave_floor", "driftwood": "cave_floor", "kelp": "cave_floor"},
		"the Reflective Wetlands": {"": "marsh_mud", "heavy ore": "marsh_mud", "driftwood": "marsh_mud", "kelp": "marsh_mud"},
		"the Salt Flats": {"": "steppe_grass", "heavy ore": "salt_flat", "driftwood": "steppe_grass", "kelp": "steppe_grass"},
		"the Bioluminescent Forest": {"": "forest_moss", "heavy ore": "leaf_litter", "driftwood": "leaf_litter", "kelp": "forest_moss"},
	}
	var rare := {
		"the Rocky Shoreline": "wet_sand", "the Volcanic Highlands": "lava_crust", "the Subterranean Caverns": "crystal_floor",
		"the Reflective Wetlands": "marsh_mud", "the Salt Flats": "salt_flat", "the Bioluminescent Forest": "forest_moss",
	}
	if place_name == "The Meeting Ground":
		return "steppe_grass"
	if place_name == "The River of Souls":
		return "shore_turf"
	var grounds: Dictionary = by_biome.get(biome, by_biome["the Rocky Shoreline"])
	if grounds.has(resource):
		return grounds[resource]
	return rare.get(biome, "wet_sand")


## What lies beyond a land, and how it moves: [ground name, kind], where kind
## is 0 still, 1 water, 2 fire, 3 the dark.
static func beyond(biome: String) -> Array:
	return {
		"the Rocky Shoreline": ["deep_water", 1], "the Volcanic Highlands": ["lava", 2],
		"the Subterranean Caverns": ["cave_floor", 3], "the Reflective Wetlands": ["still_water", 1],
		"the Salt Flats": ["salt_flat", 0], "the Bioluminescent Forest": ["forest_moss", 3],
	}.get(biome, ["deep_water", 1])


## The ground of the trails in a biome.
static func path(biome: String) -> String:
	return {"the Subterranean Caverns": "cave_floor", "the Volcanic Highlands": "ash", "the Salt Flats": "steppe_grass"}.get(biome, "wet_sand")


## What stands in a place: its haven's fire, its house, its deposit.
static func feature(place: Dictionary) -> Texture2D:
	if place.name == "The River of Souls":
		return sprite("places", "river")
	if place.name == "The Meeting Ground" and place.deposit == null:
		return sprite("places", "meeting_ground")
	if place.name == "The Pass":
		return sprite("places", "pass")
	if place.hall:
		return sprite("places", "house")
	if place.safety == "haven":
		return sprite("places", "haven")
	var deposit = place.deposit
	if deposit == null:
		return null
	var names := {
		"heavy ore": "ore", "driftwood": "driftwood", "kelp": "kelp", "tide-glass": "tideglass", "pyre-gem": "pyregem",
		"lumin-crystal": "lumincrystal", "mirror-sand": "mirrorsand", "fossil bone": "fossil", "heartwood": "heartwood",
	}
	var name: String = names.get(deposit.resource, "sack")
	var stripped: bool = deposit.quality == "stripped" or int(deposit.stock_percent) < 15
	if stripped and name in ["ore", "driftwood", "kelp"]:
		name += "_stripped"
	return sprite("gather", name)


## Someone, as they look now.
static func person(person: Dictionary) -> Texture2D:
	if person.spirit:
		return sprite("people", "spirit")
	if person.asleep:
		return sprite("people", "asleep")
	return sprite("people", person.blood)


## A frame of someone's walk, facing `way` ("down", "left", "right" or
## "up"), from their bloodline's walk sheet; null if their bloodline has
## none yet, or they are a spirit or asleep.
static func walk(person: Dictionary, way: String, frame: int) -> Texture2D:
	if person.spirit or person.asleep:
		return null
	return sprite("walk_" + str(person.blood), "%s_%d" % [way, frame])


## A creature, by the word the game calls it.
static func creature(word: String) -> Texture2D:
	var names := {
		"lurker": "lurker", "sentinel": "sentinel", "behemoth": "behemoth", "guard": "bodyguard",
		"colossus": "colossus", "leviathan": "serpent", "overmind": "fungal", "grazer": "mud_crab",
	}
	return sprite("creatures", names.get(word, "shade"))
