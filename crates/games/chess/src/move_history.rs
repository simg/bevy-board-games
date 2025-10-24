use bevy::prelude::*;
use board_games_core::{MoveCompleted, Coordinate, Player, BoardConfig};
use crate::pieces::PieceType;

const MAX_HISTORY_DISPLAY: usize = 10;

/// Resource to track move history
#[derive(Resource, Default)]
pub struct MoveHistory {
    moves: Vec<MoveRecord>,
}

#[derive(Clone)]
pub struct MoveRecord {
    pub player: Player,
    pub from: Coordinate,
    pub to: Coordinate,
    pub move_number: usize,
    pub piece_type: Option<PieceType>,
    pub captured: bool,
    pub captured_piece_type: Option<PieceType>, // Type of piece that was captured
}

impl MoveHistory {
    pub fn add_move(&mut self, player: Player, from: Coordinate, to: Coordinate, piece_type: Option<PieceType>, captured: bool, captured_piece_type: Option<PieceType>) {
        let move_number = (self.moves.len() / 2) + 1;
        self.moves.push(MoveRecord {
            player,
            from,
            to,
            move_number,
            piece_type,
            captured,
            captured_piece_type,
        });
    }

    pub fn clear(&mut self) {
        self.moves.clear();
    }

    pub fn recent_moves(&self) -> &[MoveRecord] {
        let start = self.moves.len().saturating_sub(MAX_HISTORY_DISPLAY);
        &self.moves[start..]
    }
}

/// Convert coordinate to chess notation (e.g., row=0, col=0 -> "a8")
fn coord_to_notation(coord: Coordinate) -> String {
    let col_letter = (b'a' + coord.col as u8) as char;
    let row_number = 8 - coord.row; // Flip so row 0 is "8" and row 7 is "1"
    format!("{}{}", col_letter, row_number)
}

/// Get piece symbol for chess notation
fn piece_symbol(piece_type: PieceType) -> &'static str {
    match piece_type {
        PieceType::King => "K",
        PieceType::Queen => "Q",
        PieceType::Rook => "R",
        PieceType::Bishop => "B",
        PieceType::Knight => "N",
        PieceType::Pawn => "",
    }
}

/// Get Unicode chess piece symbol for display
fn piece_unicode_symbol(piece_type: PieceType, player: Player) -> &'static str {
    match (piece_type, player) {
        // White pieces
        (PieceType::King, Player::Two) => "♔",
        (PieceType::Queen, Player::Two) => "♕",
        (PieceType::Rook, Player::Two) => "♖",
        (PieceType::Bishop, Player::Two) => "♗",
        (PieceType::Knight, Player::Two) => "♘",
        (PieceType::Pawn, Player::Two) => "♙",
        // Black pieces
        (PieceType::King, Player::One) => "♚",
        (PieceType::Queen, Player::One) => "♛",
        (PieceType::Rook, Player::One) => "♜",
        (PieceType::Bishop, Player::One) => "♝",
        (PieceType::Knight, Player::One) => "♞",
        (PieceType::Pawn, Player::One) => "♟",
    }
}

/// Get piece letter abbreviation as fallback
fn piece_letter(piece_type: PieceType) -> &'static str {
    match piece_type {
        PieceType::King => "K",
        PieceType::Queen => "Q",
        PieceType::Rook => "R",
        PieceType::Bishop => "B",
        PieceType::Knight => "N",
        PieceType::Pawn => "P",
    }
}

/// Component marker for move history UI container
#[derive(Component)]
pub(crate) struct MoveHistoryContainer;

/// Component marker for move history entry
#[derive(Component)]
pub(crate) struct MoveHistoryEntry;

/// Component to store move data in each history entry for hover detection
#[derive(Component, Clone)]
pub(crate) struct MoveData {
    pub from: Coordinate,
    pub to: Coordinate,
}

/// Resource to track which move is currently being hovered
#[derive(Resource, Default)]
pub(crate) struct HoveredMove {
    pub move_data: Option<(Coordinate, Coordinate)>, // (from, to)
}

/// Component marker for move arrow visuals
#[derive(Component)]
pub(crate) struct MoveArrow;

/// Resource to store the last captured piece info (temporary storage between move and recording)
#[derive(Resource)]
pub(crate) struct LastCapturedPiece {
    pub piece_type: Option<PieceType>,
}

/// Setup the move history UI below the turn indicator
pub(crate) fn setup_move_history_ui(
    mut commands: Commands,
) {
    // Initialize hovered move resource
    commands.init_resource::<HoveredMove>();

    commands
        .spawn((
            NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    right: Val::Px(20.0),
                    top: Val::Px(100.0), // Below turn indicator
                    width: Val::Px(280.0),
                    max_height: Val::Px(400.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(10.0)),
                    row_gap: Val::Px(5.0),
                    overflow: Overflow::clip_y(),
                    ..default()
                },
                background_color: BackgroundColor(Color::srgba(0.1, 0.1, 0.1, 0.8)),
                border_radius: BorderRadius::all(Val::Px(5.0)),
                ..default()
            },
            MoveHistoryContainer,
        ))
        .with_children(|parent| {
            // Title
            parent.spawn(TextBundle::from_section(
                "Move History",
                TextStyle {
                    font_size: 18.0,
                    color: Color::srgb(0.9, 0.9, 0.9),
                    ..default()
                },
            ).with_style(Style {
                margin: UiRect::bottom(Val::Px(5.0)),
                ..default()
            }));
        });
}

/// System to record moves in history
pub(crate) fn record_move_system(
    mut commands: Commands,
    mut move_events: EventReader<MoveCompleted>,
    mut move_history: ResMut<MoveHistory>,
    game_res: Res<crate::plugin::ChessGameResource>,
    captured_piece: Option<Res<LastCapturedPiece>>,
) {
    for event in move_events.read() {
        // Get piece type from the from position (before the move was made, we need to check the event)
        // Since the move has already been made, we need to check the destination
        let piece = game_res.state.get_piece(event.mv.to);
        let piece_type = piece.map(|p| p.piece_type);
        let captured = !event.mv.captured.is_empty();
        
        // Get captured piece type from temporary resource
        let captured_piece_type = if captured {
            captured_piece.as_ref().and_then(|cp| cp.piece_type)
        } else {
            None
        };
        
        if captured && captured_piece_type.is_none() {
            warn!("Captured a piece but don't have type information");
        }
        
        move_history.add_move(event.player, event.mv.from, event.mv.to, piece_type, captured, captured_piece_type);
    }
    
    // Clear the captured piece resource after all events are processed
    if captured_piece.is_some() {
        commands.remove_resource::<LastCapturedPiece>();
    }
}

/// System to update the move history display
pub(crate) fn update_move_history_display(
    move_history: Res<MoveHistory>,
    mut commands: Commands,
    container_query: Query<Entity, With<MoveHistoryContainer>>,
    entry_query: Query<Entity, With<MoveHistoryEntry>>,
) {
    if !move_history.is_changed() {
        return;
    }

    // Clear existing entries
    for entity in entry_query.iter() {
        commands.entity(entity).despawn_recursive();
    }

    let Ok(container) = container_query.get_single() else {
        return;
    };

    let moves = move_history.recent_moves();
    
    if moves.is_empty() {
        // Show "no moves yet" message
        commands.entity(container).with_children(|parent| {
            parent.spawn((
                TextBundle::from_section(
                    "No moves yet",
                    TextStyle {
                        font_size: 14.0,
                        color: Color::srgb(0.7, 0.7, 0.7),
                        ..default()
                    },
                ),
                MoveHistoryEntry,
            ));
        });
        return;
    }

    // Add move entries
    commands.entity(container).with_children(|parent| {
        for record in moves {
            parent.spawn((
                NodeBundle {
                    style: Style {
                        width: Val::Percent(100.0),
                        height: Val::Px(24.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        padding: UiRect::all(Val::Px(4.0)),
                        ..default()
                    },
                    background_color: BackgroundColor(Color::NONE),
                    ..default()
                },
                Interaction::None,
                MoveHistoryEntry,
                MoveData {
                    from: record.from,
                    to: record.to,
                },
            ))
            .with_children(|parent| {
                // Piece indicator (colored circle)
                let piece_color = match record.player {
                    Player::One => Color::srgb(0.15, 0.15, 0.15), // Black
                    Player::Two => Color::srgb(0.95, 0.95, 0.9),  // White
                };
                
                parent.spawn(NodeBundle {
                    style: Style {
                        width: Val::Px(16.0),
                        height: Val::Px(16.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    background_color: BackgroundColor(piece_color),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    border_color: BorderColor(Color::srgb(0.5, 0.5, 0.5)),
                    ..default()
                });

                // Move text in chess notation
                let from_notation = coord_to_notation(record.from);
                let to_notation = coord_to_notation(record.to);
                let piece_sym = record.piece_type.map(piece_symbol).unwrap_or("");
                let capture_sym = if record.captured { "x" } else { "" };
                
                let move_text = format!(
                    "{}. {}{}{}",
                    record.move_number,
                    piece_sym,
                    capture_sym,
                    to_notation
                );
                
                parent.spawn(TextBundle::from_section(
                    move_text,
                    TextStyle {
                        font_size: 14.0,
                        color: Color::srgb(0.9, 0.9, 0.9),
                        ..default()
                    },
                ));
                
                // Show captured piece indicator if a piece was captured
                if record.captured {
                    // Show piece type indicator for the captured piece
                    if let Some(captured_type) = record.captured_piece_type {
                        let opponent_player = record.player.other();
                        let piece_letter = piece_letter(captured_type);
                        
                        // Use opponent's color for the captured piece indicator
                        let piece_color = match opponent_player {
                            Player::One => Color::srgb(0.15, 0.15, 0.15), // Black
                            Player::Two => Color::srgb(0.95, 0.95, 0.9),  // White
                        };
                        
                        let text_color = match opponent_player {
                            Player::One => Color::srgb(0.95, 0.95, 0.9),  // White text on black bg
                            Player::Two => Color::srgb(0.15, 0.15, 0.15), // Black text on white bg
                        };
                        
                        // Use a styled container with the piece letter
                        parent.spawn(NodeBundle {
                            style: Style {
                                width: Val::Px(18.0),
                                height: Val::Px(18.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                margin: UiRect::left(Val::Px(4.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            background_color: BackgroundColor(piece_color),
                            border_radius: BorderRadius::all(Val::Px(3.0)),
                            border_color: BorderColor(Color::srgb(0.5, 0.5, 0.5)),
                            ..default()
                        }).with_children(|symbol_parent| {
                            symbol_parent.spawn(TextBundle::from_section(
                                piece_letter,
                                TextStyle {
                                    font_size: 12.0,
                                    color: text_color,
                                    ..default()
                                },
                            ));
                        });
                    } else {
                        // Fallback to colored circle if we don't have piece type info
                        let opponent_color = match record.player {
                            Player::One => Color::srgb(0.95, 0.95, 0.9),  // White piece captured by Black
                            Player::Two => Color::srgb(0.15, 0.15, 0.15), // Black piece captured by White
                        };
                        
                        parent.spawn(NodeBundle {
                            style: Style {
                                width: Val::Px(10.0),
                                height: Val::Px(10.0),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            background_color: BackgroundColor(opponent_color),
                            border_radius: BorderRadius::all(Val::Px(5.0)),
                            border_color: BorderColor(Color::srgb(0.4, 0.4, 0.4)),
                            ..default()
                        });
                    }
                }
            });
        }
    });
}

/// System to cleanup move history UI
pub(crate) fn cleanup_move_history_ui(
    mut commands: Commands,
    container_query: Query<Entity, With<MoveHistoryContainer>>,
) {
    for entity in container_query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

/// System to reset move history when game restarts
pub(crate) fn reset_move_history_on_game_restart(
    game_res: Res<crate::plugin::ChessGameResource>,
    mut move_history: ResMut<MoveHistory>,
    mut last_move_count: Local<usize>,
) {
    // Simple heuristic: if fullmove_number resets to 1, game was reset
    let current_fullmove = game_res.state.fullmove_number as usize;
    
    if current_fullmove == 1 && *last_move_count > 1 {
        move_history.clear();
    }
    
    *last_move_count = current_fullmove;
}

/// System to detect when move history entries are hovered
pub(crate) fn detect_move_hover(
    mut hovered_move: ResMut<HoveredMove>,
    interaction_query: Query<(&Interaction, &MoveData), (Changed<Interaction>, With<MoveHistoryEntry>)>,
) {
    for (interaction, move_data) in interaction_query.iter() {
        match *interaction {
            Interaction::Hovered => {
                hovered_move.move_data = Some((move_data.from, move_data.to));
            }
            Interaction::None => {
                // Only clear if this was the hovered move
                if let Some((from, to)) = hovered_move.move_data {
                    if from == move_data.from && to == move_data.to {
                        hovered_move.move_data = None;
                    }
                }
            }
            _ => {}
        }
    }
}

/// System to render arrows on the board for hovered moves
pub(crate) fn render_move_arrows(
    mut commands: Commands,
    hovered_move: Res<HoveredMove>,
    _board_config: Res<BoardConfig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    arrow_query: Query<Entity, With<MoveArrow>>,
) {
    // If the hovered move hasn't changed, do nothing
    if !hovered_move.is_changed() {
        return;
    }

    // Despawn existing arrows
    for entity in arrow_query.iter() {
        commands.entity(entity).despawn_recursive();
    }

    // Spawn new arrow if a move is hovered
    if let Some((from, to)) = hovered_move.move_data {
        spawn_arrow(&mut commands, &mut meshes, &mut materials, from, to);
    }
}

/// Helper function to spawn an arrow between two coordinates
fn spawn_arrow(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    from: Coordinate,
    to: Coordinate,
) {
    // Convert board coordinates to world positions
    // Board squares are centered at (col + 0.5, row + 0.5)
    let from_pos = Vec3::new(
        from.col as f32 + 0.5,
        0.5, // Float above the pieces
        from.row as f32 + 0.5,
    );
    let to_pos = Vec3::new(
        to.col as f32 + 0.5,
        0.5,
        to.row as f32 + 0.5,
    );

    let direction = to_pos - from_pos;
    let distance = direction.length();

    // Create arrow material (semi-transparent yellow/gold)
    let arrow_material = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.85, 0.0, 0.8),
        emissive: LinearRgba::new(1.0, 0.85, 0.0, 0.5),
        alpha_mode: AlphaMode::Blend,
        ..default()
    });

    // Calculate arrow orientation (rotate to point from -> to)
    let direction_horizontal = Vec3::new(direction.x, 0.0, direction.z).normalize();
    let rotation = Quat::from_rotation_arc(Vec3::Z, direction_horizontal);

    // Create a stylized flat arrow (shaft + head as one mesh)
    let arrow_mesh = create_stylized_arrow_mesh(distance);
    
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(arrow_mesh),
            material: arrow_material,
            transform: Transform {
                translation: from_pos,
                rotation,
                ..default()
            },
            ..default()
        },
        MoveArrow,
    ));
}

/// Create a flat stylized arrow mesh
fn create_stylized_arrow_mesh(length: f32) -> Mesh {
    let shaft_width = 0.12;
    let shaft_length = length * 0.7;
    let head_width = 0.35;
    let head_length = length * 0.3;
    let thickness = 0.05;
    
    let y_bottom = -thickness / 2.0;
    let y_top = thickness / 2.0;
    
    // Define all vertices (14 total)
    let vertices = vec![
        // Shaft vertices (bottom then top)
        [-shaft_width / 2.0, y_bottom, 0.0],           // 0
        [shaft_width / 2.0, y_bottom, 0.0],            // 1
        [-shaft_width / 2.0, y_bottom, shaft_length],  // 2
        [shaft_width / 2.0, y_bottom, shaft_length],   // 3
        [-shaft_width / 2.0, y_top, 0.0],              // 4
        [shaft_width / 2.0, y_top, 0.0],               // 5
        [-shaft_width / 2.0, y_top, shaft_length],     // 6
        [shaft_width / 2.0, y_top, shaft_length],      // 7
        // Arrowhead vertices (bottom then top)
        [-head_width / 2.0, y_bottom, shaft_length],   // 8
        [head_width / 2.0, y_bottom, shaft_length],    // 9
        [0.0, y_bottom, shaft_length + head_length],   // 10
        [-head_width / 2.0, y_top, shaft_length],      // 11
        [head_width / 2.0, y_top, shaft_length],       // 12
        [0.0, y_top, shaft_length + head_length],      // 13
    ];
    
    // Normals - one per vertex (14 total, averaged for shared vertices)
    let normals = vec![
        [0.0, -0.5, -0.5],  // 0
        [0.0, -0.5, -0.5],  // 1
        [-0.3, -0.3, 0.0],  // 2
        [0.3, -0.3, 0.0],   // 3
        [0.0, 0.5, -0.5],   // 4
        [0.0, 0.5, -0.5],   // 5
        [-0.3, 0.3, 0.0],   // 6
        [0.3, 0.3, 0.0],    // 7
        [-0.5, -0.3, 0.3],  // 8
        [0.5, -0.3, 0.3],   // 9
        [0.0, -0.3, 0.7],   // 10
        [-0.5, 0.3, 0.3],   // 11
        [0.5, 0.3, 0.3],    // 12
        [0.0, 0.3, 0.7],    // 13
    ];
    
    // Indices for triangles
    let indices = vec![
        // Bottom face
        0, 2, 1, 1, 2, 3, 8, 10, 9,
        // Top face
        4, 5, 6, 5, 7, 6, 11, 12, 13,
        // Shaft sides
        0, 4, 2, 4, 6, 2,  // Left
        1, 3, 5, 3, 7, 5,  // Right
        0, 1, 4, 1, 5, 4,  // Back
        // Arrowhead sides
        8, 11, 10, 11, 13, 10,  // Left
        9, 10, 12, 10, 13, 12,  // Right
        8, 9, 11, 9, 12, 11,    // Back
    ];
    
    let uvs: Vec<[f32; 2]> = vertices.iter().map(|_| [0.5, 0.5]).collect();
    
    Mesh::new(bevy::render::mesh::PrimitiveTopology::TriangleList, Default::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(bevy::render::mesh::Indices::U32(indices))
}

/// System to add visual feedback when hovering over move entries
pub(crate) fn style_move_hover(
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<MoveHistoryEntry>),
    >,
) {
    for (interaction, mut bg_color) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Hovered => {
                *bg_color = BackgroundColor(Color::srgba(0.3, 0.3, 0.4, 0.5));
            }
            Interaction::None => {
                *bg_color = BackgroundColor(Color::NONE);
            }
            _ => {}
        }
    }
}
