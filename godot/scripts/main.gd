## The game in Godot: the map on the left, where you stand on the right.
##
## The rules live in Rust (the eq-godot extension). This script only
## passes the player's lines to the game, lets time run as real seconds
## go by, and redraws from the scene the game hands back.
extends Control

const PANEL_WIDTH := 380
const LOG_LINES := 200
## World seconds per real second, by the speed picker's index.
const SPEEDS := [0, 1, 10, 60]
const SPEED_NAMES := ["Paused", "1×", "10×", "60×"]

@export var seed := 1
@export var bots := 3

var game: EquilibriumGame
var scene: Dictionary = {}

@onready var map: Control = $Map
var _where: Label
var _description: Label
var _status: Label
var _pack: Label
var _exits: HFlowContainer
var _actions: HFlowContainer
var _log: RichTextLabel
var _line: LineEdit
var _speed: OptionButton
var _clock: Timer


func _ready() -> void:
	game = EquilibriumGame.create(seed, bots)
	_build_panel()
	map.place_clicked.connect(_go_to)
	_clock = Timer.new()
	_clock.wait_time = 1.0
	_clock.timeout.connect(_on_second)
	add_child(_clock)
	_clock.start()
	_say(PackedStringArray([game.look()]))
	_refresh()


## Sends a line, as if typed, and shows what came of it.
func play(line: String) -> void:
	_say(PackedStringArray(["> " + line]))
	_say(game.input(line))
	_refresh()


func _on_second() -> void:
	var seconds: int = SPEEDS[_speed.selected]
	if seconds == 0:
		return
	_say(game.pass(seconds))
	_refresh()


func _go_to(id: int) -> void:
	for exit in scene.get("exits", []):
		if int(exit.to) == id:
			play(exit.label)
			return


func _refresh() -> void:
	var json := game.scene()
	scene = {} if json.is_empty() else JSON.parse_string(json)
	map.show_scene(scene)
	if scene.is_empty():
		return
	var you: Dictionary = scene.you
	_where.text = "%s   %s · %s tide" % [you.place_name, scene.clock, scene.tide]
	_description.text = you.description
	var land: String = scene.land if scene.land != null else "The land"
	var status := "%s %d (%s) · %s, %s\nHealth %d · Life %d" % [land, int(scene.vitality), scene.health, scene.era, scene.mood, int(you.health), int(you.life)]
	if int(you.taint) > 0:
		status += " · Taint %d%s" % [int(you.taint), " (marked)" if you.marked else ""]
	_status.text = status
	_pack.text = _describe_pack(you)
	_fill_exits()
	_fill_actions(you)


func _describe_pack(you: Dictionary) -> String:
	var carried := PackedStringArray()
	for item in you.pack:
		carried.append("%d %s" % [int(item.amount), item.name])
	var levels := PackedStringArray()
	for level in you.skills + you.attributes:
		if int(level.level) > 0:
			levels.append("%s %d" % [level.name, int(level.level)])
	var text := "You carry " + (", ".join(carried) if carried.size() > 0 else "nothing") + "."
	if levels.size() > 0:
		text += "\n" + "   ".join(levels)
	return text


func _fill_exits() -> void:
	_clear(_exits)
	for exit in scene.exits:
		var button := _button("Go %s\n%s" % [exit.label, exit.to_name], exit.label)
		button.disabled = not exit.open
		_exits.add_child(button)


func _fill_actions(you: Dictionary) -> void:
	_clear(_actions)
	if you.can_gather:
		_actions.add_child(_button("Gather", "gather"))
	if you.can_take:
		_actions.add_child(_button("Take", "take"))
	if you.can_rite:
		_actions.add_child(_button("Rite", "rite"))
	_actions.add_child(_button("Inspect", "inspect"))
	_actions.add_child(_button("Sleep" if not you.asleep else "Wake", "sleep" if not you.asleep else "wake"))


func _button(text: String, line: String) -> Button:
	var button := Button.new()
	button.text = text
	button.custom_minimum_size = Vector2(100, 0)
	button.pressed.connect(play.bind(line))
	return button


func _clear(box: Node) -> void:
	for child in box.get_children():
		box.remove_child(child)
		child.queue_free()


func _say(lines: PackedStringArray) -> void:
	for line in lines:
		_log.append_text(line + "\n")
	while _log.get_paragraph_count() > LOG_LINES:
		_log.remove_paragraph(0)


func _on_line_entered(text: String) -> void:
	_line.clear()
	if not text.strip_edges().is_empty():
		play(text.strip_edges())


func _build_panel() -> void:
	var panel := PanelContainer.new()
	panel.anchor_left = 1.0
	panel.anchor_right = 1.0
	panel.anchor_bottom = 1.0
	panel.offset_left = -PANEL_WIDTH
	var look := StyleBoxFlat.new()
	look.bg_color = Color("f6f1e4")
	look.set_content_margin_all(16)
	panel.add_theme_stylebox_override("panel", look)
	panel.theme = _light_theme()
	add_child(panel)

	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 10)
	panel.add_child(column)

	var title := Label.new()
	title.text = "EQUILIBRIUM"
	title.add_theme_font_size_override("font_size", 22)
	column.add_child(title)

	var top := HBoxContainer.new()
	column.add_child(top)
	_where = _label(top)
	_where.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_where.add_theme_font_size_override("font_size", 16)
	_speed = OptionButton.new()
	for name in SPEED_NAMES:
		_speed.add_item(name)
	_speed.selected = 1
	_speed.tooltip_text = "How fast the world goes on while you stand still"
	top.add_child(_speed)

	_description = _label(column)
	_status = _label(column)
	_pack = _label(column)
	_exits = HFlowContainer.new()
	column.add_child(_exits)
	_actions = HFlowContainer.new()
	column.add_child(_actions)

	_log = RichTextLabel.new()
	_log.scroll_following = true
	_log.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_log.add_theme_color_override("default_color", Color("24221e"))
	column.add_child(_log)

	_line = LineEdit.new()
	_line.placeholder_text = "Type a command (help, gather, north, wait 10m…)"
	_line.text_submitted.connect(_on_line_entered)
	column.add_child(_line)


## The panel's look: dark ink on paper, like the browser page.
func _light_theme() -> Theme:
	var theme := Theme.new()
	var ink := Color("24221e")
	theme.set_color("font_color", "Label", ink)
	for state in ["font_color", "font_hover_color", "font_focus_color"]:
		theme.set_color(state, "Button", ink)
	theme.set_color("font_pressed_color", "Button", Color.WHITE)
	theme.set_color("font_disabled_color", "Button", Color(ink, 0.4))
	theme.set_stylebox("normal", "Button", _box(Color("fffaf0"), Color("3d3a34")))
	theme.set_stylebox("hover", "Button", _box(Color("ffffff"), Color("1f4e79")))
	theme.set_stylebox("pressed", "Button", _box(Color("1f4e79"), Color("1f4e79")))
	theme.set_stylebox("focus", "Button", StyleBoxEmpty.new())
	theme.set_stylebox("disabled", "Button", _box(Color("efe9da"), Color(ink, 0.25)))
	theme.set_color("font_color", "LineEdit", ink)
	theme.set_color("font_placeholder_color", "LineEdit", Color(ink, 0.45))
	theme.set_color("caret_color", "LineEdit", ink)
	theme.set_stylebox("normal", "LineEdit", _box(Color("fffaf0"), Color("3d3a34")))
	theme.set_stylebox("focus", "LineEdit", _box(Color("fffaf0"), Color("1f4e79")))
	return theme


func _box(fill: Color, edge: Color) -> StyleBoxFlat:
	var box := StyleBoxFlat.new()
	box.bg_color = fill
	box.border_color = edge
	box.set_border_width_all(1)
	box.set_corner_radius_all(6)
	box.set_content_margin_all(6)
	return box


func _label(parent: Node) -> Label:
	var label := Label.new()
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.add_theme_color_override("font_color", Color("24221e"))
	parent.add_child(label)
	return label
