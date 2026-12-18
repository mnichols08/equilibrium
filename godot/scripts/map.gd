## The world from above: places, the paths between them, and who is where.
##
## It draws whatever scene it is given and holds no rules. Clicking a place
## asks to go there; whether that is possible is the game's business.
extends Control

const Art := preload("res://scripts/art.gd")

## A place was clicked.
signal place_clicked(id: int)

const TILE := Vector2(128, 128)
const GAP := Vector2(30, 30)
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
## How much the map is shrunk to fit, from 0 to 1.
var _fit := 1.0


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
	_fit = fit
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
		draw_dashed_line(a, b, water, 8.0 * _fit, 10.0 * _fit)
	else:
		draw_line(a, b, Color("5d5444"), 12.0 * _fit, true)
		draw_line(a, b, PATH, 8.0 * _fit, true)


func _draw_place(place: Dictionary, reachable: bool) -> void:
	var id := int(place.id)
	var tile: Rect2 = _tiles[id]
	var deposit = place.get("deposit")
	var biome: String = _scene.get("biome") if _scene.get("biome") != null else ""
	var resource: String = deposit.resource if deposit != null else ""
	var ground := Art.ground(biome, resource, place.name)
	if ground != null:
		draw_texture_rect(ground, tile, false)
	# Worn ground darkens, and stripped ground reddens.
	if deposit != null:
		var wear: float = {"pristine": 0.0, "healthy": 0.12, "worn": 0.25, "stripped": 0.35}.get(deposit.quality, 0.0)
		draw_rect(tile, Color(0.35, 0.08, 0.02, wear))
	if id == _hover and reachable:
		draw_rect(tile, Color(1, 1, 1, 0.15))

	var feature := Art.feature(place)
	if feature != null:
		var side := 76.0 * _fit
		var at := Vector2(tile.get_center().x - side / 2.0, tile.position.y + tile.size.y * 0.52 - side / 2.0)
		draw_texture_rect(feature, Rect2(at, Vector2(side, side)), false)
	_draw_marks(place, tile)
	_draw_occupants(place, tile)

	# The name, on a band across the top.
	var font := get_theme_default_font()
	var band := Rect2(tile.position, Vector2(tile.size.x, 18.0 * _fit + 4.0))
	draw_rect(band, Color(0.08, 0.07, 0.06, 0.6))
	_text_centred(font, place.name, Vector2(tile.get_center().x, tile.position.y + band.size.y - 5.0), int(12.0 * _fit + 1.0), Color.WHITE)
	if deposit != null:
		var gauge := Rect2(tile.position + Vector2(6, tile.size.y - 7), Vector2(tile.size.x - 12, 4))
		draw_rect(gauge, Color(0, 0, 0, 0.45))
		draw_rect(Rect2(gauge.position, Vector2(gauge.size.x * int(deposit.stock_percent) / 100.0, gauge.size.y)), GROUND.get(deposit.quality, SHELTER))

	var frame := StyleBoxFlat.new()
	frame.draw_center = false
	frame.border_color = EDGE
	frame.set_border_width_all(1)
	if place.here:
		frame.border_color = Color("f2c94c")
		frame.set_border_width_all(4)
	elif reachable:
		frame.border_color = Color(1, 1, 1, 0.85)
		frame.set_border_width_all(2)
	draw_style_box(frame, tile)


## Graves, a faction's marker and what lies on the ground, in the corners.
func _draw_marks(place: Dictionary, tile: Rect2) -> void:
	var small := 30.0 * _fit
	var corner := tile.position + Vector2(4, 22.0 * _fit)
	if place.graves.size() > 0:
		draw_texture_rect(Art.sprite("places", "grave"), Rect2(corner, Vector2(small, small)), false)
	if place.held_by != null:
		draw_texture_rect(Art.sprite("places", "marker"), Rect2(Vector2(tile.end.x - small - 4, corner.y), Vector2(small, small)), false)
	if place.spoils:
		var at := Vector2(tile.end.x - small - 4, tile.end.y - small - 10)
		draw_texture_rect(Art.sprite("places", "relic"), Rect2(at, Vector2(small, small)), false)


## People along the bottom of the tile, then creatures and bodies.
func _draw_occupants(place: Dictionary, tile: Rect2) -> void:
	var side := 36.0 * _fit
	var step := side * 0.62
	var spot := Vector2(tile.position.x + 4, tile.end.y - side - 8)
	for person in place.people:
		var foot := spot + Vector2(side / 2.0, side - 3)
		if person.you:
			draw_set_transform(foot, 0, Vector2(1, 0.4))
			draw_circle(Vector2.ZERO, side * 0.42, Color("f2c94c"), false, 3.0, true)
			draw_set_transform(Vector2.ZERO)
		elif person.marked or person.outlaw:
			draw_set_transform(foot, 0, Vector2(1, 0.4))
			draw_circle(Vector2.ZERO, side * 0.42, MARKED, false, 3.0, true)
			draw_set_transform(Vector2.ZERO)
		var look := Art.person(person)
		var tint := Color(1, 1, 1, 0.75) if person.spirit else Color.WHITE
		if look != null:
			draw_texture_rect(look, Rect2(spot, Vector2(side, side)), false, tint)
		spot.x += step
		if spot.x > tile.end.x - side:
			break
	for body in place.bodies:
		draw_texture_rect(Art.sprite("people", "body"), Rect2(spot, Vector2(side, side)), false)
		spot.x += step
	var big := 48.0 * _fit
	var lair := Vector2(tile.end.x - big - 2, tile.position.y + tile.size.y * 0.5 - big * 0.4)
	for creature in place.creatures:
		var look := Art.creature(creature.word)
		if look != null:
			draw_texture_rect(look, Rect2(lair, Vector2(big, big)), false)
		lair.x -= big * 0.6


func _text_centred(font: Font, text: String, at: Vector2, font_size: int, colour: Color) -> void:
	var width := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x
	draw_string(font, Vector2(at.x - width / 2.0, at.y), text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, colour)
