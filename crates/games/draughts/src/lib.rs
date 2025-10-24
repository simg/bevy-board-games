pub mod game;
pub mod plugin;
pub mod pieces;
pub mod moves;
pub mod render;
pub mod ai;
pub mod ai_system;
pub mod win_detection;
pub mod move_history;

pub use game::{DraughtsGame, DraughtsState, Piece};
pub use plugin::DraughtsPlugin;
pub use render::DraughtsRenderPlugin;
pub use ai::{DraughtsAI, Difficulty};
pub use ai_system::{AIPlayer, AIPlugin, create_ai_opponent, toggle_ai, set_ai_difficulty};