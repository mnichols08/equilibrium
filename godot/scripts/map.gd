## The map: a window onto the walkable world (`world.gd`).
##
## It hands the world each new scene, and passes on where you walked, as
## the place you asked to go to. It holds no rules.
extends SubViewportContainer

## You walked into a neighbouring place: the game is asked to go there.
signal place_clicked(id: int)
## You clicked something to strike it: the line that does.
signal struck(line: String)

const World := preload("res://scripts/world.gd")

var world: Node2D
var _view: SubViewport


func _ready() -> void:
	stretch = true
	_view = SubViewport.new()
	_view.handle_input_locally = true
	_view.canvas_item_default_texture_filter = Viewport.DEFAULT_CANVAS_ITEM_TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	add_child(_view)
	world = World.new()
	world.walked_into.connect(func(id: int): place_clicked.emit(id))
	world.struck.connect(func(line: String): struck.emit(line))
	_view.add_child(world)


## Draws `scene` from now on.
func show_scene(scene: Dictionary) -> void:
	world.show_scene(scene)
