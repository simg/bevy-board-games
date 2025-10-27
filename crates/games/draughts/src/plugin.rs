use bevy::prelude::*;
use board_games_core::*;
use crate::{DraughtsGame, DraughtsState};
use crate::win_detection::{
    GameEndedState, check_win_condition_system, show_win_notification, handle_win_notification_buttons
};
use crate::move_history::{
    MoveHistory, setup_move_history_ui, record_move_system, 
    update_move_history_display, cleanup_move_history_ui, reset_move_history_on_game_restart,
    detect_move_hover, render_move_arrows, style_move_hover
};

/// Plugin for the Draughts game
pub struct DraughtsPlugin;

impl Plugin for DraughtsPlugin {
    fn build(&self, app: &mut App) {
        app
            .insert_resource(DraughtsGameResource::default())
            .init_resource::<MoveHistory>()
            .init_resource::<GameEndedState>()
            .add_event::<AnimationCompleted>()
            .add_systems(OnEnter(AppState::InGame), (
                setup_draughts_game,
                load_piece_sound,
                setup_move_history_ui,
            ).run_if(is_draughts_game))
            .add_systems(Update, (
                handle_board_clicks,
                render_pieces_system,
                animate_pieces_system,
                handle_promotion_after_animation,
                update_current_turn,
                // AI systems (will be no-op if AIPlayer resource doesn't exist)
                crate::ai_system::ai_think_system,
                crate::ai_system::ai_execute_move_system,
                // Win detection and UI
                check_win_condition_system,
                show_win_notification,
                handle_win_notification_buttons,
                // Move history systems
                record_move_system,
                update_move_history_display,
                reset_move_history_on_game_restart,
                detect_move_hover,
                render_move_arrows,
                style_move_hover,
                // Despawn captured pieces at the end
                despawn_captured_pieces_system,
            ).run_if(in_state(AppState::InGame).and_then(is_draughts_game)))
            .add_systems(OnExit(AppState::InGame), (
                cleanup_draughts_game,
                cleanup_piece_sound,
                cleanup_move_history_ui,
            ).run_if(is_draughts_game));
    }
}

/// Condition to check if draughts is the currently selected game
fn is_draughts_game(current_game: Res<CurrentGame>) -> bool {
    current_game.name.as_deref() == Some("draughts")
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
    mut commands: Commands,
    mut click_events: EventReader<BoardClicked>,
    mut selection_state: ResMut<SelectionState>,
    mut game_res: ResMut<DraughtsGameResource>,
    mut move_completed_events: EventWriter<MoveCompleted>,
    mut pieces: Query<(Entity, &mut DraughtsPieceEntity, &Transform, Option<&mut PieceAnimation>)>,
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
                    
                    // Find the piece entity that's moving and despawn any captured pieces
                    let mut moving_piece_info: Option<(Entity, Transform)> = None;
                    let mut captured_entities: Vec<Entity> = Vec::new();
                    
                    for (entity, piece, transform, _) in pieces.iter() {
                        if piece.position == selected_pos {
                            moving_piece_info = Some((entity, *transform));
                        } else if !move_clone.captured.is_empty() {
                            if move_clone.captured.contains(&piece.position) {
                                captured_entities.push(entity);
                            }
                        }
                    }
                    
                    // Despawn captured pieces immediately
                    for entity in captured_entities {
                        commands.entity(entity).despawn_recursive();
                    }
                    
                    // Split the borrow - access game and state separately
                    let DraughtsGameResource { game, state } = &mut *game_res;
                    
                    // Execute the move
                    if game.make_move(state, &move_clone).is_ok() {
                        info!("Move executed: {:?} -> {:?}", selected_pos, clicked_pos);
                        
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
                                    // Replace existing animation - this is immediate!
                                    *existing_animation = animation;
                                } else {
                                    // First time - need Commands (will have 1-frame delay)
                                    commands.entity(entity).insert(animation);
                                }
                            }
                        }
                        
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
    mut player_colors: ResMut<PlayerColors>,
) {
    info!("Setting up draughts game...");
    
    // Set draughts-specific colors for the turn indicator
    player_colors.player_one = Color::srgb(0.8, 0.1, 0.1);  // Red
    player_colors.player_two = Color::srgb(0.1, 0.1, 0.1);  // Black
    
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
    existing_pieces: Query<(Entity, &DraughtsPieceEntity, &Transform, Option<&Children>), (Without<PieceAnimation>, Without<CapturedPiece>)>,
    animating_pieces: Query<&DraughtsPieceEntity, With<PieceAnimation>>,
) {
    // Only update when state changes
    if !game_res.is_changed() {
        return;
    }
    
    // Build a map of current piece positions (excluding pieces that are animating)
    let mut existing_map: std::collections::HashMap<Coordinate, (Entity, Option<&Children>)> = std::collections::HashMap::new();
    for (entity, piece_entity, _, children) in existing_pieces.iter() {
        existing_map.insert(piece_entity.position, (entity, children));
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
    for (coord, (entity, _)) in existing_map.iter() {
        if !target_positions.contains(coord) && !animating_positions.contains(coord) {
            commands.entity(*entity).despawn_recursive();
        }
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
    
    // Create crown material (gold)
    let crown_material = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.84, 0.0),
        metallic: 0.8,
        perceptual_roughness: 0.2,
        emissive: LinearRgba::new(0.3, 0.25, 0.0, 1.0),
        ..default()
    });
    
    // Create crown mesh - flat crown shape
    let crown_mesh = meshes.add(create_flat_crown_mesh());
    
    // Spawn pieces that are new (and not already animating to that position)
    // Also check existing pieces for promotions
    for row in 0..8 {
        for col in 0..8 {
            let coord = Coordinate::new(row, col);
            if let Some(piece) = game_res.state.get_piece(coord) {
                // Check if piece already exists at this position
                if let Some((entity, children)) = existing_map.get(&coord) {
                    // Piece exists - check if it needs to be promoted to king
                    if piece.is_king {
                        // Check if this piece has a crown child (indicating it's already a king visually)
                        let has_crown = children.map_or(false, |c| !c.is_empty());
                        
                        if !has_crown {
                            // Piece needs to be promoted! Despawn and recreate
                            info!("Promoting piece at {:?} to king", coord);
                            commands.entity(*entity).despawn_recursive();
                            // Fall through to recreate it below
                        } else {
                            // Already a king, skip
                            continue;
                        }
                    } else {
                        // Regular piece already exists, skip
                        continue;
                    }
                } else {
                    // Piece doesn't exist yet, check if it's animating to this position
                    if animating_positions.contains(&coord) {
                        continue;
                    }
                }
                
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
                
                let piece_entity = commands.spawn((
                    PbrBundle {
                        mesh,
                        material,
                        transform: Transform::from_xyz(col as f32 + 0.5, 0.3, row as f32 + 0.5),
                        ..default()
                    },
                    DraughtsPieceEntity { position: coord },
                    Selectable { position: coord },
                )).id();
                
                // Add crown on top of kings
                if piece.is_king {
                    commands.entity(piece_entity).with_children(|parent| {
                        parent.spawn(PbrBundle {
                            mesh: crown_mesh.clone(),
                            material: crown_material.clone(),
                            transform: Transform::from_xyz(
                                0.0,
                                0.16,  // Just above the top surface of the king cylinder
                                0.0,
                            )
                            .with_scale(Vec3::splat(0.35)),
                            ..default()
                        });
                    });
                }
            }
        }
    }
}

/// Handle visual promotion after animation completes
fn handle_promotion_after_animation(
    mut commands: Commands,
    game_res: Res<DraughtsGameResource>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut animation_events: EventReader<AnimationCompleted>,
    pieces: Query<(&DraughtsPieceEntity, &Handle<StandardMaterial>, &Transform, Option<&Children>)>,
) {
    for event in animation_events.read() {
        // Check if this piece needs visual promotion
        if let Ok((piece_entity, current_material, transform, children)) = pieces.get(event.entity) {
            if let Some(piece) = game_res.state.get_piece(piece_entity.position) {
                if piece.is_king {
                    // Check if piece has a crown
                    let has_crown = children.map_or(false, |c| !c.is_empty());
                    
                    if !has_crown {
                        // Piece was promoted! Replace mesh and add crown
                        info!("Visual promotion at {:?} after animation", piece_entity.position);
                        
                        // Create king mesh (double height)
                        let king_mesh = meshes.add(Cylinder::new(0.4, 0.3));
                        
                        // Create crown
                        let crown_material = materials.add(StandardMaterial {
                            base_color: Color::srgb(1.0, 0.84, 0.0),
                            metallic: 0.8,
                            perceptual_roughness: 0.2,
                            emissive: LinearRgba::new(0.3, 0.25, 0.0, 1.0),
                            ..default()
                        });
                        let crown_mesh = meshes.add(create_flat_crown_mesh());
                        
                        // Update the piece mesh to king mesh
                        commands.entity(event.entity).insert(king_mesh);
                        
                        // Add crown as child
                        commands.entity(event.entity).with_children(|parent| {
                            parent.spawn(PbrBundle {
                                mesh: crown_mesh,
                                material: crown_material,
                                transform: Transform::from_xyz(
                                    0.0,
                                    0.16,  // Just above the top surface of the king cylinder
                                    0.0,
                                )
                                .with_scale(Vec3::splat(0.35)),
                                ..default()
                            });
                        });
                    }
                }
            }
        }
    }
}

/// Create a flat crown mesh like a cookie cutter shape
fn create_flat_crown_mesh() -> Mesh {
    let radius = 0.25;
    let height = 0.02;
    let num_points = 5;
    
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let mut normals = Vec::new();
    
    let y_bottom = -height / 2.0;
    let y_top = height / 2.0;
    
    // Create crown outline in XZ plane (like looking down at it)
    let mut outline_points = Vec::new();
    
    // Create a star-like crown with 5 points
    for i in 0..(num_points * 2) {
        let angle = (i as f32 / (num_points * 2) as f32) * std::f32::consts::TAU;
        let r = if i % 2 == 0 {
            radius  // Tall point (outer)
        } else {
            radius * 0.6  // Valley (inner)
        };
        
        let x = angle.cos() * r;
        let z = angle.sin() * r;
        outline_points.push([x, z]);
    }
    
    // Create center point for triangulation
    let center_bottom = vertices.len() as u32;
    vertices.push([0.0, y_bottom, 0.0]);
    normals.push([0.0, -1.0, 0.0]);
    
    let center_top = vertices.len() as u32;
    vertices.push([0.0, y_top, 0.0]);
    normals.push([0.0, 1.0, 0.0]);
    
    // Bottom face vertices
    let bottom_start = vertices.len() as u32;
    for [x, z] in &outline_points {
        vertices.push([*x, y_bottom, *z]);
        normals.push([0.0, -1.0, 0.0]);
    }
    
    // Top face vertices
    let top_start = vertices.len() as u32;
    for [x, z] in &outline_points {
        vertices.push([*x, y_top, *z]);
        normals.push([0.0, 1.0, 0.0]);
    }
    
    let num_outline = outline_points.len() as u32;
    
    // Bottom face triangles (from center)
    for i in 0..num_outline {
        let next = (i + 1) % num_outline;
        indices.push(center_bottom);
        indices.push(bottom_start + i);
        indices.push(bottom_start + next);
    }
    
    // Top face triangles (from center, reversed winding)
    for i in 0..num_outline {
        let next = (i + 1) % num_outline;
        indices.push(center_top);
        indices.push(top_start + next);
        indices.push(top_start + i);
    }
    
    // Side faces
    for i in 0..num_outline {
        let next = (i + 1) % num_outline;
        
        let p1 = outline_points[i as usize];
        let p2 = outline_points[next as usize];
        
        // Normal pointing outward
        let mid_x = (p1[0] + p2[0]) * 0.5;
        let mid_z = (p1[1] + p2[1]) * 0.5;
        let len = (mid_x * mid_x + mid_z * mid_z).sqrt();
        let normal = [mid_x / len, 0.0, mid_z / len];
        
        let side_start = vertices.len() as u32;
        vertices.push([p1[0], y_bottom, p1[1]]);
        vertices.push([p2[0], y_bottom, p2[1]]);
        vertices.push([p1[0], y_top, p1[1]]);
        vertices.push([p2[0], y_top, p2[1]]);
        normals.extend_from_slice(&[normal, normal, normal, normal]);
        
        indices.push(side_start);
        indices.push(side_start + 1);
        indices.push(side_start + 2);
        
        indices.push(side_start + 1);
        indices.push(side_start + 3);
        indices.push(side_start + 2);
    }
    
    let uvs = vertices.iter().map(|_| [0.5, 0.5]).collect::<Vec<_>>();
    
    Mesh::new(bevy::render::mesh::PrimitiveTopology::TriangleList, Default::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(bevy::render::mesh::Indices::U32(indices))
}

/// Create a simple crown mesh for king pieces
fn create_crown_mesh() -> Mesh {
    // Create crown in XZ plane (like the arrow), with Y as thickness
    let width = 0.5;
    let depth = 0.15;  
    let thickness = 0.03;
    let num_points = 5;
    
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let mut normals = Vec::new();
    
    let y_bottom = -thickness / 2.0;
    let y_top = thickness / 2.0;
    
    // Create crown profile points in XZ plane
    let mut profile = Vec::new();
    
    // Base of crown (back edge)
    profile.push([-width / 2.0, 0.0]);
    profile.push([width / 2.0, 0.0]);
    
    // Create 5 points along the front
    for i in 0..=num_points {
        let x = -width / 2.0 + (i as f32 / num_points as f32) * width;
        let z = if i % 2 == 1 {
            depth  // Tall point sticking forward
        } else {
            depth * 0.5  // Valley
        };
        profile.push([x, z]);
    }
    
    // Bottom face vertices
    let bottom_start = vertices.len();
    for [x, z] in &profile {
        vertices.push([*x, y_bottom, *z]);
        normals.push([0.0, -1.0, 0.0]);
    }
    
    // Top face vertices
    let top_start = vertices.len();
    for [x, z] in &profile {
        vertices.push([*x, y_top, *z]);
        normals.push([0.0, 1.0, 0.0]);
    }
    
    // Triangulate bottom face
    for i in 1..(profile.len() - 1) {
        indices.push(bottom_start as u32);
        indices.push((bottom_start + i) as u32);
        indices.push((bottom_start + i + 1) as u32);
    }
    
    // Triangulate top face (reversed winding)
    for i in 1..(profile.len() - 1) {
        indices.push(top_start as u32);
        indices.push((top_start + i + 1) as u32);
        indices.push((top_start + i) as u32);
    }
    
    // Create side edges
    for i in 0..(profile.len() - 1) {
        let v1 = profile[i];
        let v2 = profile[i + 1];
        
        let dx = v2[0] - v1[0];
        let dz = v2[1] - v1[1];
        
        // Normal perpendicular to edge in XZ plane
        let normal = [-dz, 0.0, dx];
        let len = (normal[0] * normal[0] + normal[2] * normal[2]).sqrt();
        let normal = if len > 0.0001 {
            [normal[0] / len, 0.0, normal[2] / len]
        } else {
            [0.0, 0.0, 1.0]
        };
        
        let side_start = vertices.len() as u32;
        
        // Add 4 vertices for this edge segment
        vertices.push([v1[0], y_bottom, v1[1]]);
        vertices.push([v2[0], y_bottom, v2[1]]);
        vertices.push([v1[0], y_top, v1[1]]);
        vertices.push([v2[0], y_top, v2[1]]);
        
        normals.extend_from_slice(&[normal, normal, normal, normal]);
        
        // Two triangles
        indices.push(side_start);
        indices.push(side_start + 1);
        indices.push(side_start + 2);
        
        indices.push(side_start + 1);
        indices.push(side_start + 3);
        indices.push(side_start + 2);
    }
    
    let uvs = vertices.iter().map(|_| [0.5, 0.5]).collect::<Vec<_>>();
    
    Mesh::new(bevy::render::mesh::PrimitiveTopology::TriangleList, Default::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(bevy::render::mesh::Indices::U32(indices))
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