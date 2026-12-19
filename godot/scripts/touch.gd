## Touch controls for a phone or tablet: a stick under the left thumb and
## buttons under the right, drawn over the world.
##
## The stick is wherever the left thumb lands in the lower left of the
## screen; dragging from there walks that way. The big button acts (hold it
## to keep at it), the small ones practise, eat, sleep and open the journal.
## Several fingers at once are fine: walk and strike together. A tap
## anywhere else still walks there, or strikes what was tapped.
extends Control

const GOLD := Color("e0b44c")
const PARCHMENT := Color("efe6d2")
## How far the knob goes from the stick's centre, in pixels.
const REACH := 70.0

## The way the stick points, its length 0 to 1.
var direction := Vector2.ZERO
## Whether the act button is held down.
var acting := false
## A button was tapped: "act", "practice", "eat", "rest" or "journal".
signal tapped(what: String)

var _stick_zone: Control
var _stick_finger := -1
var _stick_centre := Vector2.ZERO
var _knob := Vector2.ZERO
## The buttons: name, label, centre (from the lower right corner), radius.
var _buttons := [
	["act", "Act", Vector2(-95, -115), 60.0],
	["practice", "Q", Vector2(-205, -55), 34.0],
	["eat", "Eat", Vector2(-215, -165), 34.0],
	["rest", "Zz", Vector2(-120, -235), 34.0],
	["journal", "Menu", Vector2(-40, -300), 28.0],
]
var _fingers := {}
var _act_label := "Act"


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	# The stick's zone and the buttons swallow the pointer a touch makes, so
	# the world under them doesn't take a thumb on the stick for a walk.
	_stick_zone = Control.new()
	_stick_zone.mouse_filter = Control.MOUSE_FILTER_STOP
	_stick_zone.anchor_top = 0.45
	_stick_zone.anchor_bottom = 1.0
	_stick_zone.anchor_right = 0.45
	add_child(_stick_zone)
	for button in _buttons:
		var blocker := Control.new()
		blocker.mouse_filter = Control.MOUSE_FILTER_STOP
		blocker.anchor_left = 1.0
		blocker.anchor_right = 1.0
		blocker.anchor_top = 1.0
		blocker.anchor_bottom = 1.0
		var r: float = button[3]
		blocker.offset_left = button[2].x - r
		blocker.offset_right = button[2].x + r
		blocker.offset_top = button[2].y - r
		blocker.offset_bottom = button[2].y + r
		add_child(blocker)


## What the act button says, from what Space would do here.
func set_act_label(text: String) -> void:
	_act_label = "Act" if text.is_empty() else text.get_slice(" ", 0)
	queue_redraw()


func _input(event: InputEvent) -> void:
	if not visible:
		return
	if event is InputEventScreenTouch:
		if event.pressed:
			var button := _button_at(event.position)
			if not button.is_empty():
				_fingers[event.index] = button
				if button == "act":
					acting = true
				tapped.emit(button)
				get_viewport().set_input_as_handled()
			elif _stick_zone.get_global_rect().has_point(event.position) and _stick_finger < 0:
				_stick_finger = event.index
				_stick_centre = event.position
				_knob = Vector2.ZERO
				get_viewport().set_input_as_handled()
		else:
			if event.index == _stick_finger:
				_stick_finger = -1
				direction = Vector2.ZERO
				_knob = Vector2.ZERO
			if _fingers.get(event.index, "") == "act":
				acting = false
			_fingers.erase(event.index)
		queue_redraw()
	elif event is InputEventScreenDrag and event.index == _stick_finger:
		_knob = (event.position - _stick_centre).limit_length(REACH)
		direction = _knob / REACH if _knob.length() > REACH * 0.18 else Vector2.ZERO
		get_viewport().set_input_as_handled()
		queue_redraw()


func _button_at(point: Vector2) -> String:
	for button in _buttons:
		if point.distance_to(size + button[2]) <= button[3] * 1.15:
			return button[0]
	return ""


func _draw() -> void:
	# The stick: where the thumb landed, or a resting place to show it is there.
	var centre := _stick_centre if _stick_finger >= 0 else Vector2(120, size.y - 130)
	draw_circle(centre, REACH, Color(0, 0, 0, 0.28))
	draw_arc(centre, REACH, 0, TAU, 48, Color(GOLD, 0.5), 2.0, true)
	draw_circle(centre + _knob, 30, Color(PARCHMENT, 0.55 if _stick_finger >= 0 else 0.3))
	var font := ThemeDB.fallback_font
	for button in _buttons:
		var at: Vector2 = size + button[2]
		var r: float = button[3]
		var held: bool = _fingers.values().has(button[0])
		draw_circle(at, r, Color(GOLD, 0.55) if held else Color(0.06, 0.06, 0.08, 0.6))
		draw_arc(at, r, 0, TAU, 40, Color(GOLD, 0.8), 2.0, true)
		var text: String = _act_label if button[0] == "act" else button[1]
		var font_size := 20 if button[0] == "act" else 16
		var width := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x
		draw_string(font, at + Vector2(-width / 2.0, font_size * 0.35), text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, PARCHMENT)
