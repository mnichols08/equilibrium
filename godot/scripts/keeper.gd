## Keeps one world between visits.
##
## The save is a file in the player's own space: on a computer, Godot's
## user folder; in a web page, the browser's storage for the page, which
## Godot keeps `user://` in. Either way the world is there next time.
extends RefCounted

## Where the world is kept unless told otherwise.
const PATH := "user://world.json"

var path: String


func _init(where := PATH) -> void:
	path = where


## Whether there is a world kept here.
func has_world() -> bool:
	return FileAccess.file_exists(path)


## Keeps `game` as it stands, replacing whatever was kept before.
## Says whether it was kept.
func keep(game) -> bool:
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		return false
	file.store_string(game.save())
	file.close()
	return true


## The world kept here, as the game saved it, or "" if there is none.
func kept() -> String:
	if not has_world():
		return ""
	return FileAccess.get_file_as_string(path)


## Forgets the world kept here.
func forget() -> void:
	if has_world():
		DirAccess.remove_absolute(path)
