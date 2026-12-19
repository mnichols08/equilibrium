## The game in Godot, played like an action RPG: you walk the world with
## WASD or the mouse, act with a few keys, and see what happens on the
## map and in your bars. The full journal (every choice, the command line,
## the whole story) waits behind Tab.
##
## The rules live in Rust (the eq-godot extension). This script only
## passes the player's lines to the game, lets time run as real seconds
## go by, and redraws from the scene the game hands back.
extends Control

const PANEL_WIDTH := 340
const Art := preload("res://scripts/art.gd")
const Hud := preload("res://scripts/hud.gd")
const WebGame := preload("res://scripts/web_game.gd")
const Touch := preload("res://scripts/touch.gd")
const Keeper := preload("res://scripts/keeper.gd")
## How often the world is kept while you play, in real seconds.
const KEEP_EVERY := 10
## A pad's stick must be pushed this far before it counts.
const DEADZONE := 0.22
## How often a held key acts again, in seconds.
const REPEAT := 0.3
const PARCHMENT := Color("efe6d2")
const GOLD := Color("e0b44c")
const LOG_LINES := 200
## World seconds per real second, by the speed picker's index.
const SPEEDS := [0, 1, 10, 60]
const SPEED_NAMES := ["Paused", "1×", "10×", "60×"]

## Headings for each group of choices, in the order the game sends them.
const GROUPS := {
	"work": "Work", "people": "Here", "spirit": "Spirit", "land": "Your land",
	"trade": "Board", "faction": "Faction", "rest": "Rest", "view": "Look",
}

@export var seed := 1
@export var bots := 3
## Start straight away in this world ("founded" or "shoreline") without
## the start screen. Tests use it.
@export var autostart := ""

## The rules: the eq-godot extension's EquilibriumGame, or in a web page,
## the same rules compiled to WebAssembly (`web_game.gd`).
var game
var scene: Dictionary = {}
## Keeps the world between visits. A world started by `autostart` (a
## test's) is not kept unless a test sets one.
var keeper = Keeper.new()
var _since_kept := 0

@onready var map: Control = $Map
var _where: Label
var _description: Label
var _status: Label
var _health: ProgressBar
var _pack: Label
var _exits: HFlowContainer
var _actions: VBoxContainer
var _ask: ConfirmationDialog
var _ask_line: LineEdit
var _start: PanelContainer
var _log: RichTextLabel
var _line: LineEdit
var _speed: OptionButton
var _clock: Timer
var _panel: PanelContainer
var hud: Control
var _context_line := ""
var _held := 0.0
var touch: Control


func _ready() -> void:
	_build_panel()
	_build_ask()
	hud = Hud.new()
	add_child(hud)
	move_child(hud, _panel.get_index())
	touch = Touch.new()
	touch.visible = false
	touch.tapped.connect(_on_touch)
	add_child(touch)
	move_child(touch, _panel.get_index())
	if DisplayServer.is_touchscreen_available():
		_use_touch()
	show_journal(false)
	hud.visible = false
	map.place_clicked.connect(_go_to)
	map.struck.connect(play)
	_clock = Timer.new()
	_clock.wait_time = 1.0
	_clock.timeout.connect(_on_second)
	add_child(_clock)
	# A world a test starts is not kept over the player's own.
	if not autostart.is_empty():
		keeper = null
	if OS.has_feature("web"):
		# In a page, the rules are loading beside the game: wait for them. The
		# page's address can name a world to start in (?autostart=founded),
		# or ask to carry on in the kept one (?autostart=carry_on).
		while not WebGame.ready():
			await get_tree().create_timer(0.1).timeout
		var asked = JavaScriptBridge.eval("new URLSearchParams(location.search).get('autostart')", true)
		if asked is String and autostart.is_empty():
			autostart = asked
	match autostart:
		"carry_on":
			if not carry_on():
				_build_start()
		"founded":
			start_founded("Wren", seed)
		"shoreline":
			start_shoreline(seed, bots)
		_:
			_build_start()


## A new game from the rules: `kind` is "founded" or "create".
static func new_game(kind: String, world_seed: int, other) -> Object:
	if ClassDB.class_exists("EquilibriumGame"):
		return ClassDB.class_call_static("EquilibriumGame", kind, world_seed, other)
	return WebGame.founded(world_seed, other) if kind == "founded" else WebGame.create(world_seed, other)


## A world kept by `save`, or null if `json` isn't one this game can go on with.
static func resume_game(json: String) -> Object:
	if ClassDB.class_exists("EquilibriumGame"):
		return ClassDB.class_call_static("EquilibriumGame", "resume", json)
	return WebGame.resume(json)


## Picks the kept world up where it was left. Says whether there was one
## to pick up.
func carry_on() -> bool:
	if keeper == null:
		return false
	var resumed = resume_game(keeper.kept())
	if resumed == null:
		return false
	_begin(resumed)
	_say(PackedStringArray(["You pick up where you left off."]))
	if OS.has_feature("web"):
		# For the page's own check (tests/web_play.mjs): the tick it was picked up at.
		JavaScriptBridge.eval("window.eqCarriedOnAt = %d" % game.now(), true)
	return true


## Keeps the world as it stands, if this one is being kept.
func keep() -> void:
	if keeper != null and game != null and keeper.keep(game) and OS.has_feature("web"):
		# For the page's own check (tests/web_play.mjs): the tick last kept.
		JavaScriptBridge.eval("window.eqKeptAt = %d" % game.now(), true)
	_since_kept = 0


func _notification(what: int) -> void:
	# Leaving (closing the window, or the page going out of sight) keeps
	# the world first.
	if what in [NOTIFICATION_WM_CLOSE_REQUEST, NOTIFICATION_APPLICATION_FOCUS_OUT, NOTIFICATION_APPLICATION_PAUSED]:
		keep()


## The full game: four founded lands, yours the first.
func start_founded(name: String, world_seed: int) -> void:
	_begin(new_game("founded", world_seed, name))
	_say(PackedStringArray(["You are the first founder. Name your land, raise your house, grow strong enough to cross the pass, and deal with the other lands on the Meeting Ground."]))


## The Rocky Shoreline, one land, with bots for company.
func start_shoreline(world_seed: int, company: int) -> void:
	_begin(new_game("create", world_seed, company))


func _begin(started: Object) -> void:
	game = started
	if _start != null:
		_start.queue_free()
		_start = null
	_say(PackedStringArray([game.look()]))
	hud.visible = not _panel.visible
	_refresh()
	_clock.start()
	keep()
	if OS.has_feature("web"):
		# For the page's own check (tests/web_play.mjs): the game has begun, and replays.
		JavaScriptBridge.eval("window.eqPlaying = '%s'" % ("playing" if game.replays_identically() else "broken"), true)


## Sends a line, as if typed, and shows what came of it.
func play(line: String) -> void:
	_say(PackedStringArray(["> " + line]))
	_say(game.input(line), true)
	_refresh()


## Opens the journal (every choice, the story so far and the command
## line) or puts it away, leaving the world and the HUD.
func show_journal(open: bool) -> void:
	_panel.visible = open
	if open:
		keep()
	if hud != null:
		hud.visible = not open
	if touch != null:
		touch.visible = not open and _touching
	if map != null and map.world != null:
		map.world.set_panel_shift(190.0 if open else 0.0)


## What Space does where you stand: fight what is going for you, take
## what lies here, gather, or mend. A label and a line, or empty.
func context_action() -> Array:
	if scene.is_empty():
		return ["", ""]
	var you: Dictionary = scene.you
	var here: Dictionary = {}
	for place in scene.places:
		if place.here:
			here = place
	if you.afterlife != null:
		if you.can_gather:
			return ["Draw ectoplasm", "gather"]
		if you.can_spar:
			return ["Fight a shade", "spar"]
		return ["", ""]
	for creature in here.get("creatures", []):
		if creature.aggressive:
			return ["Fight the " + str(creature.word), "attack " + str(creature.word)]
	if you.can_take:
		return ["Take what lies here", "take"]
	if you.can_gather and here.get("deposit") != null:
		return ["Gather " + str(here.deposit.resource), "gather"]
	if you.can_rite:
		return ["Mend the ground", "rite"]
	for creature in here.get("creatures", []):
		return ["Hunt the " + str(creature.word), "attack " + str(creature.word)]
	return ["", ""]


func _input(event: InputEvent) -> void:
	if event is InputEventScreenTouch and not _touching:
		_use_touch()
	if game == null:
		return
	if event is InputEventJoypadButton and event.pressed:
		if _on_pad(event):
			get_viewport().set_input_as_handled()
		return
	if not (event is InputEventKey) or not event.pressed or event.echo:
		return
	match event.keycode:
		KEY_TAB:
			show_journal(not _panel.visible)
		KEY_ESCAPE:
			if not _panel.visible:
				return
			show_journal(false)
		_:
			return
	get_viewport().set_input_as_handled()


## Whether this is being played by touch: the touch controls show, the
## keys' hotbar doesn't, and everything is drawn bigger.
var _touching := false


func _use_touch() -> void:
	if _touching:
		return
	_touching = true
	# A phone's screen is small and close: draw the world and its controls at
	# a size a thumb can use, in either orientation.
	get_tree().root.content_scale_size = Vector2i(480, 480)
	hud.set_touch(true)
	touch.visible = not _panel.visible and game != null


func _on_touch(what: String) -> void:
	match what:
		"act":
			_act()
			_held = 0.0
		"practice":
			play("practice")
		"eat":
			play("eat")
		"rest":
			play("wake" if scene.get("you", {}).get("asleep", false) else "sleep")
		"journal":
			show_journal(true)


## A pad's buttons: A acts (hold it to keep at it), X practises, Y eats, B
## sleeps or wakes, Start or Back opens and shuts the journal.
func _on_pad(event: InputEventJoypadButton) -> bool:
	match event.button_index:
		JOY_BUTTON_START, JOY_BUTTON_BACK:
			show_journal(not _panel.visible)
		_ when _panel.visible:
			return false
		JOY_BUTTON_A:
			_act()
			_held = 0.0
		JOY_BUTTON_X:
			play("practice")
		JOY_BUTTON_Y:
			play("eat")
		JOY_BUTTON_B:
			play("wake" if scene.get("you", {}).get("asleep", false) else "sleep")
		_:
			return false
	return true


func _unhandled_input(event: InputEvent) -> void:
	if game == null or not (event is InputEventKey) or not event.pressed or event.echo:
		return
	match event.keycode:
		KEY_ENTER, KEY_KP_ENTER:
			show_journal(true)
			_line.grab_focus()
		KEY_SPACE:
			_act()
			_held = 0.0
		KEY_Q:
			play("practice")
		KEY_E:
			play("eat")
		KEY_R:
			play("wake" if scene.get("you", {}).get("asleep", false) else "sleep")
		_:
			return
	get_viewport().set_input_as_handled()


func _process(delta: float) -> void:
	if game == null:
		return
	var world: Node2D = map.world
	# The sticks: a pad's left stick, or the one under your thumb.
	var stick := Vector2(Input.get_joy_axis(0, JOY_AXIS_LEFT_X), Input.get_joy_axis(0, JOY_AXIS_LEFT_Y))
	if stick.length() < DEADZONE:
		stick = Vector2.ZERO
	world.drive = Vector2.ZERO if _panel.visible else (stick + (touch.direction if touch.visible else Vector2.ZERO)).limit_length(1.0)
	# Holding the act key, button or pad button keeps at it: the next swing or
	# haul as soon as you can.
	var holding: bool = Input.is_key_pressed(KEY_SPACE) or Input.is_joy_button_pressed(0, JOY_BUTTON_A) or (touch.visible and touch.acting)
	if _panel.visible or not holding:
		return
	_held += delta
	if _held >= REPEAT:
		_held = 0.0
		if not scene.get("you", {}).get("busy", true):
			_act()


func _act() -> void:
	var context := context_action()
	if not str(context[1]).is_empty():
		play(context[1])


func _on_second() -> void:
	if game == null:
		return
	var seconds: int = SPEEDS[_speed.selected]
	if seconds == 0:
		return
	_say(game.pass_time(seconds) if game is WebGame else game.pass(seconds), true)
	_refresh()
	_since_kept += 1
	if _since_kept >= KEEP_EVERY:
		keep()


func _go_to(id: int) -> void:
	for exit in scene.get("exits", []):
		if int(exit.to) == id:
			play(exit.label)
			return


func _refresh() -> void:
	var json: String = game.scene()
	scene = {} if json.is_empty() else JSON.parse_string(json)
	map.show_scene(scene)
	if scene.is_empty():
		return
	var you: Dictionary = scene.you
	_where.text = "%s   %s · %s tide" % [you.place_name, scene.clock, scene.tide]
	_description.text = you.description
	var land: String = scene.land if scene.land != null else "An unnamed land"
	if scene.biome != null:
		land += ", " + scene.biome
	_health.value = float(you.health)
	var status := "%s\nVitality %d (%s) · %s, %s\nHealth %d · Life %d · of %s" % [land, int(scene.vitality), scene.health, scene.era, scene.mood, int(you.health), int(you.life), you.bloodline]
	if int(you.taint) > 0:
		status += " · Taint %d%s" % [int(you.taint), " (marked)" if you.marked else ""]
	if int(you.infamy) > 0:
		status += " · Infamy %d%s" % [int(you.infamy), " (outlaw)" if you.outlaw else ""]
	_status.text = status
	_pack.text = _describe_pack(you)
	if you.afterlife != null:
		_status.text += "\nIn the afterlife: practised to %d of the %d you need to live again" % [int(you.afterlife.level), int(you.afterlife.needed)]
	if you.forgotten != null and not you.forgotten.unborn:
		_status.text += "\nForgotten: %d of %d memories found" % [int(you.forgotten.memories), int(you.forgotten.needed)]
	_fill_exits()
	var choices: Array = JSON.parse_string(game.choices())
	_fill_choices(choices)
	var lines: Array = choices.map(func(choice): return str(choice.line))
	var context := context_action()
	_context_line = context[1]
	var meat: bool = you.pack.any(func(item): return item.name == "meat")
	hud.show_you(scene, context[0], {"practice": lines.has("practice"), "eat": meat})
	touch.set_act_label(context[0])


func _describe_pack(you: Dictionary) -> String:
	var carried := PackedStringArray()
	for item in you.pack:
		carried.append("%d %s" % [int(item.amount), item.name])
	var levels := PackedStringArray()
	for level in you.skills + you.attributes:
		if int(level.level) > 0:
			levels.append("%s %d" % [level.name, int(level.level)])
	var text := "You carry " + (", ".join(carried) if carried.size() > 0 else "nothing") + "."
	var gear := PackedStringArray()
	for worn in you.gear:
		gear.append("%s (%d uses)" % [worn.name, int(worn.amount)])
	if gear.size() > 0:
		text += " Gear: " + ", ".join(gear) + "."
	if levels.size() > 0:
		text += "\n" + "   ".join(levels)
	return text


func _fill_exits() -> void:
	_clear(_exits)
	for exit in scene.exits:
		var button := _button("Go %s\n%s" % [exit.label, exit.to_name], play.bind(exit.label))
		button.disabled = not exit.open
		_exits.add_child(button)


## Every choice the game offers, under a heading per group. The game
## decides what is possible; this only lays the buttons out.
func _fill_choices(choices: Array) -> void:
	_clear(_actions)
	var row: HFlowContainer = null
	var group := ""
	for choice in choices:
		if choice.group != group:
			group = choice.group
			var heading := Label.new()
			heading.text = GROUPS.get(group, group.capitalize())
			heading.add_theme_font_size_override("font_size", 12)
			heading.modulate = Color(1, 1, 1, 0.6)
			_actions.add_child(heading)
			row = HFlowContainer.new()
			_actions.add_child(row)
		if choice.ask == null:
			row.add_child(_button(choice.label, play.bind(choice.line)))
		else:
			row.add_child(_button(choice.label + "…", _ask_for.bind(choice.ask, choice.line)))


## Asks for the words a command needs, starting from the game's example.
func _ask_for(question: String, example: String) -> void:
	_ask.dialog_text = question
	_ask_line.text = example
	_ask.popup_centered(Vector2i(460, 0))
	_ask_line.grab_focus()
	_ask_line.caret_column = example.length()


func _on_asked() -> void:
	var line := _ask_line.text.strip_edges()
	if not line.is_empty():
		play(line)


func _button(text: String, pressed: Callable) -> Button:
	var button := Button.new()
	button.text = text
	button.custom_minimum_size = Vector2(100, 0)
	button.pressed.connect(pressed)
	return button


func _clear(box: Node) -> void:
	for child in box.get_children():
		box.remove_child(child)
		child.queue_free()


func _say(lines: PackedStringArray, news := false) -> void:
	for line in lines:
		_log.append_text(line + "\n")
		if news and hud != null:
			hud.toast(line)
	while _log.get_paragraph_count() > LOG_LINES:
		_log.remove_paragraph(0)


func _on_line_entered(text: String) -> void:
	_line.clear()
	if not text.strip_edges().is_empty():
		play(text.strip_edges())


func _build_panel() -> void:
	var panel := PanelContainer.new()
	_panel = panel
	panel.anchor_left = 1.0
	panel.anchor_right = 1.0
	panel.anchor_bottom = 1.0
	panel.offset_left = -PANEL_WIDTH - 14
	panel.offset_right = -14
	panel.offset_top = 14
	panel.offset_bottom = -14
	panel.add_theme_stylebox_override("panel", _card())
	panel.theme = _light_theme()
	add_child(panel)

	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 10)
	panel.add_child(column)

	var title := Label.new()
	title.text = "EQUILIBRIUM"
	title.add_theme_font_size_override("font_size", 20)
	title.add_theme_color_override("font_color", GOLD)
	column.add_child(title)

	var top := HBoxContainer.new()
	column.add_child(top)
	_where = _label(top)
	_where.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_where.add_theme_font_size_override("font_size", 16)
	_speed = OptionButton.new()
	for name in SPEED_NAMES:
		_speed.add_item(name)
	_speed.selected = 2
	_speed.tooltip_text = "How fast the world goes on while you stand still"
	top.add_child(_speed)

	_description = _label(column)
	_description.add_theme_color_override("font_color", Color(PARCHMENT, 0.7))
	_description.add_theme_font_size_override("font_size", 13)
	var vitals := HBoxContainer.new()
	column.add_child(vitals)
	var heart := TextureRect.new()
	heart.texture = Art.sprite("icons", "health")
	heart.custom_minimum_size = Vector2(22, 22)
	heart.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	heart.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	vitals.add_child(heart)
	_health = ProgressBar.new()
	_health.show_percentage = false
	_health.custom_minimum_size = Vector2(0, 12)
	_health.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_health.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var bar := StyleBoxFlat.new()
	bar.bg_color = Color("c0392b")
	bar.set_corner_radius_all(4)
	var trough := StyleBoxFlat.new()
	trough.bg_color = Color(1, 1, 1, 0.12)
	trough.set_corner_radius_all(4)
	_health.add_theme_stylebox_override("fill", bar)
	_health.add_theme_stylebox_override("background", trough)
	vitals.add_child(_health)
	_status = _label(column)
	_status.add_theme_font_size_override("font_size", 13)
	_pack = _label(column)
	_exits = HFlowContainer.new()
	column.add_child(_exits)
	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	column.add_child(scroll)
	_actions = VBoxContainer.new()
	_actions.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(_actions)

	_log = RichTextLabel.new()
	_log.scroll_following = true
	_log.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_log.add_theme_color_override("default_color", Color(PARCHMENT, 0.8))
	_log.add_theme_font_size_override("normal_font_size", 13)
	column.add_child(_log)

	_line = LineEdit.new()
	_line.placeholder_text = "Type a command (help, gather, north, wait 10m…). Esc to play."
	_line.text_submitted.connect(_on_line_entered)
	column.add_child(_line)


## The look of the panels: parchment text on dark glass, with gold.
func _light_theme() -> Theme:
	var theme := Theme.new()
	theme.set_color("font_color", "Label", PARCHMENT)
	for state in ["font_color", "font_hover_color", "font_focus_color"]:
		theme.set_color(state, "Button", PARCHMENT)
	theme.set_color("font_pressed_color", "Button", Color("1b1a17"))
	theme.set_color("font_disabled_color", "Button", Color(PARCHMENT, 0.35))
	theme.set_stylebox("normal", "Button", _box(Color(1, 1, 1, 0.07), Color(GOLD, 0.35)))
	theme.set_stylebox("hover", "Button", _box(Color(GOLD, 0.18), GOLD))
	theme.set_stylebox("pressed", "Button", _box(GOLD, GOLD))
	theme.set_stylebox("focus", "Button", StyleBoxEmpty.new())
	theme.set_stylebox("disabled", "Button", _box(Color(1, 1, 1, 0.03), Color(1, 1, 1, 0.1)))
	theme.set_font_size("font_size", "Button", 13)
	theme.set_color("font_color", "LineEdit", PARCHMENT)
	theme.set_color("font_placeholder_color", "LineEdit", Color(PARCHMENT, 0.4))
	theme.set_color("caret_color", "LineEdit", GOLD)
	theme.set_stylebox("normal", "LineEdit", _box(Color(0, 0, 0, 0.35), Color(1, 1, 1, 0.15)))
	theme.set_stylebox("focus", "LineEdit", _box(Color(0, 0, 0, 0.45), GOLD))
	theme.set_color("font_color", "OptionButton", PARCHMENT)
	return theme


## A dark glass card for the panels to sit on.
func _card() -> StyleBoxFlat:
	var card := StyleBoxFlat.new()
	card.bg_color = Color(0.06, 0.06, 0.08, 0.84)
	card.border_color = Color(GOLD, 0.4)
	card.set_border_width_all(1)
	card.set_corner_radius_all(14)
	card.set_content_margin_all(16)
	card.shadow_color = Color(0, 0, 0, 0.4)
	card.shadow_size = 12
	return card


func _box(fill: Color, edge: Color) -> StyleBoxFlat:
	var box := StyleBoxFlat.new()
	box.bg_color = fill
	box.border_color = edge
	box.set_border_width_all(1)
	box.set_corner_radius_all(8)
	box.set_content_margin_all(7)
	return box


func _build_ask() -> void:
	_ask = ConfirmationDialog.new()
	_ask.title = "Equilibrium"
	_ask_line = LineEdit.new()
	_ask.add_child(_ask_line)
	_ask.register_text_enter(_ask_line)
	_ask.confirmed.connect(_on_asked)
	add_child(_ask)


## The start screen: which world to play.
func _build_start() -> void:
	_start = PanelContainer.new()
	_start.set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	_start.theme = _light_theme()
	_start.add_theme_stylebox_override("panel", _card())
	var column := VBoxContainer.new()
	column.custom_minimum_size = Vector2(420, 0)
	column.add_theme_constant_override("separation", 12)
	_start.add_child(column)
	var title := Label.new()
	title.text = "EQUILIBRIUM"
	title.add_theme_font_size_override("font_size", 26)
	column.add_child(title)
	var about := _label(column)
	about.text = "A world that remembers how you treated it. The full game is four founded lands: yours, and three founded by others, peaceful, warlike and aloof."
	var name_line := LineEdit.new()
	name_line.placeholder_text = "Your name"
	name_line.text = "Wren"
	column.add_child(name_line)
	var seed_line := SpinBox.new()
	seed_line.prefix = "World seed"
	seed_line.max_value = 1000000
	seed_line.value = seed
	column.add_child(seed_line)
	if keeper != null and keeper.has_world():
		var onward := Button.new()
		onward.text = "Carry on where you left off"
		onward.pressed.connect(func():
			if not carry_on():
				onward.text = "That world can't be picked up by this version"
				onward.disabled = true)
		column.add_child(onward)
		var fresh := _label(column)
		fresh.text = "Or start again, which replaces the world you left:"
	var founded := Button.new()
	founded.text = "Found a land (the full game)"
	founded.pressed.connect(func(): start_founded(_first_word(name_line.text), int(seed_line.value)))
	column.add_child(founded)
	var shore := Button.new()
	shore.text = "The Rocky Shoreline (one land, %d bots)" % bots
	shore.pressed.connect(func(): start_shoreline(int(seed_line.value), bots))
	column.add_child(shore)
	add_child(_start)


## Names are one word in the world; keep the first, or a default.
func _first_word(text: String) -> String:
	var words := text.strip_edges().split(" ", false)
	return words[0] if words.size() > 0 else "Wren"


func _label(parent: Node) -> Label:
	var label := Label.new()
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.add_theme_color_override("font_color", PARCHMENT)
	parent.add_child(label)
	return label
