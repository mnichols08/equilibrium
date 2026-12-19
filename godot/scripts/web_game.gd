## The game's rules in a web browser.
##
## A web page cannot load the eq-godot extension, so the web build carries
## the same rules compiled to WebAssembly instead (the eq-web crate), which
## the page loads before the game starts (see the Web preset's head include
## in export_presets.cfg). This speaks to it with the extension's own calls,
## so the rest of the game never knows the difference.
extends RefCounted

var _shore: JavaScriptObject


## Whether the page has the rules loaded and ready.
static func ready() -> bool:
	return OS.has_feature("web") and int(JavaScriptBridge.eval("window.eqReady === true ? 1 : 0", true)) == 1


## The shoreline with `bots` for company.
static func create(seed: int, bots: int):
	var game = load("res://scripts/web_game.gd").new()
	game._shore = JavaScriptBridge.create_object("Shore", seed, bots)
	return game


## A world of four founded lands, yours the first.
static func founded(seed: int, name: String):
	var game = load("res://scripts/web_game.gd").new()
	game._shore = JavaScriptBridge.get_interface("Shore").founded(seed, name)
	return game


## A world kept by `save`, or null if `json` isn't one this game can go on with.
static func resume(json: String):
	var shore = JavaScriptBridge.get_interface("Shore").resume(json)
	if shore == null:
		return null
	var game = load("res://scripts/web_game.gd").new()
	game._shore = shore
	return game


func save() -> String:
	return str(_shore.save())


func choices() -> String:
	return str(_shore.choices())


func input(line: String) -> PackedStringArray:
	return _lines(_shore.input(line))


## The extension's `pass`, which is a word GDScript keeps for itself.
func pass_time(seconds: int) -> PackedStringArray:
	return _lines(_shore.pass(seconds))


func look() -> String:
	return str(_shore.look())


func scene() -> String:
	var json: String = str(_shore.scene())
	return "" if json == "null" else json


func now() -> int:
	return int(_shore.now())


func replays_identically() -> bool:
	return str(_shore.replays_identically()) in ["true", "1"]


static func _lines(json) -> PackedStringArray:
	var parsed = JSON.parse_string(str(json))
	var lines := PackedStringArray()
	if parsed is Array:
		for line in parsed:
			lines.append(str(line))
	return lines
