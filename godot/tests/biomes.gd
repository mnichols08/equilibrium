## Draws one land in each of the six biomes' art and saves a picture of
## each: a preview of the art only, the rules are not involved.
##
## xvfb-run godot --path godot --rendering-driver opengl3 --script res://tests/biomes.gd -- OUT_DIR
extends SceneTree

const BIOMES := {
	"the Rocky Shoreline": "tide-glass", "the Volcanic Highlands": "pyre-gem", "the Subterranean Caverns": "lumin-crystal",
	"the Reflective Wetlands": "mirror-sand", "the Salt Flats": "fossil bone", "the Bioluminescent Forest": "heartwood",
}


func _initialize() -> void:
	var out := "/tmp"
	if OS.get_cmdline_user_args().size() > 0:
		out = OS.get_cmdline_user_args()[0]
	var main: Control = load("res://main.tscn").instantiate()
	main.autostart = "founded"
	root.add_child(main)
	await process_frame
	main._clock.stop()
	var index := 0
	for biome in BIOMES:
		var scene: Dictionary = main.scene.duplicate(true)
		scene.biome = biome
		for place in scene.places:
			if place.deposit != null and place.deposit.resource == "tide-glass":
				place.deposit.resource = BIOMES[biome]
		main.map.show_scene(scene)
		for frame in 4:
			await process_frame
		root.get_texture().get_image().save_png("%s/biome-%d.png" % [out, index])
		index += 1
	quit()
