use bevy::prelude::*;

/// Component that animates a piece from one position to another
#[derive(Component)]
pub struct PieceAnimation {
    /// Starting position in world space
    pub start_pos: Vec3,
    /// Target position in world space
    pub target_pos: Vec3,
    /// Time elapsed since animation started
    pub elapsed: f32,
    /// Total duration of the animation
    pub duration: f32,
    /// Whether to play sound when animation completes
    pub play_sound: bool,
}

impl PieceAnimation {
    /// Create a new animation from current position to target
    pub fn new(start_pos: Vec3, target_pos: Vec3, duration: f32) -> Self {
        Self {
            start_pos,
            target_pos,
            elapsed: 0.0,
            duration,
            play_sound: true,
        }
    }
    
    /// Get the interpolated position at current time
    pub fn current_position(&self) -> Vec3 {
        let t = (self.elapsed / self.duration).clamp(0.0, 1.0);
        
        // Ease-in-out cubic for smooth acceleration and deceleration
        let t = if t < 0.5 {
            4.0 * t * t * t
        } else {
            1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
        };
        
        self.start_pos.lerp(self.target_pos, t)
    }
    
    /// Check if animation is complete
    pub fn is_complete(&self) -> bool {
        self.elapsed >= self.duration
    }
}

/// Resource to hold the piece movement sound
#[derive(Resource)]
pub struct PieceMoveSoundEffect {
    pub handle: Handle<AudioSource>,
}

/// Event sent when a piece animation completes
#[derive(Event)]
pub struct AnimationCompleted {
    pub entity: Entity,
}

/// Component to mark pieces that should be despawned after animation completes
#[derive(Component)]
pub struct CapturedPiece;

/// System to update piece animations
pub fn animate_pieces_system(
    mut commands: Commands,
    mut query: Query<(Entity, &mut Transform, &mut PieceAnimation)>,
    time: Res<Time>,
    mut animation_events: EventWriter<AnimationCompleted>,
    sound_effect: Option<Res<PieceMoveSoundEffect>>,
) {
    for (entity, mut transform, mut animation) in query.iter_mut() {
        animation.elapsed += time.delta_seconds();
        
        if animation.is_complete() {
            // Snap to final position
            transform.translation = animation.target_pos;
            
            // Play sound if enabled and available
            if animation.play_sound {
                if let Some(sound) = &sound_effect {
                    info!("Attempting to play piece movement sound with simplified API");
                    // Use the simplest possible audio spawn
                    commands.spawn(AudioBundle {
                        source: sound.handle.clone(),
                        ..default()
                    });
                } else {
                    warn!("Piece movement sound effect not loaded");
                }
            }
            
            // Remove animation component
            commands.entity(entity).remove::<PieceAnimation>();
            
            // Send completion event
            animation_events.send(AnimationCompleted { entity });
        } else {
            // Update position
            transform.translation = animation.current_position();
        }
    }
}

/// System to despawn captured pieces after all animations complete
pub fn despawn_captured_pieces_system(
    mut commands: Commands,
    captured_pieces: Query<Entity, With<CapturedPiece>>,
    animating_pieces: Query<&PieceAnimation>,
) {
    // Only despawn captured pieces if no animations are in progress
    if animating_pieces.is_empty() {
        for entity in captured_pieces.iter() {
            commands.entity(entity).despawn_recursive();
        }
    }
}

/// Helper to start an animation on a piece
pub fn start_piece_animation(
    commands: &mut Commands,
    entity: Entity,
    target_board_pos: Vec3,
    current_transform: &Transform,
    duration: f32,
) {
    let animation = PieceAnimation::new(
        current_transform.translation,
        target_board_pos,
        duration,
    );
    
    commands.entity(entity).insert(animation);
}
