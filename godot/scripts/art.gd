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
	var path := ProjectSettings.globalize_path("res://art/sprites/%s.png" % key)
	var texture: Texture2D = null
	if FileAccess.file_exists(path):
		var image := Image.load_from_file(path)
		if image != null:
			image.generate_mipmaps()
			texture = ImageTexture.create_from_image(image)
	_cache[key] = texture
	return texture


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


## A creature, by the word the game calls it.
static func creature(word: String) -> Texture2D:
	var names := {"lurker": "lurker", "sentinel": "sentinel", "behemoth": "behemoth", "guard": "bodyguard"}
	return sprite("creatures", names.get(word, "shade"))
