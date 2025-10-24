use bevy::prelude::*;
use board_games_core::*;
use draughts::{DraughtsPlugin, create_ai_opponent as create_draughts_ai, Difficulty as DraughtsDifficulty};
use chess::{ChessPlugin, create_ai_opponent as create_chess_ai, Difficulty as ChessDifficulty};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn run() {
    // Enable panic hook for better error messages in browser console
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
    
    // Setup wee_alloc for smaller WASM binary size
    #[cfg(feature = "wee_alloc")]
    #[global_allocator]
    static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;
    
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Board Games".to_string(),
                canvas: Some("#bevy-canvas".to_string()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: true,
                ..default()
            }),
            ..default()
        }))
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