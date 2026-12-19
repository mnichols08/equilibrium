## The action HUD: what you need while you play, and nothing to read.
##
## Your bars in the corner, a hotbar of keys at the bottom, and what just
## happened floating up and fading away. Everything else (the full
## journal, the command line, every choice) waits behind Tab.
extends Control

const Art := preload("res://scripts/art.gd")
const PARCHMENT := Color("efe6d2")
const GOLD := Color("e0b44c")
## How long a line of news stays, in seconds, and how many show at once.
const TOAST_SECONDS := 5.0
const TOASTS := 5

## The keys, what each is called, and the slot it shows in.
const KEYS := [["Space", "context"], ["Q", "practice"], ["E", "eat"], ["R", "rest"], ["Tab", "journal"]]

var _where: Label
var _bars: Dictionary = {}
var _slots: Dictionary = {}
var _toasts: VBoxContainer
var _hint: Label
var _hotbar: Control
var _last_health := -1
## Lines worth floating up: what happens to you, not everyone else's day.
var _yours := RegEx.create_from_string("(?i)\\b(you|your)\\b")


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_build_bars()
	_build_hotbar()
	_toasts = VBoxContainer.new()
	_toasts.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_toasts.anchor_top = 1.0
	_toasts.anchor_bottom = 1.0
	_toasts.offset_left = 18
	_toasts.offset_top = -330
	_toasts.offset_bottom = -110
	_toasts.offset_right = 620
	_toasts.alignment = BoxContainer.ALIGNMENT_END
	add_child(_toasts)


var _touch := false


## Plays by touch: the touch controls stand in for the keys' hotbar, and
## news keeps clear of the thumbs.
func set_touch(on: bool) -> void:
	_touch = on
	_hotbar.visible = not on
	_hint.visible = false
	_toasts.offset_bottom = -260 if on else -110
	_toasts.offset_top = -480 if on else -330


## Shows `you` (the scene's `you`) and what the keys would do now.
func show_you(scene: Dictionary, context: String, can: Dictionary) -> void:
	var you: Dictionary = scene.you
	_where.text = "%s · %s" % [you.place_name, scene.clock]
	var health := int(you.health)
	if _last_health >= 0 and health != _last_health:
		_float_number(health - _last_health)
	_last_health = health
	_set_bar("health", float(you.health), float(you.get("max_health", 100)))
	_set_bar("stamina", float(you.get("stamina", 100)), 100.0)
	_set_bar("essence", float(you.get("essence", 0)), float(you.get("essence_capacity", 50)))
	_set_bar("resolve", float(you.get("resolve", 0)), 100.0)
	_slot("context", context if not context.is_empty() else "—", not context.is_empty())
	_slot("practice", "Practice", can.get("practice", false))
	_slot("eat", "Eat", can.get("eat", false))
	_slot("rest", "Wake" if you.asleep else "Sleep", true)
	_slot("journal", "Journal", true)
	_hint.text = "" if context.is_empty() else "Space · " + context
	_hint.visible = not context.is_empty() and not _touch


## Floats `line` up as news, briefly.
func toast(line: String) -> void:
	var text := line.strip_edges()
	if text.is_empty() or _yours.search(text) == null:
		return
	if text.length() > 150:
		text = text.substr(0, 147) + "…"
	var label := Label.new()
	label.text = text
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.custom_minimum_size = Vector2(minf(600.0, get_viewport_rect().size.x - 300.0 if _touch else 600.0), 0)
	label.add_theme_color_override("font_color", PARCHMENT)
	label.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.85))
	label.add_theme_constant_override("outline_size", 6)
	label.add_theme_font_size_override("font_size", 15)
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_toasts.add_child(label)
	while _toasts.get_child_count() > TOASTS:
		var oldest := _toasts.get_child(0)
		_toasts.remove_child(oldest)
		oldest.queue_free()
	var fade := label.create_tween()
	fade.tween_interval(TOAST_SECONDS)
	fade.tween_property(label, "modulate:a", 0.0, 1.0)
	fade.tween_callback(label.queue_free)


## A number floating up over you: red for harm, green for mending.
func _float_number(change: int) -> void:
	var label := Label.new()
	label.text = ("+%d" % change) if change > 0 else str(change)
	label.add_theme_font_size_override("font_size", 26)
	label.add_theme_color_override("font_color", Color("7bd88f") if change > 0 else Color("ff5a5a"))
	label.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.9))
	label.add_theme_constant_override("outline_size", 8)
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(label)
	var centre := get_viewport_rect().size / 2.0
	label.position = centre + Vector2(randf_range(-20, 20), -110)
	var rise := label.create_tween().set_parallel()
	rise.tween_property(label, "position:y", label.position.y - 60, 1.2)
	rise.tween_property(label, "modulate:a", 0.0, 1.2).set_delay(0.4)
	rise.chain().tween_callback(label.queue_free)


func _build_bars() -> void:
	var card := PanelContainer.new()
	card.position = Vector2(16, 14)
	card.add_theme_stylebox_override("panel", _glass())
	card.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(card)
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 5)
	card.add_child(column)
	_where = Label.new()
	_where.add_theme_color_override("font_color", GOLD)
	_where.add_theme_font_size_override("font_size", 15)
	column.add_child(_where)
	for bar in [["health", Color("d64545")], ["stamina", Color("e0b44c")], ["essence", Color("4f8fe0")], ["resolve", Color("e07b39")]]:
		var row := HBoxContainer.new()
		var name := Label.new()
		name.text = bar[0].capitalize()
		name.custom_minimum_size = Vector2(70, 0)
		name.add_theme_font_size_override("font_size", 12)
		name.add_theme_color_override("font_color", Color(PARCHMENT, 0.8))
		row.add_child(name)
		var meter := ProgressBar.new()
		meter.show_percentage = false
		meter.custom_minimum_size = Vector2(190, 12)
		meter.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		var fill := StyleBoxFlat.new()
		fill.bg_color = bar[1]
		fill.set_corner_radius_all(4)
		var trough := StyleBoxFlat.new()
		trough.bg_color = Color(1, 1, 1, 0.12)
		trough.set_corner_radius_all(4)
		meter.add_theme_stylebox_override("fill", fill)
		meter.add_theme_stylebox_override("background", trough)
		row.add_child(meter)
		column.add_child(row)
		_bars[bar[0]] = meter


func _set_bar(name: String, value: float, most: float) -> void:
	var meter: ProgressBar = _bars[name]
	meter.max_value = maxf(most, 1.0)
	meter.value = value
	meter.tooltip_text = "%s %d / %d" % [name.capitalize(), int(value), int(most)]


func _build_hotbar() -> void:
	var bar := HBoxContainer.new()
	_hotbar = bar
	bar.anchor_left = 0.5
	bar.anchor_right = 0.5
	bar.anchor_top = 1.0
	bar.anchor_bottom = 1.0
	bar.offset_left = -330
	bar.offset_right = 330
	bar.offset_top = -86
	bar.offset_bottom = -16
	bar.alignment = BoxContainer.ALIGNMENT_CENTER
	bar.add_theme_constant_override("separation", 8)
	bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(bar)
	for key in KEYS:
		var slot := PanelContainer.new()
		slot.custom_minimum_size = Vector2(118, 64)
		slot.add_theme_stylebox_override("panel", _glass())
		slot.mouse_filter = Control.MOUSE_FILTER_IGNORE
		var column := VBoxContainer.new()
		column.alignment = BoxContainer.ALIGNMENT_CENTER
		slot.add_child(column)
		var key_label := Label.new()
		key_label.text = key[0]
		key_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		key_label.add_theme_color_override("font_color", GOLD)
		key_label.add_theme_font_size_override("font_size", 12)
		column.add_child(key_label)
		var what := Label.new()
		what.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		what.add_theme_color_override("font_color", PARCHMENT)
		what.add_theme_font_size_override("font_size", 13)
		what.clip_text = true
		what.custom_minimum_size = Vector2(106, 0)
		column.add_child(what)
		bar.add_child(slot)
		_slots[key[1]] = [slot, what]
	_hint = Label.new()
	_hint.anchor_left = 0.5
	_hint.anchor_right = 0.5
	_hint.anchor_top = 1.0
	_hint.anchor_bottom = 1.0
	_hint.offset_left = -200
	_hint.offset_right = 200
	_hint.offset_top = -120
	_hint.offset_bottom = -94
	_hint.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_hint.add_theme_color_override("font_color", GOLD)
	_hint.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.9))
	_hint.add_theme_constant_override("outline_size", 6)
	_hint.add_theme_font_size_override("font_size", 16)
	_hint.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_hint)


func _slot(name: String, text: String, enabled: bool) -> void:
	var slot: Array = _slots[name]
	(slot[1] as Label).text = text
	(slot[0] as Control).modulate = Color.WHITE if enabled else Color(1, 1, 1, 0.4)


func _glass() -> StyleBoxFlat:
	var card := StyleBoxFlat.new()
	card.bg_color = Color(0.06, 0.06, 0.08, 0.72)
	card.border_color = Color(GOLD, 0.35)
	card.set_border_width_all(1)
	card.set_corner_radius_all(10)
	card.set_content_margin_all(10)
	return card
