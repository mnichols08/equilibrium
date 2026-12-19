//! Equilibrium for the browser.
//!
//! The same rules as the terminal game, compiled to WebAssembly. JavaScript
//! holds a [`Shore`], sends it the lines a player would type, and draws
//! the [`Scene`] it gives back. All the game logic stays in Rust.
//!
//! ```js
//! const shore = new Shore(1, 3);                    // seed, bots for company
//! const lines = JSON.parse(shore.input("north"));   // what happened
//! const scene = JSON.parse(shore.scene());          // what to draw
//! ```

use eq_clock::Duration;
use eq_game::choices::choices;
use eq_game::Solo;
use wasm_bindgen::prelude::*;

pub use eq_scene::Scene;

/// One player's game, driven from JavaScript.
#[wasm_bindgen]
pub struct Shore {
    solo: Solo,
}

#[wasm_bindgen]
impl Shore {
    /// Starts a game with `bots` bots sharing the shoreline. The same
    /// seed and number of bots always play out the same way.
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u32, bots: u32) -> Self {
        Self { solo: Solo::with_company(u64::from(seed), bots as usize) }
    }

    /// Starts a world of four founded lands with the player, called
    /// `name`, as the first founder: the full game, as the Godot client
    /// plays it.
    pub fn founded(seed: u32, name: &str) -> Self {
        Self { solo: Solo::founded(u64::from(seed), name) }
    }

    /// The game as it stands, as JSON, to keep until the next visit.
    pub fn save(&self) -> String {
        serde_json::to_string(&self.solo.saved()).expect("a world is plain data")
    }

    /// Picks up a game kept by [`Shore::save`], or gives back nothing if
    /// it isn't one, or was saved by a game too different from this one.
    pub fn resume(json: &str) -> Option<Self> {
        let saved = serde_json::from_str(json).ok()?;
        Solo::from_saved(saved).map(|solo| Self { solo })
    }

    /// Lets `seconds` of world time pass with the player idle, and returns
    /// what they would notice, as a JSON array of strings.
    pub fn pass(&mut self, seconds: u32) -> String {
        let lines = self.solo.pass(Duration::ticks(u64::from(seconds)));
        serde_json::to_string(&lines).expect("lines of text are plain data")
    }

    /// Everything the player could do now, as JSON: an array of
    /// `{label, line, ask, group}`.
    pub fn choices(&self) -> String {
        serde_json::to_string(&choices(self.solo.game(), Solo::YOU, self.solo.now())).expect("choices are plain data")
    }

    /// The world's tick: seconds since it began.
    pub fn now(&self) -> f64 {
        // A world would have to run for longer than the age of the universe
        // to lose a second to the cast.
        self.solo.now().get() as f64
    }

    /// Handles one line of input, exactly as the terminal would, and
    /// returns what to show the player as a JSON array of strings.
    pub fn input(&mut self, line: &str) -> String {
        let lines = self.solo.handle(line).lines;
        serde_json::to_string(&lines).expect("lines of text are plain data")
    }

    /// The opening description, as plain text.
    pub fn look(&self) -> String {
        self.solo.look()
    }

    /// What to draw, as JSON. See [`Scene`] for the fields.
    pub fn scene(&self) -> String {
        Scene::of(self.solo.game(), Solo::YOU, self.solo.now()).map_or_else(|| "null".into(), |scene| scene.to_json())
    }

    /// Whether replaying every command so far rebuilds this exact world.
    pub fn replays_identically(&self) -> bool {
        self.solo.replays_identically()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn company_shows_up_in_the_scene() {
        let mut shore = Shore::new(1, 3);
        let scene: serde_json::Value = serde_json::from_str(&shore.scene()).unwrap();
        assert_eq!(scene["company"].as_array().unwrap().len(), 3);
        assert_eq!(scene["company"][0]["name"], "Ash");
        assert_eq!(scene["company"][0]["can_attack"], false, "nobody can be attacked at camp");
        assert_eq!(scene["you"]["health"], 100);

        shore.input("wait 10m");
        let scene: serde_json::Value = serde_json::from_str(&shore.scene()).unwrap();
        let elsewhere = scene["places"].as_array().unwrap().iter().filter(|place| place["here"] == false);
        let wandered: usize = elsewhere.map(|place| place["people"].as_array().unwrap().len()).sum();
        assert!(wandered > 0, "someone should have walked off");
        assert!(shore.replays_identically());
    }

    #[test]
    fn a_saved_shore_loads_where_it_was_left() {
        let mut shore = Shore::founded(3, "Wren");
        shore.pass(600);
        let loaded = Shore::resume(&shore.save()).expect("a save loads");
        assert_eq!(loaded.now(), shore.now());
        assert_eq!(loaded.scene(), shore.scene());
        assert!(Shore::resume("not a save").is_none());
        assert!(Shore::resume("{}").is_none());
    }

    #[test]
    fn input_returns_what_happened_as_json_lines() {
        let mut shore = Shore::new(1, 0);
        let lines: Vec<String> = serde_json::from_str(&shore.input("north")).unwrap();
        assert_eq!(lines[0], "You make your way to Ore Ledge.");
        let nothing: Vec<String> = serde_json::from_str(&shore.input("")).unwrap();
        assert!(nothing.is_empty());
    }

    #[test]
    fn the_scene_follows_the_input() {
        let mut shore = Shore::new(1, 0);
        shore.input("east");
        let scene: serde_json::Value = serde_json::from_str(&shore.scene()).unwrap();
        assert_eq!(scene["you"]["place_name"], "Shingle Beach");
        assert_eq!(scene["clock"], "0:00:30");
        assert!(shore.look().starts_with("Shingle Beach"));
        assert!(shore.replays_identically());
    }
}
