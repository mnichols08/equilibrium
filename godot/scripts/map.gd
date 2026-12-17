## The world from above: places, the paths between them, and who is where.
##
## It draws whatever scene it is given and holds no rules. Clicking a place
## asks to go there; whether that is possible is the game's business.
extends Control

## A place was clicked.
signal place_clicked(id: int)

const TILE := Vector2(132, 84)
const GAP := Vector2(44, 40)
const MARGIN := 32.0

const INK := Color("24221e")
const EDGE := Color("3d3a34")
const PATH := Color("8a7f6a")
const WATER := Color("3b82a6")
const YOU := Color("1f4e79")
const OTHER := Color("6b5b95")
const MARKED := Color("a3262a")
const SPOILS := Color("c9a227")
const GROUND := {
	"pristine": Color("b9d8a8"),
	"healthy": Color("dfe0a0"),
	"worn": Color("ecc48a"),
	"stripped": Color("dd9c8c"),
}
const SHELTER := Color("d9d2c0")

var _scene: Dictionary = {}
## Where each place is drawn, by id: its rectangle on screen.
var _tiles: Dictionary = {}
var _hover := -1


## Draws `scene` from now on.
func show_scene(scene: Dictionary) -> void:
	_scene = scene
	queue_redraw()


func _notification(what: int) -> void:
	if what == NOTIFICATION_RESIZED:
		queue_redraw()


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion:
		var over := _place_at(event.position)
		if over != _hover:
			_hover = over
			queue_redraw()
	elif event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		var clicked := _place_at(event.position)
		if clicked >= 0:
			place_clicked.emit(clicked)


func _place_at(point: Vector2) -> int:
	for id in _tiles:
		if _tiles[id].has_point(point):
			return id
	return -1


func _draw() -> void:
	_tiles.clear()
	if _scene.is_empty():
		return
	_lay_out()
	var reachable := {}
	for exit in _scene.exits:
		if exit.open:
			reachable[int(exit.to)] = true
	for link in _scene.links:
		_draw_link(link)
	for place in _scene.places:
		_draw_place(place, reachable.has(int(place.id)))


## Works out where every place goes, fitting the whole map in view.
func _lay_out() -> void:
	var low := Vector2i(1 << 30, 1 << 30)
	var high := -low
	for place in _scene.places:
		var at := Vector2i(int(place.x), int(place.y))
		low = Vector2i(mini(low.x, at.x), mini(low.y, at.y))
		high = Vector2i(maxi(high.x, at.x), maxi(high.y, at.y))
	var cells := Vector2(high - low + Vector2i.ONE)
	var natural := cells * (TILE + GAP) - GAP
	var room := size - Vector2(MARGIN, MARGIN) * 2.0
	var fit := minf(1.0, minf(room.x / natural.x, room.y / natural.y))
	var origin := (size - natural * fit) / 2.0
	for place in _scene.places:
		var cell := Vector2(int(place.x) - low.x, int(place.y) - low.y)
		_tiles[int(place.id)] = Rect2(origin + cell * (TILE + GAP) * fit, TILE * fit)


func _draw_link(link: Dictionary) -> void:
	var from: Rect2 = _tiles.get(int(link.from), Rect2())
	var to: Rect2 = _tiles.get(int(link.to), Rect2())
	if from.size == Vector2.ZERO or to.size == Vector2.ZERO:
		return
	var a := from.get_center()
	var b := to.get_center()
	if link.tidal:
		var water := WATER if link.open else Color(WATER, 0.35)
		draw_dashed_line(a, b, water, 5.0, 8.0)
	else:
		draw_line(a, b, PATH, 6.0, true)


func _draw_place(place: Dictionary, reachable: bool) -> void:
	var id := int(place.id)
	var tile: Rect2 = _tiles[id]
	var deposit = place.get("deposit")
	var fill: Color = SHELTER
	if deposit != null:
		fill = GROUND.get(deposit.quality, SHELTER)
	var box := StyleBoxFlat.new()
	box.bg_color = fill
	box.set_corner_radius_all(10)
	box.anti_aliasing = true
	box.border_color = EDGE
	box.set_border_width_all(1)
	if place.here:
		box.border_color = YOU
		box.set_border_width_all(4)
	elif reachable:
		box.border_color = YOU
		box.set_border_width_all(2)
	if id == _hover and reachable:
		box.bg_color = fill.lightened(0.15)
	draw_style_box(box, tile)

	var font := get_theme_default_font()
	var middle := tile.position.x + tile.size.x / 2.0
	_text_centred(font, place.name, Vector2(middle, tile.position.y + 18), 13, INK)
	if deposit != null:
		_text_centred(font, "%s %d%%" % [deposit.resource, int(deposit.stock_percent)], Vector2(middle, tile.position.y + 34), 10, INK)
		var gauge := Rect2(tile.position + Vector2(10, 42), Vector2(tile.size.x - 20, 5))
		draw_rect(gauge, Color(1, 1, 1, 0.55))
		draw_rect(Rect2(gauge.position, Vector2(gauge.size.x * int(deposit.stock_percent) / 100.0, gauge.size.y)), EDGE)
	elif place.safety == "haven":
		_text_centred(font, "shelter", Vector2(middle, tile.position.y + 34), 10, INK)
	_draw_occupants(place, tile)


## People along the bottom of the tile, then creatures, bodies and spoils.
func _draw_occupants(place: Dictionary, tile: Rect2) -> void:
	var spot := tile.position + Vector2(14, tile.size.y - 16)
	for person in place.people:
		var colour := YOU if person.you else (MARKED if person.marked or person.outlaw else OTHER)
		if person.asleep:
			draw_circle(spot, 7.0, colour, false, 2.0, true)
		else:
			draw_circle(spot, 7.0, colour, true, -1.0, true)
			draw_circle(spot, 7.0, Color.WHITE, false, 1.5, true)
		spot.x += 18
	for creature in place.creatures:
		var d := 7.0
		draw_colored_polygon(PackedVector2Array([spot + Vector2(0, -d), spot + Vector2(d, 0), spot + Vector2(0, d), spot + Vector2(-d, 0)]), MARKED)
		spot.x += 18
	for _body in place.bodies:
		draw_line(spot + Vector2(-6, -6), spot + Vector2(6, 6), EDGE, 2.5, true)
		draw_line(spot + Vector2(-6, 6), spot + Vector2(6, -6), EDGE, 2.5, true)
		spot.x += 18
	if place.spoils:
		draw_rect(Rect2(spot - Vector2(6, 6), Vector2(12, 12)), SPOILS)


func _text_centred(font: Font, text: String, at: Vector2, font_size: int, colour: Color) -> void:
	var width := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x
	draw_string(font, Vector2(at.x - width / 2.0, at.y), text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, colour)
