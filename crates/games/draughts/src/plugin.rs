use bevy::prelude::*;
use board_games_core::*;
use crate::{DraughtsGame, DraughtsState};
use crate::win_detection::{
    GameEndedState, check_win_condition_system, show_win_notification, handle_win_notification_buttons
};
use crate::move_history::{
    MoveHistory, setup_move_history_ui, record_move_system, 
    update_move_history_display, cleanup_move_history_ui, reset_move_history_on_game_restart
};

/// Plugin for the Draughts game
pub struct DraughtsPlugin;

impl Plugin for DraughtsPlugin {
    fn build(&self, app: &mut App) {
        app
            .insert_resource(DraughtsGameResource::default())
            .init_resource::<MoveHistory>()
            .init_resource::<GameEndedState>()
            .add_plugins((
                InputPlugin,
                SelectionVisualPlugin,
                TurnIndicatorPlugin,
            ))
            .add_systems(OnEnter(AppState::InGame), (setup_draughts_game, setup_move_history_ui))
            .add_systems(Update, (
                handle_board_clicks,
                render_pieces_system,
                update_current_turn,
                check_win_condition_system,
                show_win_notification,
                handle_win_notification_buttons,
                record_move_system,
                update_move_history_display,
                reset_move_history_on_game_restart,
            ).run_if(in_state(AppState::InGame)))
            .add_systems(OnExit(AppState::InGame), (cleanup_draughts_game, cleanup_move_history_ui));
    }
}

#[derive(Resource)]
pub struct DraughtsGameResource {
    pub game: DraughtsGame,
    pub state: DraughtsState,
}

impl Default for DraughtsGameResource {
    fn default() -> Self {
        let game = DraughtsGame::new();
        let state = game.new_game();
        Self {
            game,
            state,
        }
    }
}

#[derive(Component)]
struct DraughtsBoard;

#[derive(Component)]
pub struct DraughtsPieceEntity {
    pub position: Coordinate,
}

/// System to handle board clicks and update selection state
fn handle_board_clicks(
    mut click_events: EventReader<BoardClicked>,
    mut selection_state: ResMut<SelectionState>,
    mut game_res: ResMut<DraughtsGameResource>,
    mut move_completed_events: EventWriter<MoveCompleted>,
    _piece_query: Query<(Entity, &DraughtsPieceEntity)>,
) {
    for click_event in click_events.read() {
        let clicked_pos = click_event.position;
        info!("Processing click at: {:?}", clicked_pos);
        
        // If a piece is already selected, try to move it
        if let Some(selected_pos) = selection_state.selected_position {
            // Check if clicked position is a valid move
            if selection_state.is_valid_move(clicked_pos) {
                // Find the move in the game's valid moves
                let all_moves = game_res.game.valid_moves(&game_res.state);
                if let Some(valid_move) = all_moves.iter()
                    .find(|m| m.from == selected_pos && m.to == clicked_pos) 
                {
                    let move_clone = valid_move.clone();
                    let previous_player = game_res.state.current_player;
                    
                    // Split the borrow - access game and state separately
                    let DraughtsGameResource { game, state } = &mut *game_res;
                    
                    // Execute the move
                    if game.make_move(state, &move_clone).is_ok() {
                        info!("Move executed: {:?} -> {:?}", selected_pos, clicked_pos);
                        
                        move_completed_events.send(MoveCompleted {
                            player: previous_player,
                            mv: move_clone,
                        });
                        
                        // Clear selection
                        selection_state.clear();
                    }
                }
            } else {
                // Clicked elsewhere, try to select a new piece
                attempt_piece_selection(clicked_pos, &mut selection_state, &game_res);
            }
        } else {
            // No piece selected, try to select one
            attempt_piece_selection(clicked_pos, &mut selection_state, &game_res);
        }
    }
}

/// Helper function to attempt selecting a piece
fn attempt_piece_selection(
    position: Coordinate,
    selection_state: &mut SelectionState,
    game_res: &DraughtsGameResource,
) {
    info!("Attempting to select piece at {:?}", position);
    
    if let Some(piece) = game_res.state.get_piece(position) {
        info!("Found piece: player={:?}, current_player={:?}", piece.player, game_res.state.current_player);
        
        if piece.player == game_res.state.current_player {
            // Get valid moves for this piece
            let all_moves = game_res.game.valid_moves(&game_res.state);
            info!("Total valid moves in game: {}", all_moves.len());
            
            let valid_moves: Vec<Coordinate> = all_moves
                .into_iter()
                .filter(|m| m.from == position)
                .map(|m| m.to)
                .collect();
            
            info!("Valid moves for this piece: {}", valid_moves.len());
            
            if !valid_moves.is_empty() {
                selection_state.select(position, valid_moves);
                info!("Piece selected at {:?} with {} valid moves", position, selection_state.valid_moves.len());
            } else {
                info!("No valid moves for piece at {:?}", position);
            }
        } else {
            info!("Not current player's piece");
        }
    } else {
        info!("No piece at {:?}", position);
    }
}

fn setup_draughts_game(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    game_res: Res<DraughtsGameResource>,
) {
    info!("Setting up draughts game...");
    
    // Initialize the current turn resource
    commands.insert_resource(CurrentTurn::new(game_res.state.current_player));
    
    // Setup 3D camera with GameCamera component for camera controls
    let game_camera = GameCamera::default();
    let mut transform = Transform::default();
    game_camera.apply_to_transform(&mut transform);
    
    commands.spawn((
        Camera3dBundle {
            transform,
            ..default()
        },
        game_camera,
    ));
    
    info!("Camera spawned with GameCamera component");
    
    // Add light
    commands.spawn(PointLightBundle {
        point_light: PointLight {
            intensity: 2000000.0,
            shadows_enabled: true,
            ..default()
        },
        transform: Transform::from_xyz(4.0, 10.0, 4.0),
        ..default()
    });
    
    // Create board squares
    let light_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.8, 0.7),
        ..default()
    });
    
    let dark_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.4, 0.3, 0.2),
        ..default()
    });
    
    let square_mesh = meshes.add(Cuboid::new(1.0, 0.1, 1.0));
    
    info!("Creating board squares...");
    
    for row in 0..8 {
        for col in 0..8 {
            let is_light = (row + col) % 2 == 0;
            let material = if is_light {
                light_material.clone()
            } else {
                dark_material.clone()
            };
            
            commands.spawn((
                PbrBundle {
                    mesh: square_mesh.clone(),
                    material,
                    transform: Transform::from_xyz(col as f32 + 0.5, 0.0, row as f32 + 0.5),
                    ..default()
                },
                BoardSquare {
                    position: Coordinate::new(row, col),
                    is_light,
                },
                DraughtsBoard,
            ));
        }
    }
    
    info!("Draughts game setup complete");
}

fn render_pieces_system(
    mut commands: Commands,
    game_res: Res<DraughtsGameResource>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    existing_pieces: Query<(Entity, &DraughtsPieceEntity)>,
) {
    // Only update when state changes
    if !game_res.is_changed() {
        return;
    }
    
    // Despawn all existing pieces
    for (entity, _) in existing_pieces.iter() {
        commands.entity(entity).despawn();
    }
    
    // Create materials
    let player_one_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.8, 0.1, 0.1),
        metallic: 0.3,
        perceptual_roughness: 0.5,
        ..default()
    });
    
    let player_two_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.1, 0.1, 0.1),
        metallic: 0.3,
        perceptual_roughness: 0.5,
        ..default()
    });
    
    let piece_mesh = meshes.add(Cylinder::new(0.4, 0.15));
    let king_mesh = meshes.add(Cylinder::new(0.4, 0.3));
    
    // Spawn pieces based on current state
    for row in 0..8 {
        for col in 0..8 {
            let coord = Coordinate::new(row, col);
            if let Some(piece) = game_res.state.get_piece(coord) {
                let material = if piece.player == Player::One {
                    player_one_material.clone()
                } else {
                    player_two_material.clone()
                };
                
                let mesh = if piece.is_king {
                    king_mesh.clone()
                } else {
                    piece_mesh.clone()
                };
                
                commands.spawn((
                    PbrBundle {
                        mesh,
                        material,
                        transform: Transform::from_xyz(col as f32 + 0.5, 0.3, row as f32 + 0.5),
                        ..default()
                    },
                    DraughtsPieceEntity { position: coord },
                    Selectable { position: coord },
                ));
            }
        }
    }
}

/// System to update the CurrentTurn resource when the game state changes
fn update_current_turn(
    game_res: Res<DraughtsGameResource>,
    current_turn: Option<ResMut<CurrentTurn>>,
    mut commands: Commands,
) {
    if let Some(mut current_turn) = current_turn {
        if game_res.is_changed() {
            current_turn.player = game_res.state.current_player;
        }
    } else if game_res.is_changed() {
        // Initialize if it doesn't exist yet
        commands.insert_resource(CurrentTurn::new(game_res.state.current_player));
    }
}

fn cleanup_draughts_game(
    mut commands: Commands,
    board_query: Query<Entity, With<DraughtsBoard>>,
    pieces_query: Query<Entity, With<DraughtsPieceEntity>>,
    camera_query: Query<Entity, With<GameCamera>>,
) {
    for entity in board_query.iter() {
        commands.entity(entity).despawn();
    }
    
    for entity in pieces_query.iter() {
        commands.entity(entity).despawn();
    }
    
    // Clean up the game camera
    for entity in camera_query.iter() {
        commands.entity(entity).despawn();
    }
}