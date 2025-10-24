use bevy::prelude::*;
use board_games_core::*;
use draughts::{DraughtsPlugin, create_ai_opponent as create_draughts_ai, Difficulty as DraughtsDifficulty};
use chess::{ChessPlugin, create_ai_opponent as create_chess_ai, Difficulty as ChessDifficulty};

fn main() {
    // Try to use PulseAudio/PipeWire for better compatibility
    std::env::set_var("SDL_AUDIODRIVER", "pulse");
    
    // Get the workspace root directory
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = std::path::Path::new(manifest_dir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Failed to find workspace root");
    let asset_path = workspace_root.join("assets");
    
    App::new()
        .add_plugins(DefaultPlugins
            .set(AssetPlugin {
                file_path: asset_path.to_string_lossy().to_string(),
                ..default()
            })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Board Games".to_string(),
                    resolution: (1280.0, 720.0).into(),
                    ..default()
                }),
                ..default()
            })
        )
        .init_state::<AppState>()
        .init_state::<GameplayState>()
        .init_resource::<CurrentGame>()
        .init_resource::<GameHistory>()
        .init_resource::<BoardConfig>()
        .add_event::<MoveAttempted>()
        .add_event::<MoveCompleted>()
        .add_event::<GameEnded>()
        .add_event::<PieceSelected>()
        .add_event::<PieceDeselected>()
        .add_event::<ShowValidMoves>()
        .add_event::<ClearHighlights>()
        .add_event::<UndoRequested>()
        .add_event::<RedoRequested>()
        .add_event::<GameReset>()
        .add_plugins(UIPlugin)
        .add_plugins(CameraControlPlugin)
        .add_plugins(InputPlugin)
        .add_plugins(SelectionVisualPlugin)
        .add_plugins(TurnIndicatorPlugin)
        .add_plugins(DraughtsPlugin)
        .add_plugins(ChessPlugin)
        // Enable Chess AI playing as Player One (Black) on Medium difficulty
        .add_plugins(create_chess_ai(Player::One, ChessDifficulty::Medium))
        // Enable Draughts AI playing as Player Two (Black) on Medium difficulty
        .add_plugins(create_draughts_ai(Player::Two, DraughtsDifficulty::Medium))
        .run();
}