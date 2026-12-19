//! Equilibrium for Godot.
//!
//! The same rules as the terminal and the browser, loaded into Godot as a
//! GDExtension. A Godot script holds an [`EquilibriumGame`], sends it the
//! lines a player would type, lets time pass as frames go by, and draws the
//! scene it gives back. All the game logic stays in Rust; Godot only draws
//! and listens.
//!
//! ```gdscript
//! var game := EquilibriumGame.create(1, 3)   # seed, bots for company
//! var lines := game.input("north")           # what happened
//! var scene: Dictionary = JSON.parse_string(game.scene())
//! var choices: Array = JSON.parse_string(game.choices())   # what you could do
//! ```
//!
//! `EquilibriumGame.founded(seed, name)` plays the full game instead: four
//! founded lands, yours the first, with bot founders, friends and strangers.

use eq_clock::Duration;
use eq_game::choices::choices;
use eq_game::Solo;
use eq_scene::Scene;
use godot::prelude::*;

/// Hands the extension to Godot.
struct Equilibrium;

// The one `unsafe` in the crate: Godot's required entry point.
#[gdextension]
unsafe impl ExtensionLibrary for Equilibrium {}

/// One player's game, driven from a Godot script.
#[derive(GodotClass)]
#[class(base = RefCounted)]
pub struct EquilibriumGame {
    solo: Solo,
}

#[godot_api]
impl IRefCounted for EquilibriumGame {
    /// `EquilibriumGame.new()`: the shoreline with three bots, seed 1.
    fn init(_base: Base<RefCounted>) -> Self {
        Self::playing(Solo::with_company(1, 3))
    }
}

#[godot_api]
impl EquilibriumGame {
    /// Starts a game with `bots` bots sharing the shoreline. The same seed
    /// and number of bots always play out the same way.
    #[func]
    fn create(seed: i64, bots: i64) -> Gd<Self> {
        Gd::from_object(Self::playing(Solo::with_company(seed.unsigned_abs(), usize::try_from(bots).unwrap_or(0))))
    }

    /// Starts a world of four founded lands with the player, called `name`,
    /// as the first founder. Every rule of the full game is in play.
    #[func]
    fn founded(seed: i64, name: GString) -> Gd<Self> {
        Gd::from_object(Self::playing(Solo::founded(seed.unsigned_abs(), &name.to_string())))
    }

    /// Everything the player could do now, as JSON: an array of
    /// `{label, line, ask, group}`. Send `line` with [`input`](Self::input);
    /// when `ask` is set, ask the player that and let them edit `line` first.
    #[func]
    fn choices(&self) -> GString {
        GString::from(&self.choices_json())
    }

    /// Handles one line of input, exactly as the terminal would, and returns
    /// what to show the player.
    #[func]
    fn input(&mut self, line: GString) -> PackedStringArray {
        lines(self.solo.handle(&line.to_string()).lines)
    }

    /// Lets `seconds` of world time pass with the player idle, and returns
    /// what they would notice. Call it as real time goes by.
    #[func]
    fn pass(&mut self, seconds: i64) -> PackedStringArray {
        lines(self.solo.pass(Duration::ticks(seconds.unsigned_abs())))
    }

    /// Where the player is, as plain text.
    #[func]
    fn look(&self) -> GString {
        GString::from(&self.solo.look())
    }

    /// What to draw, as JSON: the same scene the browser draws. Empty if the
    /// player has no character.
    #[func]
    fn scene(&self) -> GString {
        GString::from(&self.scene_json())
    }

    /// The world's tick: seconds since it began.
    #[func]
    fn now(&self) -> i64 {
        i64::try_from(self.solo.now().get()).unwrap_or(i64::MAX)
    }

    /// Whether replaying every command so far rebuilds this exact world.
    #[func]
    fn replays_identically(&self) -> bool {
        self.solo.replays_identically()
    }

    /// The game as it stands, as JSON, to keep until next time.
    #[func]
    fn save(&self) -> GString {
        GString::from(&serde_json::to_string(&self.solo.saved()).expect("a world is plain data"))
    }

    /// Picks up a game kept by `save`, or null if `json` isn't one, or was
    /// saved by a game too different from this one.
    #[func]
    fn resume(json: GString) -> Option<Gd<Self>> {
        let saved = serde_json::from_str(&json.to_string()).ok()?;
        Solo::from_saved(saved).map(|solo| Gd::from_object(Self::playing(solo)))
    }
}

impl EquilibriumGame {
    const fn playing(solo: Solo) -> Self {
        Self { solo }
    }

    fn choices_json(&self) -> String {
        serde_json::to_string(&choices(self.solo.game(), Solo::YOU, self.solo.now())).expect("choices are plain data")
    }

    /// The scene as JSON, or nothing.
    fn scene_json(&self) -> String {
        Scene::of(self.solo.game(), Solo::YOU, self.solo.now()).map(|scene| scene.to_json()).unwrap_or_default()
    }
}

fn lines(lines: Vec<String>) -> PackedStringArray {
    lines.iter().map(GString::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_in_a_founded_world_are_quick_enough_to_ask_every_second() {
        let mut solo = Solo::founded(7, "Wren");
        solo.handle("wait 6h");
        let started = std::time::Instant::now();
        let offered = choices(solo.game(), Solo::YOU, solo.now());
        let took = started.elapsed();
        eprintln!("{} choices in {took:?}", offered.len());
        assert!(took.as_millis() < 250, "{took:?}");
    }
}
