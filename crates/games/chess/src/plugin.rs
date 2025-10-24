use bevy::prelude::*;
use board_games_core::*;
use crate::{ChessGame, ChessState};
use crate::pieces::PieceType;
use crate::piece_meshes;
use crate::model_loader::{ChessPieceModels, load_chess_piece_models};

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
            .add_event::<AnimationCompleted>()
            .add_systems(OnEnter(AppState::InGame), (
                load_chess_piece_models,
                setup_chess_game,
                load_piece_sound,
                crate::move_history::setup_move_history_ui,
            ).chain().run_if(is_chess_game))
            .add_systems(Update, (
                handle_board_clicks,
                render_pieces_system,
                apply_materials_to_loaded_models,
                auto_scale_and_position_pieces,
                animate_pieces_system,
                crate::model_loader::reload_chess_set_on_change,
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
                // Despawn captured pieces at the end
                despawn_captured_pieces_system,
            ).run_if(in_state(AppState::InGame).and_then(is_chess_game)))
            .add_systems(OnExit(AppState::InGame), (
                cleanup_chess_game,
                cleanup_piece_sound,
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

/// Component for pieces that need automatic scaling/positioning
#[derive(Component)]
struct NeedsAutoScale {
    piece_type: PieceType,
    target_height: f32, // Desired height of the piece
}

/// Component to track board position for alignment
#[derive(Component)]
struct BoardPosition {
    x: f32,
    z: f32,
}

/// System to handle board clicks and update selection state
fn handle_board_clicks(
    mut commands: Commands,
    mut click_events: EventReader<BoardClicked>,
    mut selection_state: ResMut<SelectionState>,
    mut game_res: ResMut<ChessGameResource>,
    mut move_completed_events: EventWriter<MoveCompleted>,
    mut pieces: Query<(Entity, &mut ChessPieceEntity, &Transform, Option<&mut PieceAnimation>)>,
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
                    
                    // Capture piece type information BEFORE the move
                    let captured_piece_type = game_res.state.get_piece(clicked_pos).map(|p| p.piece_type);
                    
                    // Find the piece entity that's moving and mark any captured piece
                    let mut moving_piece_info: Option<(Entity, Transform)> = None;
                    let mut captured_entity: Option<Entity> = None;
                    
                    for (entity, piece, transform, _) in pieces.iter() {
                        if piece.position == selected_pos {
                            moving_piece_info = Some((entity, *transform));
                        } else if piece.position == clicked_pos {
                            captured_entity = Some(entity);
                        }
                    }
                    
                    // Mark captured piece for delayed removal (after animation)
                    if let Some(entity) = captured_entity {
                        commands.entity(entity).insert(CapturedPiece);
                    }
                    
                    // Split the borrow - access game and state separately
                    let ChessGameResource { game, state } = &mut *game_res;
                    
                    // Execute the move
                    if game.make_move(state, &move_clone).is_ok() {
                        info!("Move executed: {:?} -> {:?} - starting animation immediately", selected_pos, clicked_pos);
                        
                        // Start animation if we found the piece
                        if let Some((entity, current_transform)) = moving_piece_info {
                            let target_x = clicked_pos.col as f32 + 0.5;
                            let target_z = clicked_pos.row as f32 + 0.5;
                            let target_pos = Vec3::new(target_x, current_transform.translation.y, target_z);
                            
                            // Update the piece's logical position AND insert animation directly
                            if let Ok((_, mut piece_entity, _, maybe_animation)) = pieces.get_mut(entity) {
                                piece_entity.position = clicked_pos;
                                
                                // Create and insert animation component immediately (not via Commands)
                                let animation = create_piece_animation(target_pos, &current_transform, 0.3);
                                
                                if let Some(mut existing_animation) = maybe_animation {
                                    // Replace existing animation
                                    *existing_animation = animation;
                                } else {
                                    // Need to use Commands for first-time insertion
                                    commands.entity(entity).insert(animation);
                                }
                            }
                        }
                        
                        move_completed_events.send(MoveCompleted {
                            player: previous_player,
                            mv: move_clone,
                        });
                        
                        // Store captured piece info in a resource for move history (always store if there was a capture)
                        if captured_entity.is_some() {
                            info!("Storing captured piece type: {:?}", captured_piece_type);
                            commands.insert_resource(crate::move_history::LastCapturedPiece {
                                piece_type: captured_piece_type,
                            });
                        }
                        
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
    
    // Add main key light (strong directional for shadows)
    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            illuminance: 15000.0,
            shadows_enabled: true,
            ..default()
        },
        transform: Transform::from_xyz(3.0, 8.0, 5.0)
            .looking_at(Vec3::new(4.0, 0.0, 4.0), Vec3::Y),
        ..default()
    });
    
    // Add fill light (softer, to illuminate dark pieces)
    commands.spawn(PointLightBundle {
        point_light: PointLight {
            intensity: 800000.0,
            shadows_enabled: false,
            color: Color::srgb(0.95, 0.95, 1.0),
            ..default()
        },
        transform: Transform::from_xyz(5.0, 6.0, 3.0),
        ..default()
    });
    
    // Add rim light (to give pieces definition)
    commands.spawn(PointLightBundle {
        point_light: PointLight {
            intensity: 600000.0,
            shadows_enabled: false,
            color: Color::srgb(1.0, 0.98, 0.95),
            ..default()
        },
        transform: Transform::from_xyz(1.0, 5.0, 6.0),
        ..default()
    });
    
    // Add ambient light
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.8, 0.8, 0.85),
        brightness: 300.0,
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
    existing_pieces: Query<(Entity, &ChessPieceEntity, &Transform), (Without<PieceAnimation>, Without<CapturedPiece>)>,
    animating_pieces: Query<&ChessPieceEntity, With<PieceAnimation>>,
    models: Option<Res<ChessPieceModels>>,
) {
    // Only update when state changes
    if !game_res.is_changed() {
        return;
    }
    
    // Build a map of current piece positions (excluding pieces that are animating)
    let mut existing_map: std::collections::HashMap<Coordinate, Entity> = std::collections::HashMap::new();
    for (entity, piece_entity, _) in existing_pieces.iter() {
        existing_map.insert(piece_entity.position, entity);
    }
    
    // Also track animating pieces - don't despawn them
    let animating_positions: std::collections::HashSet<Coordinate> = 
        animating_pieces.iter().map(|p| p.position).collect();
    
    // Track which positions should have pieces
    let mut target_positions: std::collections::HashSet<Coordinate> = std::collections::HashSet::new();
    
    for row in 0..8 {
        for col in 0..8 {
            let coord = Coordinate::new(row, col);
            if game_res.state.get_piece(coord).is_some() {
                target_positions.insert(coord);
            }
        }
    }
    
    // Despawn pieces that no longer exist (captures) and aren't animating
    for (coord, entity) in existing_map.iter() {
        if !target_positions.contains(coord) && !animating_positions.contains(coord) {
            commands.entity(*entity).despawn_recursive();
        }
    }
    
    // Create materials with improved settings for better visibility
    let white_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.96, 0.92),
        metallic: 0.1,
        perceptual_roughness: 0.3,
        reflectance: 0.5,
        ..default()
    });
    
    let black_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.08, 0.08),
        metallic: 0.3,
        perceptual_roughness: 0.2,
        reflectance: 0.6,
        // Add emissive to help dark pieces be more visible
        emissive: Color::srgb(0.02, 0.02, 0.02).into(),
        ..default()
    });
    
    // Check if we have models loaded
    let use_models = models.is_some();
    
    // Spawn pieces that are new (and not already animating to that position)
    for row in 0..8 {
        for col in 0..8 {
            let coord = Coordinate::new(row, col);
            if let Some(piece) = game_res.state.get_piece(coord) {
                // Skip if piece already exists at this position or is animating
                if existing_map.contains_key(&coord) || animating_positions.contains(&coord) {
                    continue;
                }
                
                let material = if piece.player == Player::Two {
                    white_material.clone()
                } else {
                    black_material.clone()
                };
                
                let x = col as f32 + 0.5;
                let z = row as f32 + 0.5;
                
                // Try to use GLTF model first, fall back to procedural mesh
                if use_models {
                    if let Some(model_handle) = models.as_ref().unwrap().get_model(piece.piece_type) {
                        // Desired height for each piece type (in board units, ~1.0 = board square size)
                        // Increased by 25% for pawns and 50% for others
                        let target_height = match piece.piece_type {
                            PieceType::Pawn => 0.75,    // 0.6 * 1.25
                            PieceType::Knight => 1.05,  // 0.7 * 1.5
                            PieceType::Bishop => 1.2,   // 0.8 * 1.5
                            PieceType::Rook => 1.05,    // 0.7 * 1.5
                            PieceType::Queen => 1.35,   // 0.9 * 1.5
                            PieceType::King => 1.5,     // 1.0 * 1.5
                        };
                        
                        // Start at board surface - will be adjusted by auto_scale system
                        let y = 0.05; // Board top surface
                        
                        // Rotate knights for Player One (black, top of board) to face forward
                        let rotation = if piece.piece_type == PieceType::Knight && piece.player == Player::One {
                            Quat::from_rotation_y(std::f32::consts::PI) // 180 degrees
                        } else {
                            Quat::IDENTITY
                        };
                        
                        commands.spawn((
                            SceneBundle {
                                scene: model_handle,
                                transform: Transform::from_xyz(x, y, z)
                                    .with_rotation(rotation),
                                ..default()
                            },
                            ChessPieceEntity { position: coord },
                            BoardPosition { x, z },
                            NeedsAutoScale { piece_type: piece.piece_type, target_height },
                            crate::model_loader::ChessPieceMaterialOverride { material },
                        ));
                        continue;
                    }
                }
                
                // Fallback to procedural mesh
                let mesh = piece_meshes::create_chess_piece_mesh(&mut meshes, piece.piece_type);
                
                let y = 0.3; // Height above board for procedural meshes too
                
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

/// System to apply material overrides to GLTF models after they're spawned
fn apply_materials_to_loaded_models(
    pieces_with_override: Query<(Entity, &crate::model_loader::ChessPieceMaterialOverride, &Children), (Without<Handle<StandardMaterial>>, Without<CapturedPiece>)>,
    children: Query<&Children>,
    mut mesh_query: Query<&mut Handle<StandardMaterial>, With<Handle<Mesh>>>,
) {
    for (piece_entity, material_override, piece_children) in pieces_with_override.iter() {
        // Traverse children to find mesh entities and update their materials
        let mut queue: Vec<Entity> = piece_children.iter().copied().collect();
        
        while let Some(entity) = queue.pop() {
            // Try to update the material if this entity has a mesh
            if let Ok(mut material_handle) = mesh_query.get_mut(entity) {
                *material_handle = material_override.material.clone();
            }
            
            if let Ok(children) = children.get(entity) {
                queue.extend(children.iter());
            }
        }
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

/// System to automatically scale and position pieces based on their bounding boxes
fn auto_scale_and_position_pieces(
    mut commands: Commands,
    pieces_query: Query<(Entity, &NeedsAutoScale, &BoardPosition, &Children), Without<CapturedPiece>>,
    children_query: Query<&Children>,
    mesh_query: Query<&Handle<Mesh>>,
    meshes: Res<Assets<Mesh>>,
    mut transform_query: Query<&mut Transform>,
) {
    for (entity, auto_scale, board_pos, children) in pieces_query.iter() {
        // Calculate bounding box for this piece by checking all mesh children
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        let mut found_mesh = false;
        
        // Recursively search for meshes in children
        let mut to_check = children.iter().copied().collect::<Vec<_>>();
        
        while let Some(child) = to_check.pop() {
            // Check if this child has a mesh
            if let Ok(mesh_handle) = mesh_query.get(child) {
                if let Some(mesh) = meshes.get(mesh_handle) {
                    if let Some(positions) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                        use bevy::render::mesh::VertexAttributeValues;
                        if let VertexAttributeValues::Float32x3(positions) = positions {
                            found_mesh = true;
                            for pos in positions {
                                let point = Vec3::from_array(*pos);
                                min = min.min(point);
                                max = max.max(point);
                            }
                        }
                    }
                }
            }
            
            // Add this child's children to the search
            if let Ok(grandchildren) = children_query.get(child) {
                to_check.extend(grandchildren.iter().copied());
            }
        }
        
        if !found_mesh {
            continue; // Model not loaded yet
        }
        
        // Calculate bounding box dimensions
        let size = max - min;
        
        // Calculate scale to match target height
        let current_height = size.y;
        if current_height < 0.001 {
            continue; // Invalid mesh
        }
        
        let scale_factor = auto_scale.target_height / current_height;
        
        // Calculate proper Y position: place bottom of scaled piece on board surface
        let center = (max + min) * 0.5;
        let bottom_offset = center.y - size.y * 0.5; // Where the bottom is relative to origin
        let board_top = 0.05; // Top surface of the board
        let y_offset = board_top - (bottom_offset * scale_factor);
        
        // Update transform
        if let Ok(mut transform) = transform_query.get_mut(entity) {
            transform.scale = Vec3::splat(scale_factor);
            transform.translation.y = y_offset; // Position so bottom sits on board
            
            // Remove the auto-scale component since we're done
            commands.entity(entity).remove::<NeedsAutoScale>();
        }
    }
}

/// System to load the piece movement sound effect
fn load_piece_sound(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    info!("Loading piece movement sound effect...");
    let sound_handle = asset_server.load("sounds/piece_move.wav");
    commands.insert_resource(PieceMoveSoundEffect {
        handle: sound_handle,
    });
    info!("Piece movement sound resource created");
}

/// System to cleanup the sound resource
fn cleanup_piece_sound(
    mut commands: Commands,
) {
    commands.remove_resource::<PieceMoveSoundEffect>();
}

