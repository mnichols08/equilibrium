## The land as one walkable 2D world.
##
## The rules see a land as places joined by ways. Here the land is one
## surface (drawn by shaders/terrain.gdshader): each place an area of its
## biome's ground, the ways between them trails or water crossings, and
## beyond them the biome's wild ground. You walk with the arrow keys or WASD,
## or by clicking. Walking from one area into the next asks the rules to
## make that move; if they refuse, you are turned back. Everyone else stands
## in their area and walks the trails when the rules move them.
##
## Like the rest of the Godot project it holds no rules: it draws the scene
## it is given and reports where you tried to go.
extends Node2D

const Art := preload("res://scripts/art.gd")
const TERRAIN := preload("res://shaders/terrain.gdshader")

## You walked into the area of the place with this id.
signal walked_into(id: int)
## You clicked someone or something to strike it: the line that does.
signal struck(line: String)

## One tile of ground, in pixels.
const TILE := 48.0
## How many tiles across an area is.
const AREA := 8
## How many tiles from one area's corner to the next one's.
const STRIDE := 12
## How far either side of a trail's middle you can walk.
const TRAIL := 0.9 * TILE
const SPEED := 240.0
const FIGURE := 72.0
## How far right of you the camera looks, so the panel doesn't hide you.
var panel_shift := 0.0

var _scene: Dictionary = {}
## Each place's area, by id.
var _areas: Dictionary = {}
## The trails: [from id, to id, start, end, open, tidal].
var _trails: Array = []
## Where you are, the area you were last let into, and where you are going.
var player := Vector2.ZERO
var _home := -1
var _target = null
var _asked := -1
## Where a stick (a pad's, or the touch screen's) pushes you, its length 0 to 1.
var drive := Vector2.ZERO
var _facing := 1.0
var _way := "down"
var _walking := 0.0
## Everyone else: where they are drawn, the place they were last seen in,
## the points they are walking through, and which way they face.
var _shown: Dictionary = {}
var _seen_in: Dictionary = {}
var _routes: Dictionary = {}
var _faces: Dictionary = {}
## What can be clicked to strike it this frame: [rect, line].
var _targets: Array = []
var _ways: Dictionary = {}
var _bounds := Rect2()
var _camera: Camera2D
var _terrain: Node2D
var _props: Node2D
var _actors: Node2D
var _material: ShaderMaterial


func _ready() -> void:
	_material = ShaderMaterial.new()
	_material.shader = TERRAIN
	_material.set_shader_parameter("atlas", Art.ground_atlas())
	var noise := NoiseTexture2D.new()
	noise.seamless = true
	noise.width = 512
	noise.height = 512
	noise.noise = FastNoiseLite.new()
	noise.noise.frequency = 0.012
	noise.noise.fractal_octaves = 4
	_material.set_shader_parameter("noise", noise)
	_terrain = Node2D.new()
	_terrain.material = _material
	_terrain.draw.connect(func(): _terrain.draw_rect(_bounds, Color.WHITE))
	add_child(_terrain)
	_props = Node2D.new()
	_props.draw.connect(_draw_props)
	add_child(_props)
	_actors = Node2D.new()
	_actors.draw.connect(_draw_actors)
	add_child(_actors)
	_camera = Camera2D.new()
	_camera.position_smoothing_enabled = true
	_camera.position_smoothing_speed = 6.0
	_camera.zoom = Vector2.ONE * 0.85
	# The panel covers the right of the screen: keep you in the middle of the rest.
	_camera.offset = Vector2(panel_shift, 0)
	add_child(_camera)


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
	# Where the rules put you is where you are, unless you walked there. On
	# your own ground or a trail from it, you stay where you are: being put
	# back in the middle of the place every time the world goes on was the
	# "teleported back" of walking a trail.
	if here != _home:
		if not (_home >= 0 and _areas.has(_home) and _asked == here):
			player = _area_of(here).get_center() + Vector2(0, TILE)
			_target = null
		_home = here
	elif not walkable(player):
		player = _edge_of(here, player)
		_target = null
	_asked = -1
	if land_changed:
		_camera.position = player
		_camera.reset_smoothing()
	_terrain.queue_redraw()
	_props.queue_redraw()


## The rules would not have you go: back to the edge of where you are.
func turn_back() -> void:
	player = _edge_of(_home, player)
	_asked = -1
	_target = null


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
	_walking = 0.0
	if direction != Vector2.ZERO:
		# A stick pushed a little walks slowly.
		var moved := direction.limit_length(1.0) * SPEED * delta
		for attempt in [moved, Vector2(moved.x, 0), Vector2(0, moved.y)]:
			if walkable(player + attempt):
				player += attempt
				_walking = 1.0
				if absf(attempt.x) > 0.5:
					_facing = signf(attempt.x)
				_way = _way_of(attempt)
				break
		if _walking == 0.0:
			_target = null
	var inside := _area_at(player)
	if inside >= 0 and inside != _home and inside != _asked:
		_asked = inside
		walked_into.emit(inside)
		# The rules said no: back to where you were.
		if _here() != inside:
			turn_back()


func _process(delta: float) -> void:
	var direction := Input.get_vector("ui_left", "ui_right", "ui_up", "ui_down") + drive
	direction = direction.limit_length(1.0)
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
				var point := get_global_mouse_position()
				var line := target_at(point)
				if line.is_empty():
					walk_to(point)
				else:
					struck.emit(line)
			MOUSE_BUTTON_WHEEL_UP:
				_camera.zoom = (_camera.zoom * 1.1).clamp(Vector2.ONE * 0.3, Vector2.ONE * 2.0)
			MOUSE_BUTTON_WHEEL_DOWN:
				_camera.zoom = (_camera.zoom / 1.1).clamp(Vector2.ONE * 0.3, Vector2.ONE * 2.0)


## Whether `point` is ground you can stand on: in an area, or on an open trail.
func walkable(point: Vector2) -> bool:
	for id in _areas:
		if _areas[id].grow(-TILE * 0.3).has_point(point):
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
	var area := _area_of(id).grow(-TILE)
	return Vector2(clampf(point.x, area.position.x, area.end.x), clampf(point.y, area.position.y, area.end.y))


func _here() -> int:
	for place in _scene.get("places", []):
		if place.here:
			return int(place.id)
	return -1


func _first_place(scene: Dictionary) -> int:
	var places: Array = scene.get("places", [])
	return int(places[0].id) if places.size() > 0 else -1


func _biome() -> String:
	return _scene.biome if _scene.get("biome") != null else ""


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
	_bounds = _bounds.grow(STRIDE * TILE * 1.6)
	for link in _scene.links:
		var from := int(link.from)
		var to := int(link.to)
		if _areas.has(from) and _areas.has(to):
			_trails.append([from, to, _areas[from].get_center(), _areas[to].get_center(), bool(link.open), bool(link.tidal)])
	_feed_terrain()


## Hands the terrain shader the land's shape.
func _feed_terrain() -> void:
	var biome := _biome()
	var areas := PackedVector4Array()
	var grounds := PackedFloat32Array()
	for place in _scene.places:
		var area: Rect2 = _areas[int(place.id)]
		areas.append(Vector4(area.position.x, area.position.y, area.size.x, area.size.y))
		var resource: String = place.deposit.resource if place.deposit != null else ""
		# After an eruption, lava lies over the place until it cools.
		grounds.append(float(Art.GROUNDS.find("lava")) if place.get("lava", false) else Art.ground_index(biome, resource, place.name))
	var trails := PackedVector4Array()
	var kinds := PackedFloat32Array()
	for trail in _trails:
		trails.append(Vector4(trail[2].x, trail[2].y, trail[3].x, trail[3].y))
		kinds.append(0.0 if not trail[5] else (1.0 if trail[4] else 2.0))
	areas.resize(32)
	grounds.resize(32)
	trails.resize(48)
	kinds.resize(48)
	var beyond := Art.beyond(biome)
	_material.set_shader_parameter("areas", areas)
	_material.set_shader_parameter("area_ground", grounds)
	_material.set_shader_parameter("area_count", mini(_scene.places.size(), 32))
	_material.set_shader_parameter("trails", trails)
	_material.set_shader_parameter("trail_kind", kinds)
	_material.set_shader_parameter("trail_count", mini(_trails.size(), 48))
	_material.set_shader_parameter("beyond_ground", float(Art.GROUNDS.find(beyond[0])))
	_material.set_shader_parameter("beyond_kind", beyond[1])
	_material.set_shader_parameter("path_ground", float(Art.GROUNDS.find(Art.path(biome))))
	_material.set_shader_parameter("crossing_ground", float(Art.GROUNDS.find("shallow_water")))
	_material.set_shader_parameter("trail_width", TRAIL)


func _distance_to_segment(point: Vector2, a: Vector2, b: Vector2) -> float:
	return point.distance_to(Geometry2D.get_closest_point_to_segment(point, a, b))


# --- What stands on the land: drawn again when the scene changes ---

func _draw_props() -> void:
	if _scene.is_empty():
		return
	for place in _scene.places:
		_draw_place(place)


func _draw_place(place: Dictionary) -> void:
	var area: Rect2 = _areas[int(place.id)]
	var centre := area.get_center()
	var deposit = place.deposit
	var feature := Art.feature(place)
	if feature != null:
		if deposit != null:
			# A deposit lies over its ground, more of it the fuller it is.
			var count := 1 + int(int(deposit.stock_percent) / 26)
			var spots := [Vector2(-0.2, -0.1), Vector2(0.18, 0.05), Vector2(-0.05, 0.22), Vector2(0.24, -0.2)]
			for spot in spots.slice(0, count):
				_prop(feature, centre + (spot as Vector2) * area.size, TILE * 2.1)
		else:
			_prop(feature, centre - Vector2(0, TILE * 0.4), TILE * (3.4 if place.hall else 3.0))
	if place.graves.size() > 0:
		_prop(Art.sprite("places", "grave"), area.position + Vector2(TILE * 1.4, TILE * 1.6), TILE * 1.5)
	if place.held_by != null:
		_prop(Art.sprite("places", "marker"), Vector2(area.end.x - TILE * 1.3, area.position.y + TILE * 1.7), TILE * 1.6)
	# A freed shard of the relic glows where it lies.
	for shard in place.get("shards", []):
		var at := area.end - Vector2(TILE * 2.6, TILE * 1.4)
		_props.draw_circle(at - Vector2(0, TILE * 0.5), TILE * 0.9, Color(0.75, 0.55, 1.0, 0.25))
		_prop(Art.sprite("places", "relic"), at, TILE * 1.4)
	if place.spoils:
		_prop(Art.sprite("places", "relic"), area.end - Vector2(TILE * 1.4, TILE * 1.2), TILE * 1.2)
	_sign(place.name, Vector2(centre.x, area.position.y + TILE * 0.35), place.here)


## A sprite standing on the ground at `feet`, `side` tall, with its shadow.
func _prop(texture: Texture2D, feet: Vector2, side: float) -> void:
	if texture == null:
		return
	_props.draw_set_transform(feet + Vector2(side * 0.06, -side * 0.08), 0, Vector2(1, 0.32))
	_props.draw_circle(Vector2.ZERO, side * 0.4, Color(0, 0, 0, 0.28))
	_props.draw_set_transform(Vector2.ZERO)
	_props.draw_texture_rect(texture, Rect2(feet - Vector2(side / 2.0, side * 0.92), Vector2(side, side)), false)


## A place's name, lettered on the ground.
func _sign(text: String, at: Vector2, here: bool) -> void:
	var font := ThemeDB.fallback_font
	var size := 22
	var width := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
	var colour := Color("f2c94c") if here else Color(1, 1, 1, 0.92)
	_props.draw_string_outline(font, at - Vector2(width / 2.0, 0), text, HORIZONTAL_ALIGNMENT_LEFT, -1, size, 6, Color(0, 0, 0, 0.7))
	_props.draw_string(font, at - Vector2(width / 2.0, 0), text, HORIZONTAL_ALIGNMENT_LEFT, -1, size, colour)


# --- Who is where: drawn every frame ---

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
			var was: Vector2 = _shown[person.name]
			_shown[person.name] = was.move_toward(goal, SPEED * 0.75 * delta)
			if absf(goal.x - was.x) > 1.0:
				_faces[person.name] = signf(goal.x - was.x)
			if was.distance_to(goal) > 1.0:
				_ways[person.name] = _way_of(goal - was)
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
	var x := 0.15 + float(hash % 64) / 64.0 * 0.7
	var y := 0.5 + float((hash / 64 + index * 7) % 32) / 32.0 * 0.38
	return area.position + area.size * Vector2(x, y)


## The line that strikes whatever is drawn at `point`, if it is something
## here that can be struck; empty if not.
func target_at(point: Vector2) -> String:
	for target in _targets:
		if (target[0] as Rect2).has_point(point):
			return target[1]
	return ""


## Lets the camera keep you clear of a panel `shift` pixels wide.
func set_panel_shift(shift: float) -> void:
	panel_shift = shift
	if _camera != null:
		_camera.offset = Vector2(shift, 0)


func _draw_actors() -> void:
	_targets.clear()
	if _scene.is_empty():
		return
	# Everything standing is drawn from the back to the front.
	var standing: Array = []
	for place in _scene.places:
		var area: Rect2 = _areas.get(int(place.id), Rect2())
		var lair := Vector2(area.end.x - TILE * 1.8, area.position.y + TILE * 3.4)
		for creature in place.creatures:
			var big: bool = creature.word in ["behemoth", "colossus", "leviathan", "overmind"]
			var side := TILE * (4.2 if big else 2.6)
			standing.append([lair.y, "creature", creature, lair, side, place.here])
			lair.x -= TILE * 2.0
		var body_at := area.position + Vector2(TILE * 1.6, area.size.y - TILE * 1.2)
		for body in place.bodies:
			standing.append([body_at.y, "body", body, body_at, TILE * 1.6])
			body_at.x += TILE * 1.4
		for person in place.people:
			var at: Vector2 = player if person.you else _shown.get(person.name, area.get_center())
			standing.append([at.y, "person", person, at, FIGURE])
	standing.sort_custom(func(a, b): return a[0] < b[0])
	var clock := Time.get_ticks_msec() / 1000.0
	for thing in standing:
		match thing[1]:
			"creature":
				var bob := sin(clock * 1.6 + thing[3].x) * 3.0
				var foe: Dictionary = thing[2]
				var hostile := Color("d64545") if foe.aggressive else Color(0, 0, 0, 0)
				_figure(Art.creature(foe.word), thing[3], thing[4], 1.0, bob, Color.WHITE, hostile)
				if thing[5]:
					var side: float = thing[4]
					_targets.append([Rect2(thing[3] - Vector2(side / 2.0, side), Vector2(side, side)), "attack " + str(foe.word)])
					_bar(thing[3] - Vector2(side * 0.3, side + 4), side * 0.6, float(foe.health) / maxf(float(foe.get("max_health", 100)), 1.0))
			"body":
				_figure(Art.sprite("people", "body"), thing[3], thing[4], 1.0, 0.0, Color.WHITE, Color(0, 0, 0, 0))
			"person":
				_draw_person(thing[2], thing[3], clock)


func _draw_person(person: Dictionary, feet: Vector2, clock: float) -> void:
	var moving := _walking if person.you else (1.0 if _routes.get(person.name, []).size() > 0 else 0.0)
	var bob := absf(sin(clock * 9.0)) * -5.0 * moving
	if person.spirit:
		bob = sin(clock * 2.0 + feet.x) * 6.0 - 10.0
	var facing := _facing if person.you else float(_faces.get(person.name, 1.0))
	var ring := Color("f2c94c") if person.you else (Color("d64545") if person.marked or person.outlaw else Color(0, 0, 0, 0))
	# Whoever holds a shard of the relic is marked out by its glow.
	if person.get("shard") != null:
		ring = Color("b48cff")
	var tint := Color(1, 1, 1, 0.7) if person.spirit else Color.WHITE
	# A bloodline with a walk sheet walks: four frames a step, the way it is
	# going. One without keeps its single figure, turned and bobbing.
	var way: String = _way if person.you else str(_ways.get(person.name, "down"))
	var frame := int(clock * 8.0) % 4 if moving > 0.0 else 0
	var walking := Art.walk(person, way, frame)
	if walking != null:
		_figure(walking, feet, FIGURE, 1.0, 0.0, tint, ring)
	else:
		_figure(Art.person(person), feet, FIGURE, facing, bob, tint, ring)
	if not person.you and person.get("can_attack", false):
		_targets.append([Rect2(feet - Vector2(FIGURE / 2.0, FIGURE), Vector2(FIGURE, FIGURE)), "attack " + str(person.name).to_lower()])
	if not person.you:
		var font := ThemeDB.fallback_font
		var width := font.get_string_size(person.name, HORIZONTAL_ALIGNMENT_LEFT, -1, 15).x
		var at := feet + Vector2(-width / 2.0, -FIGURE - 6 + bob)
		_actors.draw_string_outline(font, at, person.name, HORIZONTAL_ALIGNMENT_LEFT, -1, 15, 5, Color(0, 0, 0, 0.75))
		_actors.draw_string(font, at, person.name, HORIZONTAL_ALIGNMENT_LEFT, -1, 15, Color.WHITE)


## A small health bar `width` wide at `at`, `full` of the way filled.
func _bar(at: Vector2, width: float, full: float) -> void:
	_actors.draw_rect(Rect2(at, Vector2(width, 6)), Color(0, 0, 0, 0.6))
	_actors.draw_rect(Rect2(at + Vector2(1, 1), Vector2((width - 2) * clampf(full, 0.0, 1.0), 4)), Color("e05252"))


## Which way a move along `delta` faces: "left", "right", "up" or "down".
static func _way_of(delta: Vector2) -> String:
	if absf(delta.x) >= absf(delta.y):
		return "left" if delta.x < 0 else "right"
	return "up" if delta.y < 0 else "down"


## A figure standing at `feet`: its shadow, a ring if it matters, and the
## sprite, turned to face left or right and lifted by `bob`.
func _figure(texture: Texture2D, feet: Vector2, side: float, facing: float, bob: float, tint: Color, ring: Color) -> void:
	if texture == null:
		return
	_actors.draw_set_transform(feet, 0, Vector2(1, 0.35))
	_actors.draw_circle(Vector2.ZERO, side * 0.32, Color(0, 0, 0, 0.32))
	if ring.a > 0:
		_actors.draw_circle(Vector2.ZERO, side * 0.38, ring, false, 4.0, true)
	_actors.draw_set_transform(feet + Vector2(0, bob), 0, Vector2(facing, 1))
	_actors.draw_texture_rect(texture, Rect2(Vector2(-side / 2.0, -side * 0.94), Vector2(side, side)), false, tint)
	_actors.draw_set_transform(Vector2.ZERO)
