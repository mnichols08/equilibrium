## Plays the real main scene headless and checks the game answers.
##
## godot --headless --path godot --script res://tests/smoke.gd
extends SceneTree

var failures := 0


func _initialize() -> void:
	var main: Control = load("res://main.tscn").instantiate()
	main.autostart = "shoreline"
	root.add_child(main)
	await process_frame

	check(main.scene.you.place_name == "Tidewatch Camp", "you start at camp")
	check(main.scene.company.size() == 3, "three bots for company")
	check(not main._panel.visible and main.hud.visible, "you play from the HUD; the journal waits behind Tab")
	main.show_journal(true)
	check(main._panel.visible and not main.hud.visible, "Tab opens the journal")
	main.show_journal(false)

	# Walk out of camp on foot, to the place east of it.
	var world: Node2D = main.map.world
	var beach := -1
	for exit in main.scene.exits:
		if exit.label == "east":
			beach = int(exit.to)
	world.walk_to(world._area_of(beach).get_center())
	for frame in 400:
		world.step(Vector2.ZERO, 0.05)
	check(main.scene.you.place_name == "Shingle Beach", "walking into the next place goes there")
	check(world._area_of(beach).has_point(world.player), "and you are standing in it")
	check(world._way in ["left", "right", "up", "down"], "you face the way you walked")
	var walker := {"spirit": false, "asleep": false, "blood": "tidal"}
	check(load("res://scripts/art.gd").walk(walker, "left", 2) != null, "the walk sheets are cut into frames")
	main.play("west")
	check(main.scene.you.place_name == "Tidewatch Camp", "a typed line moves you back")
	check(world._area_of(int(main.scene.places.filter(func(p): return p.here)[0].id)).has_point(world.player), "and the world puts you there")
	main.play("east")
	check(main.scene.you.place_name == "Shingle Beach", "a typed line moves you")

	var reef_way := -1
	for exit in main.scene.exits:
		if exit.to_name == "Kelp Shallows":
			reef_way = int(exit.to)
	main._go_to(reef_way)
	check(main.scene.you.place_name == "Kelp Shallows", "clicking a place next door goes there")

	check(main.context_action()[1] == "gather", "Space gathers where there is something to gather")
	main._act()
	var carried := 0
	for item in main.scene.you.pack:
		carried += int(item.amount)
	check(carried > 0, "gathering fills the pack")

	var shallows := int(main.scene.places.filter(func(p): return p.here)[0].id)
	main.play(main.scene.exits.filter(func(e): return e.to_name == "Shingle Beach")[0].label)
	var beach_id := int(main.scene.places.filter(func(p): return p.here)[0].id)

	# Halfway along a trail, the world going on leaves you where you stand.
	var back_to := -1
	for exit in main.scene.exits:
		if int(exit.to) == shallows:
			back_to = shallows
	var from_centre: Vector2 = world._area_of(beach_id).get_center()
	var toward: Vector2 = world._area_of(back_to).get_center()
	var on_trail := Vector2.ZERO
	for step in 200:
		var point := from_centre.lerp(toward, step / 200.0)
		if world.walkable(point) and world._area_at(point) < 0:
			on_trail = point
			break
	check(on_trail != Vector2.ZERO, "there is a trail between the beach and the shallows")
	world.player = on_trail
	main._on_second()
	check(world.player == on_trail, "the world going on leaves you on the trail, not back in the middle")

	# A phone: touch controls stand in for the keys, and a pad works too.
	main._use_touch()
	check(main.touch.visible and not main.hud._hotbar.visible, "by touch, the touch controls show")
	main.touch.direction = Vector2(1, 0)
	main._process(0.016)
	check(world.drive == Vector2(1, 0), "the stick under your thumb walks you")
	main.touch.direction = Vector2.ZERO
	main._process(0.016)

	var before: int = main.game.now()
	main._speed.selected = 3
	main._on_second()
	check(main.game.now() == before + 60, "the world goes on while you stand still")
	check(main.game.replays_identically(), "the whole game replays from its log")

	# The world is kept between visits, and picked up where it was left.
	check(main.keeper == null, "a test's world is not kept over yours")
	var keeper = load("res://scripts/keeper.gd").new("user://smoke_world.json")
	keeper.forget()
	main.keeper = keeper
	main.keep()
	check(keeper.has_world(), "the world is kept")
	var left_at: int = main.game.now()
	var left_scene: String = main.game.scene()
	main._on_second()
	check(main.game.now() > left_at, "and goes on after it was kept")
	check(main.carry_on(), "the kept world can be picked up")
	check(main.game.now() == left_at and main.game.scene() == left_scene, "exactly where it was left")
	check(main.game.replays_identically(), "and a picked-up world replays from where it was picked up")
	check(main.resume_game("not a world") == null, "anything else is refused")
	keeper.forget()
	check(not keeper.has_world(), "a kept world can be forgotten")

	main.queue_free()
	await _founded_world()

	await process_frame
	print("smoke: %s" % ("ok" if failures == 0 else "%d failed" % failures))
	quit(1 if failures > 0 else 0)


func check(ok: bool, what: String) -> void:
	if not ok:
		failures += 1
		printerr("FAILED: " + what)


## The full game: a founder's choices, a prompt answered, time running.
func _founded_world() -> void:
	var main: Control = load("res://main.tscn").instantiate()
	main.autostart = "founded"
	root.add_child(main)
	await process_frame

	var choices: Array = JSON.parse_string(main.game.choices())
	var naming := choices.filter(func(choice): return choice.line == "call ")
	check(naming.size() == 1 and naming[0].ask != null, "a founder is asked to name the land")
	check(choices.any(func(choice): return choice.group == "view"), "views are always offered")
	check(not choices.any(func(choice): return choice.line == "gather"), "there is nothing to gather in the haven")

	main._ask_for(naming[0].ask, naming[0].line)
	main._ask_line.text = "call Saltmarch"
	main._on_asked()
	check(main.scene.land == "Saltmarch", "answering the prompt names the land")
	choices = JSON.parse_string(main.game.choices())
	check(not choices.any(func(choice): return choice.line == "call "), "a land is named once")

	var buttons := 0
	for row in main._actions.get_children():
		buttons += row.get_child_count() if row is HFlowContainer else 0
	check(buttons == choices.size(), "every choice is a button")

	main._speed.selected = 3
	for minute in 30:
		main._on_second()
	check(main.game.now() >= 1800, "half an hour of a founded world passes")
	check(main.game.replays_identically(), "the founded world replays from its log")
	main.queue_free()
