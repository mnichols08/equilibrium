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
//! ```

use eq_clock::Duration;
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
}

impl EquilibriumGame {
    const fn playing(solo: Solo) -> Self {
        Self { solo }
    }

    /// The scene as JSON, or nothing.
    fn scene_json(&self) -> String {
        Scene::of(self.solo.game(), Solo::YOU, self.solo.now()).map(|scene| scene.to_json()).unwrap_or_default()
    }
}

fn lines(lines: Vec<String>) -> PackedStringArray {
    lines.iter().map(GString::from).collect()
}
