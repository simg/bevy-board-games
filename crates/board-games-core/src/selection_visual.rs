use bevy::prelude::*;
use crate::{Coordinate, SelectionState};

/// Component marking a visual highlight on a board square
#[derive(Component)]
pub struct SquareHighlight {
    pub highlight_type: SelectionHighlightType,
    pub position: Coordinate,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SelectionHighlightType {
    Selected,
    ValidMove,
    Hover,
}

/// Resource containing materials for different highlight types
#[derive(Resource)]
pub struct HighlightMaterials {
    pub selected: Handle<StandardMaterial>,
    pub valid_move: Handle<StandardMaterial>,
    pub hover: Handle<StandardMaterial>,
    pub mesh: Handle<Mesh>,
}

/// System to update visual highlights based on selection state
pub fn update_selection_highlights(
    mut commands: Commands,
    selection_state: Res<SelectionState>,
    highlight_query: Query<(Entity, &SquareHighlight)>,
    materials: Res<HighlightMaterials>,
) {
    if !selection_state.is_changed() {
        return;
    }
    
    // Remove only non-hover highlights
    for (entity, highlight) in highlight_query.iter() {
        if highlight.highlight_type != SelectionHighlightType::Hover {
            commands.entity(entity).despawn();
        }
    }
    
    // Add highlight for selected piece
    if let Some(selected_pos) = selection_state.selected_position {
        spawn_highlight(
            &mut commands,
            selected_pos,
            SelectionHighlightType::Selected,
            &materials,
        );
    }
    
    // Add highlights for valid moves
    for &valid_move in &selection_state.valid_moves {
        spawn_highlight(
            &mut commands,
            valid_move,
            SelectionHighlightType::ValidMove,
            &materials,
        );
    }
}

/// System to update hover highlight
pub fn update_hover_highlight(
    mut commands: Commands,
    selection_state: Res<SelectionState>,
    hover_query: Query<(Entity, &SquareHighlight)>,
    materials: Res<HighlightMaterials>,
) {
    // This runs every frame to track hover, so check if hover changed
    if !selection_state.is_changed() {
        return;
    }
    
    // Remove existing hover highlights only
    for (entity, highlight) in hover_query.iter() {
        if highlight.highlight_type == SelectionHighlightType::Hover {
            commands.entity(entity).despawn();
        }
    }
    
    // Add hover highlight if hovering over a valid position
    if let Some(hovered_pos) = selection_state.hovered_position {
        // Only show hover if it's not already highlighted
        if selection_state.selected_position != Some(hovered_pos) 
            && !selection_state.is_valid_move(hovered_pos) 
        {
            spawn_highlight(
                &mut commands,
                hovered_pos,
                SelectionHighlightType::Hover,
                &materials,
            );
        }
    }
}

/// Spawn a highlight entity at the specified position
fn spawn_highlight(
    commands: &mut Commands,
    position: Coordinate,
    highlight_type: SelectionHighlightType,
    materials: &HighlightMaterials,
) {
    let material = match highlight_type {
        SelectionHighlightType::Selected => materials.selected.clone(),
        SelectionHighlightType::ValidMove => materials.valid_move.clone(),
        SelectionHighlightType::Hover => materials.hover.clone(),
    };
    
    let y_offset = match highlight_type {
        SelectionHighlightType::Selected => 0.11,
        SelectionHighlightType::ValidMove => 0.12,
        SelectionHighlightType::Hover => 0.10,
    };
    
    commands.spawn((
        PbrBundle {
            mesh: materials.mesh.clone(),
            material,
            transform: Transform::from_xyz(
                position.col as f32 + 0.5,
                y_offset,
                position.row as f32 + 0.5,
            ),
            ..default()
        },
        SquareHighlight {
            highlight_type,
            position,
        },
    ));
}

/// Setup system to create highlight materials
pub fn setup_highlight_materials(
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let selected_material = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.8, 0.0, 0.6), // Yellow with transparency
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    
    let valid_move_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.0, 0.8, 0.2, 0.5), // Green with transparency
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    
    let hover_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.2, 0.5, 1.0, 0.3), // Blue with transparency
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    
    // Create a thin flat box for highlights
    let highlight_mesh = meshes.add(Cuboid::new(0.9, 0.02, 0.9));
    
    commands.insert_resource(HighlightMaterials {
        selected: selected_material,
        valid_move: valid_move_material,
        hover: hover_material,
        mesh: highlight_mesh,
    });
}

/// Plugin for selection visual feedback
pub struct SelectionVisualPlugin;

impl Plugin for SelectionVisualPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, setup_highlight_materials)
            .add_systems(Update, (
                update_selection_highlights,
                update_hover_highlight,
            ));
    }
}
