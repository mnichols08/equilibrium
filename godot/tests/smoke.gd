## Plays the real main scene headless and checks the game answers.
##
## godot --headless --path godot --script res://tests/smoke.gd
extends SceneTree

var failures := 0


func _initialize() -> void:
	var main: Control = load("res://main.tscn").instantiate()
	root.add_child(main)
	await process_frame

	check(main.scene.you.place_name == "Tidewatch Camp", "you start at camp")
	check(main.scene.company.size() == 3, "three bots for company")

	main.play("east")
	check(main.scene.you.place_name == "Shingle Beach", "a typed line moves you")

	var reef_way := -1
	for exit in main.scene.exits:
		if exit.to_name == "Kelp Shallows":
			reef_way = int(exit.to)
	main._go_to(reef_way)
	check(main.scene.you.place_name == "Kelp Shallows", "clicking a place next door goes there")

	main.play("gather")
	var carried := 0
	for item in main.scene.you.pack:
		carried += int(item.amount)
	check(carried > 0, "gathering fills the pack")

	var before: int = main.game.now()
	main._speed.selected = 3
	main._on_second()
	check(main.game.now() == before + 60, "the world goes on while you stand still")
	check(main.game.replays_identically(), "the whole game replays from its log")

	await process_frame
	print("smoke: %s" % ("ok" if failures == 0 else "%d failed" % failures))
	quit(1 if failures > 0 else 0)


func check(ok: bool, what: String) -> void:
	if not ok:
		failures += 1
		printerr("FAILED: " + what)
