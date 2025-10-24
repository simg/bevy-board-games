use bevy::prelude::*;
use crate::{AppState, Player};

/// Plugin for displaying the turn indicator UI
pub struct TurnIndicatorPlugin;

impl Plugin for TurnIndicatorPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(AppState::InGame), setup_turn_indicator)
            .add_systems(Update, update_turn_indicator.run_if(in_state(AppState::InGame)))
            .add_systems(OnExit(AppState::InGame), cleanup_turn_indicator);
    }
}

/// Resource to track the current player's turn
#[derive(Resource)]
pub struct CurrentTurn {
    pub player: Player,
}

impl Default for CurrentTurn {
    fn default() -> Self {
        Self {
            player: Player::One,
        }
    }
}

impl CurrentTurn {
    pub fn new(player: Player) -> Self {
        Self { player }
    }
}

/// Component marker for the turn indicator container
#[derive(Component)]
struct TurnIndicatorContainer;

/// Component marker for the turn indicator piece visual
#[derive(Component)]
struct TurnIndicatorPiece;

fn setup_turn_indicator(
    mut commands: Commands,
) {
    // Create a simple 2D UI element in the top-right corner
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    right: Val::Px(20.0),
                    top: Val::Px(20.0),
                    width: Val::Px(60.0),
                    height: Val::Px(60.0),
                    border: UiRect::all(Val::Px(3.0)),
                    ..default()
                },
                background_color: BackgroundColor(Color::srgb(0.8, 0.1, 0.1)), // Default to Player One (red)
                border_radius: BorderRadius::all(Val::Px(30.0)), // Make it circular
                border_color: BorderColor(Color::srgb(0.2, 0.2, 0.2)),
                ..default()
            },
            TurnIndicatorPiece,
            TurnIndicatorContainer,
        ));
}

fn update_turn_indicator(
    current_turn: Option<Res<CurrentTurn>>,
    mut piece_query: Query<&mut BackgroundColor, With<TurnIndicatorPiece>>,
) {
    let Some(current_turn) = current_turn else {
        return;
    };
    
    if !current_turn.is_changed() {
        return;
    }
    
    for mut background_color in piece_query.iter_mut() {
        background_color.0 = match current_turn.player {
            Player::One => Color::srgb(0.8, 0.1, 0.1),  // Red for Player One
            Player::Two => Color::srgb(0.1, 0.1, 0.1),  // Black for Player Two
        };
    }
}

fn cleanup_turn_indicator(
    mut commands: Commands,
    query: Query<Entity, With<TurnIndicatorContainer>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}
