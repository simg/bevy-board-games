// 3D rendering utilities for draughts pieces and board
use bevy::prelude::*;

pub struct DraughtsRenderPlugin;

impl Plugin for DraughtsRenderPlugin {
    fn build(&self, app: &mut App) {
        // Additional rendering systems can be added here
        app.add_systems(Update, animate_selected_pieces);
    }
}

fn animate_selected_pieces(
    time: Res<Time>,
    mut query: Query<&mut Transform, With<crate::plugin::DraughtsPieceEntity>>,
) {
    // Add subtle animation to selected pieces
    for mut transform in query.iter_mut() {
        // Slight bobbing animation
        let y_offset = (time.elapsed_seconds() * 2.0).sin() * 0.02;
        transform.translation.y = 0.3 + y_offset;
    }
}