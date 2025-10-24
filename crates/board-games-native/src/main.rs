use bevy::prelude::*;
use board_games_core::*;
use draughts::{DraughtsPlugin, AIPlugin, Difficulty};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Board Games".to_string(),
                resolution: (1280.0, 720.0).into(),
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
        .add_plugins(DraughtsPlugin)
        .add_plugins(AIPlugin {
            player: Player::Two,
            difficulty: Difficulty::Medium,
            delay_seconds: 0.8,
        })
        .add_systems(Startup, start_game)
        .run();
}

fn start_game(mut next_state: ResMut<NextState<AppState>>) {
    // Immediately transition to InGame state for testing
    next_state.set(AppState::InGame);
    info!("Starting game - transitioning to InGame state");
}