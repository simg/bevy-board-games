use bevy::prelude::*;
use board_games_core::*;
use crate::{ChessGame, ChessState};
use crate::pieces::PieceType;

/// Plugin for the Chess game
/// 
/// # AI Support
/// 
/// To enable AI opponent, add the AIPlugin to your app:
/// 
/// ```rust,ignore
/// use chess::{ChessPlugin, AIPlugin, Difficulty};
/// use board_games_core::Player;
/// 
/// app
///     .add_plugins(ChessPlugin)
///     .add_plugins(AIPlugin {
///         player: Player::One,        // AI plays as black
///         difficulty: Difficulty::Medium,
///         delay_seconds: 0.8,
///     });
/// ```
/// 
/// Or use the helper function:
/// 
/// ```rust,ignore
/// use chess::{ChessPlugin, create_ai_opponent, Difficulty};
/// use board_games_core::Player;
/// 
/// app
///     .add_plugins(ChessPlugin)
///     .add_plugins(create_ai_opponent(Player::One, Difficulty::Hard));
/// ```
pub struct ChessPlugin;

impl Plugin for ChessPlugin {
    fn build(&self, app: &mut App) {
        app
            .insert_resource(ChessGameResource::default())
            .init_resource::<crate::move_history::MoveHistory>()
            .add_systems(OnEnter(AppState::InGame), (
                setup_chess_game,
                crate::move_history::setup_move_history_ui,
            ).run_if(is_chess_game))
            .add_systems(Update, (
                handle_board_clicks,
                render_pieces_system,
                update_current_turn,
                // AI systems (will be no-op if AIPlayer resource doesn't exist)
                crate::ai_system::ai_think_system,
                crate::ai_system::ai_execute_move_system,
                // Move history systems
                crate::move_history::record_move_system,
                crate::move_history::update_move_history_display,
                crate::move_history::reset_move_history_on_game_restart,
                crate::move_history::detect_move_hover,
                crate::move_history::render_move_arrows,
                crate::move_history::style_move_hover,
            ).run_if(in_state(AppState::InGame).and_then(is_chess_game)))
            .add_systems(OnExit(AppState::InGame), (
                cleanup_chess_game,
                crate::move_history::cleanup_move_history_ui,
            ).run_if(is_chess_game));
    }
}

/// Condition to check if chess is the currently selected game
fn is_chess_game(current_game: Res<CurrentGame>) -> bool {
    current_game.name.as_deref() == Some("chess")
}

#[derive(Resource)]
pub struct ChessGameResource {
    pub game: ChessGame,
    pub state: ChessState,
}

impl Default for ChessGameResource {
    fn default() -> Self {
        let game = ChessGame::new();
        let state = game.new_game();
        Self {
            game,
            state,
        }
    }
}

#[derive(Component)]
struct ChessBoard;

#[derive(Component)]
pub struct ChessPieceEntity {
    pub position: Coordinate,
}

/// System to handle board clicks and update selection state
fn handle_board_clicks(
    mut click_events: EventReader<BoardClicked>,
    mut selection_state: ResMut<SelectionState>,
    mut game_res: ResMut<ChessGameResource>,
    mut move_completed_events: EventWriter<MoveCompleted>,
) {
    for click_event in click_events.read() {
        let clicked_pos = click_event.position;
        info!("Processing chess click at: {:?}", clicked_pos);
        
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
                    let ChessGameResource { game, state } = &mut *game_res;
                    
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
    game_res: &ChessGameResource,
) {
    info!("Attempting to select chess piece at {:?}", position);
    
    if let Some(piece) = game_res.state.get_piece(position) {
        info!("Found piece: player={:?}, type={:?}, current_player={:?}", 
              piece.player, piece.piece_type, game_res.state.current_player);
        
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

fn setup_chess_game(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    game_res: Res<ChessGameResource>,
    mut player_colors: ResMut<PlayerColors>,
) {
    info!("Setting up chess game...");
    
    // Set chess-specific colors for the turn indicator
    player_colors.player_one = Color::srgb(0.15, 0.15, 0.15);  // Black
    player_colors.player_two = Color::srgb(0.95, 0.95, 0.9);   // White
    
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
        base_color: Color::srgb(0.9, 0.9, 0.85),
        ..default()
    });
    
    let dark_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.3, 0.5, 0.3),
        ..default()
    });
    
    let square_mesh = meshes.add(Cuboid::new(1.0, 0.1, 1.0));
    
    info!("Creating chess board squares...");
    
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
                ChessBoard,
            ));
        }
    }
    
    info!("Chess game setup complete");
}

fn render_pieces_system(
    mut commands: Commands,
    game_res: Res<ChessGameResource>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    existing_pieces: Query<(Entity, &ChessPieceEntity)>,
) {
    // Only update when state changes
    if !game_res.is_changed() {
        return;
    }
    
    // Despawn all existing pieces
    for (entity, _) in existing_pieces.iter() {
        commands.entity(entity).despawn_recursive();
    }
    
    // Create materials
    let white_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.95, 0.9),
        metallic: 0.2,
        perceptual_roughness: 0.4,
        ..default()
    });
    
    let black_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.15, 0.15, 0.15),
        metallic: 0.2,
        perceptual_roughness: 0.4,
        ..default()
    });
    
    // Spawn pieces based on current state
    for row in 0..8 {
        for col in 0..8 {
            let coord = Coordinate::new(row, col);
            if let Some(piece) = game_res.state.get_piece(coord) {
                let material = if piece.player == Player::Two {
                    white_material.clone()
                } else {
                    black_material.clone()
                };
                
                let mesh = create_chess_piece_mesh(&mut meshes, piece.piece_type);
                
                let x = col as f32 + 0.5;
                let z = row as f32 + 0.5;
                let y = 0.3; // Height above board
                
                commands.spawn((
                    PbrBundle {
                        mesh,
                        material,
                        transform: Transform::from_xyz(x, y, z),
                        ..default()
                    },
                    ChessPieceEntity { position: coord },
                ));
            }
        }
    }
}

/// Create a mesh for a chess piece based on its type
fn create_chess_piece_mesh(meshes: &mut ResMut<Assets<Mesh>>, piece_type: PieceType) -> Handle<Mesh> {
    match piece_type {
        PieceType::Pawn => meshes.add(Sphere::new(0.25).mesh().uv(8, 8)),
        PieceType::Knight => meshes.add(Cuboid::new(0.4, 0.6, 0.3)),
        PieceType::Bishop => meshes.add(Cone {
            radius: 0.3,
            height: 0.6,
        }),
        PieceType::Rook => meshes.add(Cuboid::new(0.4, 0.5, 0.4)),
        PieceType::Queen => meshes.add(Cone {
            radius: 0.35,
            height: 0.7,
        }),
        PieceType::King => meshes.add(Cylinder::new(0.3, 0.7)),
    }
}

fn update_current_turn(
    game_res: Res<ChessGameResource>,
    mut current_turn: ResMut<CurrentTurn>,
) {
    if game_res.is_changed() {
        current_turn.player = game_res.state.current_player;
    }
}

fn cleanup_chess_game(
    mut commands: Commands,
    board_query: Query<Entity, With<ChessBoard>>,
    piece_query: Query<Entity, With<ChessPieceEntity>>,
    camera_query: Query<Entity, With<GameCamera>>,
    light_query: Query<Entity, With<PointLight>>,
) {
    info!("Cleaning up chess game...");
    
    // Despawn board
    for entity in board_query.iter() {
        commands.entity(entity).despawn_recursive();
    }
    
    // Despawn pieces
    for entity in piece_query.iter() {
        commands.entity(entity).despawn_recursive();
    }
    
    // Despawn camera
    for entity in camera_query.iter() {
        commands.entity(entity).despawn_recursive();
    }
    
    // Despawn lights
    for entity in light_query.iter() {
        commands.entity(entity).despawn_recursive();
    }
    
    info!("Chess game cleanup complete");
}
