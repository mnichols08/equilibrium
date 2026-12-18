## Draws the main scene for a moment and saves what it looks like.
##
## xvfb-run godot --path godot --rendering-driver opengl3 --script res://tests/shot.gd -- OUT.png
extends SceneTree


func _initialize() -> void:
	var out := "res://shot.png"
	var args := OS.get_cmdline_user_args()
	if args.size() > 0:
		out = args[0]
	var main: Control = load("res://main.tscn").instantiate()
	main.autostart = "founded"
	main.seed = int(OS.get_environment("SEED")) if OS.has_environment("SEED") else main.seed
	root.add_child(main)
	await process_frame
	main.play("call Saltmarch")
	for exit in main.scene.exits:
		if exit.open:
			main.play(exit.label)
			break
	main.play("gather")
	main._speed.selected = 3
	for second in 20:
		main._on_second()
	for frame in 90:
		await process_frame
	root.get_texture().get_image().save_png(out)
	quit()
