## The land as one walkable 2D world.
##
## The rules see a land as places joined by ways. Here each place is an area
## of its biome's ground, and each way between places a trail (or, for a
## tidal way, a crossing of water). You walk with the arrow keys or WASD, or
## by clicking. Walking from one area into the next asks the rules to make
## that move; if they refuse, you are turned back. Everyone else stands in
## their area and walks across when the rules move them.
##
## Like the rest of the Godot project it holds no rules: it draws the scene
## it is given and reports where you tried to go.
extends Node2D

const Art := preload("res://scripts/art.gd")

## You walked into the area of the place with this id.
signal walked_into(id: int)

## One tile of ground, in pixels.
const TILE := 48.0
## How many tiles across an area is.
const AREA := 7
## How many tiles from one area's corner to the next one's.
const STRIDE := 11
## How far either side of a trail's middle you can walk.
const TRAIL := 0.8 * TILE
const SPEED := 230.0
const FIGURE := 52.0
const WATER := Color("3b82a6")

var _scene: Dictionary = {}
## Each place's area, by id.
var _areas: Dictionary = {}
## The trails: [from id, to id, start, end, open, tidal].
var _trails: Array = []
## Where you are, and the area you were last let into.
var player := Vector2.ZERO
var _home := -1
var _target = null
var _asked := -1
## Where everyone else is drawn, by name; the place they were last seen
## in; and the points they are walking through to get where they are going.
var _shown: Dictionary = {}
var _seen_in: Dictionary = {}
var _routes: Dictionary = {}
var _bounds := Rect2()
var _camera: Camera2D
var _actors: Node2D


func _ready() -> void:
	_camera = Camera2D.new()
	_camera.position_smoothing_enabled = true
	_camera.position_smoothing_speed = 6.0
	_camera.zoom = Vector2.ONE * 0.8
	add_child(_camera)
	_actors = Node2D.new()
	_actors.draw.connect(_draw_actors)
	add_child(_actors)


## Draws `scene` from now on, and puts you where the rules say you are.
func show_scene(scene: Dictionary) -> void:
	var land_changed := _scene.is_empty() or _first_place(_scene) != _first_place(scene)
	_scene = scene
	_lay_out()
	if scene.is_empty():
		return
	var here := _here()
	if land_changed or not _areas.has(here):
		_shown.clear()
		_seen_in.clear()
		_routes.clear()
	# Where the rules put you is where you are, unless you are already there.
	if here != _home or not _area_of(here).has_point(player):
		if _home >= 0 and _areas.has(_home) and _asked == here:
			pass  # you walked in: stay where you are
		else:
			player = _area_of(here).get_center()
			_target = null
		_home = here
	_asked = -1
	if land_changed:
		_camera.reset_smoothing()
	queue_redraw()


## Walks you toward `point` in the world, as far as the ground allows.
func walk_to(point: Vector2) -> void:
	_target = point


## Moves you for `delta` seconds in `direction` (or toward your target),
## and reports reaching a new area. Called every frame; tests call it too.
func step(direction: Vector2, delta: float) -> void:
	if _scene.is_empty():
		return
	if direction == Vector2.ZERO and _target != null:
		var to: Vector2 = _target - player
		if to.length() < 4.0:
			_target = null
		else:
			direction = to.normalized()
	if direction != Vector2.ZERO:
		var moved := direction.normalized() * SPEED * delta
		for attempt in [moved, Vector2(moved.x, 0), Vector2(0, moved.y)]:
			if walkable(player + attempt):
				player += attempt
				break
	var inside := _area_at(player)
	if inside >= 0 and inside != _home and inside != _asked:
		_asked = inside
		walked_into.emit(inside)
		# The rules said no: back to where you were.
		if _here() != inside:
			player = _edge_of(_home, player)
			_asked = -1
			_target = null


func _process(delta: float) -> void:
	var direction := Input.get_vector("ui_left", "ui_right", "ui_up", "ui_down")
	if direction != Vector2.ZERO:
		_target = null
	step(direction, delta)
	_camera.position = player
	_move_others(delta)
	_actors.queue_redraw()


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed:
		match event.button_index:
			MOUSE_BUTTON_LEFT:
				walk_to(get_global_mouse_position())
			MOUSE_BUTTON_WHEEL_UP:
				_camera.zoom = (_camera.zoom * 1.1).clamp(Vector2.ONE * 0.35, Vector2.ONE * 2.0)
			MOUSE_BUTTON_WHEEL_DOWN:
				_camera.zoom = (_camera.zoom / 1.1).clamp(Vector2.ONE * 0.35, Vector2.ONE * 2.0)


## Whether `point` is ground you can stand on: in an area, or on an open trail.
func walkable(point: Vector2) -> bool:
	for id in _areas:
		if _areas[id].grow(-FIGURE * 0.25).has_point(point):
			return true
	for trail in _trails:
		if trail[4] and _distance_to_segment(point, trail[2], trail[3]) <= TRAIL:
			return true
	return false


## The id of the place whose area holds `point`, or -1.
func _area_at(point: Vector2) -> int:
	for id in _areas:
		if _areas[id].has_point(point):
			return id
	return -1


func _area_of(id: int) -> Rect2:
	return _areas.get(id, Rect2())


## A point just inside `id`'s area, nearest `point`.
func _edge_of(id: int, point: Vector2) -> Vector2:
	var area := _area_of(id).grow(-FIGURE * 0.5)
	return Vector2(clampf(point.x, area.position.x, area.end.x), clampf(point.y, area.position.y, area.end.y))


func _here() -> int:
	for place in _scene.get("places", []):
		if place.here:
			return int(place.id)
	return -1


func _first_place(scene: Dictionary) -> int:
	var places: Array = scene.get("places", [])
	return int(places[0].id) if places.size() > 0 else -1


func _lay_out() -> void:
	_areas.clear()
	_trails.clear()
	if _scene.is_empty():
		return
	for place in _scene.places:
		var corner := Vector2(int(place.x), int(place.y)) * STRIDE * TILE
		_areas[int(place.id)] = Rect2(corner, Vector2.ONE * AREA * TILE)
	_bounds = Rect2()
	for id in _areas:
		_bounds = _areas[id] if _bounds.size == Vector2.ZERO else _bounds.merge(_areas[id])
	_bounds = _bounds.grow(STRIDE * TILE * 0.6)
	for link in _scene.links:
		var from := int(link.from)
		var to := int(link.to)
		if _areas.has(from) and _areas.has(to):
			_trails.append([from, to, _areas[from].get_center(), _areas[to].get_center(), bool(link.open), bool(link.tidal)])


func _distance_to_segment(point: Vector2, a: Vector2, b: Vector2) -> float:
	return point.distance_to(Geometry2D.get_closest_point_to_segment(point, a, b))


# --- Drawing the land, once each time the scene changes ---

func _draw() -> void:
	if _scene.is_empty():
		return
	var biome: String = _scene.biome if _scene.get("biome") != null else ""
	# What lies beyond the land: its wildest ground, darkened.
	var beyond := Art.ground(biome, "", "")
	if biome == "the Rocky Shoreline" or biome == "":
		beyond = Art.sprite("ground", "deep_water")
	_fill(beyond, _bounds, Color(0.55, 0.55, 0.6))
	for trail in _trails:
		_draw_trail(trail, biome)
	for place in _scene.places:
		_draw_area(place, biome)


func _draw_trail(trail: Array, biome: String) -> void:
	var a: Vector2 = trail[2]
	var b: Vector2 = trail[3]
	var width := TRAIL * 2.0
	if trail[5]:
		var water := Art.sprite("ground", "shallow_water" if trail[4] else "deep_water")
		_draw_band(a, b, width + 8, water, Color(1, 1, 1, 1 if trail[4] else 0.85))
		if not trail[4]:
			draw_line(a, b, Color(WATER, 0.5), width * 0.3)
	else:
		draw_line(a, b, Color("5d5444"), width + 8)
		_draw_band(a, b, width, Art.sprite("ground", "steppe_grass" if biome != "the Subterranean Caverns" else "cave_floor"), Color(0.85, 0.75, 0.6))


## Fills `rect` with `texture`, repeated at twice its size so the seams
## between repeats are few.
func _fill(texture: Texture2D, rect: Rect2, tint: Color) -> void:
	const SCALE := 2.0
	draw_set_transform(rect.position, 0, Vector2.ONE * SCALE)
	draw_texture_rect(texture, Rect2(Vector2.ZERO, rect.size / SCALE), true, tint)
	draw_set_transform(Vector2.ZERO)


## A band of `texture` from `a` to `b`, `width` across.
func _draw_band(a: Vector2, b: Vector2, width: float, texture: Texture2D, tint: Color) -> void:
	var length := a.distance_to(b)
	draw_set_transform(a, (b - a).angle())
	draw_texture_rect(texture, Rect2(0, -width / 2.0, length, width), true, tint)
	draw_set_transform(Vector2.ZERO)


func _draw_area(place: Dictionary, biome: String) -> void:
	var area: Rect2 = _areas[int(place.id)]
	var deposit = place.deposit
	var resource: String = deposit.resource if deposit != null else ""
	draw_rect(area.grow(4), Color("3d3a34"))
	_fill(Art.ground(biome, resource, place.name), area, Color.WHITE)
	if deposit != null:
		var wear: float = {"pristine": 0.0, "healthy": 0.1, "worn": 0.22, "stripped": 0.32}.get(deposit.quality, 0.0)
		draw_rect(area, Color(0.35, 0.08, 0.02, wear))
	var centre := area.get_center()
	var feature := Art.feature(place)
	if feature != null:
		if deposit != null:
			# A deposit is scattered over its ground, more of it the fuller it is.
			var count := 1 + int(int(deposit.stock_percent) / 34)
			for spot in [Vector2(-0.22, -0.12), Vector2(0.2, 0.1), Vector2(-0.12, 0.24)].slice(0, count):
				var side := TILE * 1.9
				var at: Vector2 = centre + spot * area.size - Vector2.ONE * side / 2.0
				draw_texture_rect(feature, Rect2(at, Vector2(side, side)), false)
		else:
			var side := TILE * 2.6
			draw_texture_rect(feature, Rect2(centre - Vector2.ONE * side / 2.0, Vector2(side, side)), false)
	if place.graves.size() > 0:
		draw_texture_rect(Art.sprite("places", "grave"), Rect2(area.position + Vector2(8, 8), Vector2.ONE * TILE * 1.2), false)
	if place.held_by != null:
		draw_texture_rect(Art.sprite("places", "marker"), Rect2(Vector2(area.end.x - TILE * 1.3, area.position.y + 8), Vector2.ONE * TILE * 1.2), false)
	if place.spoils:
		draw_texture_rect(Art.sprite("places", "relic"), Rect2(area.end - Vector2.ONE * TILE * 1.3, Vector2.ONE * TILE), false)
	# The name, on a sign above the area.
	var font := ThemeDB.fallback_font
	var size := 17
	var width := font.get_string_size(place.name, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
	var sign := Rect2(Vector2(centre.x - width / 2.0 - 8, area.position.y - 30), Vector2(width + 16, 26))
	draw_rect(sign, Color(0.08, 0.07, 0.06, 0.75))
	draw_string(font, Vector2(sign.position.x + 8, sign.end.y - 7), place.name, HORIZONTAL_ALIGNMENT_LEFT, -1, size, Color.WHITE)


# --- Drawing who is where, every frame ---

## Everyone else walks toward their place in the area the rules put them in.
func _move_others(delta: float) -> void:
	var seen := {}
	for place in _scene.get("places", []):
		var area: Rect2 = _areas.get(int(place.id), Rect2())
		var index := 0
		for person in place.people:
			if person.you:
				continue
			var spot := _spot_in(area, person.name, index)
			index += 1
			seen[person.name] = true
			var id := int(place.id)
			if not _shown.has(person.name):
				_shown[person.name] = spot
			elif _seen_in.get(person.name, id) != id and _areas.has(_seen_in[person.name]):
				# They have moved on: out along the trail, through the middle of
				# where they were and where they are.
				_routes[person.name] = [_areas[_seen_in[person.name]].get_center(), area.get_center()]
			_seen_in[person.name] = id
			var route: Array = _routes.get(person.name, [])
			var goal: Vector2 = route[0] if route.size() > 0 else spot
			_shown[person.name] = (_shown[person.name] as Vector2).move_toward(goal, SPEED * 0.8 * delta)
			if route.size() > 0 and (_shown[person.name] as Vector2).distance_to(goal) < 2.0:
				route.pop_front()
	for name in _shown.keys():
		if not seen.has(name):
			_shown.erase(name)
			_seen_in.erase(name)
			_routes.erase(name)


## Where in `area` someone called `name` stands: always the same spot.
func _spot_in(area: Rect2, name: String, index: int) -> Vector2:
	var hash := absi(name.hash())
	var x := 0.18 + float(hash % 64) / 64.0 * 0.64
	var y := 0.45 + float((hash / 64 + index * 7) % 32) / 32.0 * 0.4
	return area.position + area.size * Vector2(x, y)


func _draw_actors() -> void:
	if _scene.is_empty():
		return
	for place in _scene.places:
		var area: Rect2 = _areas.get(int(place.id), Rect2())
		var lair := Vector2(area.end.x - TILE * 1.8, area.position.y + TILE * 2.2)
		for creature in place.creatures:
			var look := Art.creature(creature.word)
			var side := TILE * (3.2 if creature.word == "behemoth" else 2.0)
			_actors.draw_texture_rect(look, Rect2(lair - Vector2.ONE * side / 2.0, Vector2.ONE * side), false)
			lair.x -= TILE * 1.6
		var body_at := area.position + Vector2(TILE * 1.2, area.size.y - TILE * 1.4)
		for body in place.bodies:
			_actors.draw_texture_rect(Art.sprite("people", "body"), Rect2(body_at, Vector2.ONE * TILE * 1.1), false)
			body_at.x += TILE
		for person in place.people:
			var at: Vector2 = player if person.you else _shown.get(person.name, area.get_center())
			_draw_figure(person, at)


func _draw_figure(person: Dictionary, feet: Vector2) -> void:
	var ring := Color("f2c94c") if person.you else (Color("a3262a") if person.marked or person.outlaw else Color(0, 0, 0, 0.35))
	_actors.draw_set_transform(feet, 0, Vector2(1, 0.4))
	_actors.draw_circle(Vector2.ZERO, FIGURE * 0.42, Color(0, 0, 0, 0.3))
	_actors.draw_circle(Vector2.ZERO, FIGURE * 0.42, ring, false, 3.0, true)
	_actors.draw_set_transform(Vector2.ZERO)
	var look := Art.person(person)
	var tint := Color(1, 1, 1, 0.75) if person.spirit else Color.WHITE
	_actors.draw_texture_rect(look, Rect2(feet - Vector2(FIGURE / 2.0, FIGURE - 4), Vector2.ONE * FIGURE), false, tint)
	var font := ThemeDB.fallback_font
	var width := font.get_string_size(person.name, HORIZONTAL_ALIGNMENT_LEFT, -1, 13).x
	_actors.draw_string(font, feet + Vector2(-width / 2.0, -FIGURE - 2), person.name, HORIZONTAL_ALIGNMENT_LEFT, -1, 13, Color.WHITE)
