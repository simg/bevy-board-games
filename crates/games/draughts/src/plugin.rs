use bevy::prelude::*;
use board_games_core::*;
use crate::{DraughtsGame, DraughtsState};

/// Plugin for the Draughts game
pub struct DraughtsPlugin;

impl Plugin for DraughtsPlugin {
    fn build(&self, app: &mut App) {
        app
            .insert_resource(DraughtsGameResource::default())
            .add_systems(OnEnter(AppState::InGame), setup_draughts_game)
            .add_systems(Update, (
                handle_piece_selection,
                handle_move_execution,
                render_board_system,
                render_pieces_system,
            ).run_if(in_state(AppState::InGame)))
            .add_systems(OnExit(AppState::InGame), cleanup_draughts_game);
    }
}

#[derive(Resource)]
pub struct DraughtsGameResource {
    pub game: DraughtsGame,
    pub state: DraughtsState,
    pub selected_piece: Option<Coordinate>,
    pub valid_moves: Vec<Move>,
}

impl Default for DraughtsGameResource {
    fn default() -> Self {
        let game = DraughtsGame::new();
        let state = game.new_game();
        Self {
            game,
            state,
            selected_piece: None,
            valid_moves: Vec::new(),
        }
    }
}

#[derive(Component)]
struct DraughtsBoard;

#[derive(Component)]
pub struct DraughtsPieceEntity {
    pub position: Coordinate,
}

fn setup_draughts_game(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    info!("Setting up draughts game...");
    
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
                    transform: Transform::from_xyz(col as f32, 0.0, row as f32),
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
    existing_pieces: Query<Entity, With<DraughtsPieceEntity>>,
) {
    // Only update when state changes
    if !game_res.is_changed() {
        return;
    }
    
    // Despawn all existing pieces
    for entity in existing_pieces.iter() {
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
                        transform: Transform::from_xyz(col as f32, 0.3, row as f32),
                        ..default()
                    },
                    DraughtsPieceEntity { position: coord },
                ));
            }
        }
    }
}

fn render_board_system() {
    // Board rendering is static, handled in setup
}

fn handle_piece_selection(
    mouse_button: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform), With<GameCamera>>,
    mut game_res: ResMut<DraughtsGameResource>,
    mut piece_selected_events: EventWriter<PieceSelected>,
    mut show_valid_moves_events: EventWriter<ShowValidMoves>,
) {
    if !mouse_button.just_pressed(MouseButton::Left) {
        return;
    }
    
    let window = windows.single();
    
    // Find the game camera with GameCamera component
    let Ok((camera, camera_transform)) = camera_query.get_single() else {
        return;
    };
    
    if let Some(cursor_pos) = window.cursor_position() {
        // Cast ray from camera through cursor
        if let Some(ray) = camera.viewport_to_world(camera_transform, cursor_pos) {
            // Simple plane intersection at y=0
            if ray.direction.y.abs() > 0.001 {
                let t = -ray.origin.y / ray.direction.y;
                if t > 0.0 {
                    let hit_point = ray.origin + ray.direction * t;
                    let col = hit_point.x.round() as i32;
                    let row = hit_point.z.round() as i32;
                    
                    let clicked_pos = Coordinate::new(row, col);
                    
                    if clicked_pos.is_valid(8) {
                        handle_square_click(&mut game_res, clicked_pos, &mut piece_selected_events, &mut show_valid_moves_events);
                    }
                }
            }
        }
    }
}

fn handle_square_click(
    game_res: &mut DraughtsGameResource,
    clicked_pos: Coordinate,
    piece_selected_events: &mut EventWriter<PieceSelected>,
    show_valid_moves_events: &mut EventWriter<ShowValidMoves>,
) {
    // If a piece is already selected, try to move it
    if let Some(selected) = game_res.selected_piece {
        // Check if clicked position is a valid move
        if let Some(valid_move) = game_res.valid_moves.iter().find(|m| m.to == clicked_pos) {
            // Execute the move
            if game_res.game.make_move(&mut game_res.state, valid_move).is_ok() {
                info!("Move executed: {:?} -> {:?}", selected, clicked_pos);
            }
        }
        
        // Deselect piece
        game_res.selected_piece = None;
        game_res.valid_moves.clear();
    } else {
        // Try to select a piece at clicked position
        if let Some(piece) = game_res.state.get_piece(clicked_pos) {
            if piece.player == game_res.state.current_player {
                game_res.selected_piece = Some(clicked_pos);
                game_res.valid_moves = game_res.game.valid_moves(&game_res.state)
                    .into_iter()
                    .filter(|m| m.from == clicked_pos)
                    .collect();
                
                piece_selected_events.send(PieceSelected {
                    position: clicked_pos,
                    player: piece.player,
                });
                
                let valid_positions: Vec<_> = game_res.valid_moves.iter().map(|m| m.to).collect();
                show_valid_moves_events.send(ShowValidMoves {
                    positions: valid_positions,
                });
                
                info!("Piece selected at {:?}", clicked_pos);
            }
        }
    }
}

fn handle_move_execution() {
    // Move execution is handled in handle_piece_selection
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