pub mod game;
pub mod plugin;
pub mod pieces;
pub mod moves;
pub mod render;
pub mod ai;
pub mod ai_system;
pub mod move_history;
pub mod piece_meshes;
pub mod model_loader;

pub use game::{ChessGame, ChessState};
pub use pieces::{Piece, PieceType};
pub use plugin::ChessPlugin;
pub use render::ChessRenderPlugin;
pub use ai::{ChessAI, Difficulty};
pub use ai_system::{AIPlayer, AIPlugin, create_ai_opponent, toggle_ai, set_ai_difficulty};
pub use model_loader::{AvailableChessSets, ChessSetConfig, ChessSetSceneNames, ChessPieceFileNames};
