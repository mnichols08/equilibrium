## Keeps one world between visits.
##
## On a computer the world is a file in Godot's user folder. In a web
## page it goes in the page's local storage, which the browser writes at
## once (the page's copy of `user://` is only stored when Godot gets round
## to it, which a closing tab may never let it do).
extends RefCounted

## Where the world is kept unless told otherwise: a file, or in a page,
## the local storage key of the same name.
const PATH := "user://world.json"

var path: String


func _init(where := PATH) -> void:
	path = where


## Whether there is a world kept here.
func has_world() -> bool:
	return not kept().is_empty()


## Keeps `game` as it stands, replacing whatever was kept before.
## Says whether it was kept.
func keep(game) -> bool:
	var json: String = game.save()
	var storage = _storage()
	if storage != null:
		storage.setItem(path, json)
		return true
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		return false
	file.store_string(json)
	file.close()
	return true


## The world kept here, as the game saved it, or "" if there is none.
func kept() -> String:
	var storage = _storage()
	if storage != null:
		var json = storage.getItem(path)
		return "" if json == null else str(json)
	if not FileAccess.file_exists(path):
		return ""
	return FileAccess.get_file_as_string(path)


## Forgets the world kept here.
func forget() -> void:
	var storage = _storage()
	if storage != null:
		storage.removeItem(path)
	elif FileAccess.file_exists(path):
		DirAccess.remove_absolute(path)


## The page's local storage, or null off the web.
static func _storage():
	return JavaScriptBridge.get_interface("localStorage") if OS.has_feature("web") else null
