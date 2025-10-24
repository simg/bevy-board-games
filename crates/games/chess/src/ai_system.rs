use bevy::prelude::*;
use board_games_core::{BoardGame, Player};
use crate::ai::{ChessAI, Difficulty};
use crate::plugin::ChessGameResource;

/// Resource to control AI behavior
#[derive(Resource)]
pub struct AIPlayer {
    pub ai: ChessAI,
    pub enabled: bool,
    pub thinking_time: Timer,
    pub pending_move: Option<board_games_core::Move>,
}

impl AIPlayer {
    pub fn new(player: Player, difficulty: Difficulty) -> Self {
        Self {
            ai: ChessAI::new(player, difficulty),
            enabled: true,
            thinking_time: Timer::from_seconds(0.8, TimerMode::Once),
            pending_move: None,
        }
    }

    pub fn with_delay(player: Player, difficulty: Difficulty, delay_seconds: f32) -> Self {
        Self {
            ai: ChessAI::new(player, difficulty),
            enabled: true,
            thinking_time: Timer::from_seconds(delay_seconds, TimerMode::Once),
            pending_move: None,
        }
    }

    pub fn set_difficulty(&mut self, difficulty: Difficulty) {
        self.ai.set_difficulty(difficulty);
    }

    pub fn player(&self) -> Player {
        self.ai.player()
    }
}

/// System to trigger AI thinking when it's their turn
pub fn ai_think_system(
    game_res: Res<ChessGameResource>,
    mut ai_player: Option<ResMut<AIPlayer>>,
) {
    // Skip if AI is not enabled (no AIPlayer resource)
    let Some(mut ai_player) = ai_player else {
        return;
    };
    
    // Only think if AI is enabled and it's their turn
    if !ai_player.enabled {
        return;
    }

    if game_res.state.current_player != ai_player.player() {
        return;
    }

    // Don't recalculate if we already have a pending move
    if ai_player.pending_move.is_some() {
        return;
    }

    // Check if game is over
    if game_res.game.is_game_over(&game_res.state) {
        return;
    }

    // Calculate best move
    info!("AI ({:?}) is thinking...", ai_player.player());
    if let Some(best_move) = ai_player.ai.get_best_move(&game_res.game, &game_res.state) {
        info!("AI found move: {:?} to {:?}", best_move.from, best_move.to);
        ai_player.pending_move = Some(best_move);
        ai_player.thinking_time.reset();
    } else {
        warn!("AI has no valid moves");
    }
}

/// System to execute AI moves after thinking time
pub fn ai_execute_move_system(
    mut commands: Commands,
    time: Res<Time>,
    mut game_res: ResMut<ChessGameResource>,
    mut ai_player: Option<ResMut<AIPlayer>>,
    mut move_events: EventWriter<board_games_core::events::MoveCompleted>,
    mut pieces: Query<(Entity, &mut crate::plugin::ChessPieceEntity, &Transform)>,
) {
    // Skip if AI is not enabled (no AIPlayer resource)
    let Some(mut ai_player) = ai_player else {
        return;
    };
    
    if !ai_player.enabled {
        return;
    }

    // Tick the thinking timer
    ai_player.thinking_time.tick(time.delta());

    // Execute move once timer completes
    if ai_player.thinking_time.finished() {
        if let Some(ai_move) = ai_player.pending_move.take() {
            let player = ai_player.player();
            
            // Capture piece type information BEFORE the move
            let captured_piece_type = game_res.state.get_piece(ai_move.to).map(|p| p.piece_type);
            
            // Find the piece entity that's moving and mark any captured piece
            let mut moving_piece_info: Option<(Entity, Transform)> = None;
            let mut captured_entity: Option<Entity> = None;
            
            for (entity, piece, transform) in pieces.iter() {
                if piece.position == ai_move.from {
                    moving_piece_info = Some((entity, *transform));
                } else if piece.position == ai_move.to {
                    captured_entity = Some(entity);
                }
            }
            
            // Mark captured piece for delayed removal (after animation)
            if let Some(entity) = captured_entity {
                commands.entity(entity).insert(board_games_core::CapturedPiece);
            }
            
            // Split the borrow to avoid conflict
            let ChessGameResource { game, state } = &mut *game_res;
            
            match game.make_move(state, &ai_move) {
                Ok(_) => {
                    // Start animation if we found the piece
                    if let Some((entity, current_transform)) = moving_piece_info {
                        let target_x = ai_move.to.col as f32 + 0.5;
                        let target_z = ai_move.to.row as f32 + 0.5;
                        let target_pos = Vec3::new(target_x, current_transform.translation.y, target_z);
                        
                        // Update the piece's logical position immediately
                        if let Ok((_, mut piece_entity, _)) = pieces.get_mut(entity) {
                            piece_entity.position = ai_move.to;
                        }
                        
                        // Create and insert the animation
                        let animation = board_games_core::create_piece_animation(target_pos, &current_transform, 0.3);
                        commands.entity(entity).insert(animation);
                    }
                    
                    // Store captured piece info in a resource for move history
                    if captured_piece_type.is_some() {
                        commands.insert_resource(crate::move_history::LastCapturedPiece {
                            piece_type: captured_piece_type,
                        });
                    }
                    
                    // Broadcast move event for UI updates
                    move_events.send(board_games_core::events::MoveCompleted {
                        player,
                        mv: ai_move.clone(),
                    });
                    
                    info!("AI ({:?}) moved from {:?} to {:?}", 
                          player, ai_move.from, ai_move.to);
                }
                Err(e) => {
                    error!("AI move failed: {:?}", e);
                }
            }
        }
    }
}

/// Component to mark pieces that should be AI-controlled
#[derive(Component)]
pub struct AIControlled;

/// System set for AI systems
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum AISystemSet {
    Think,
    Execute,
}

/// Plugin to add AI functionality
pub struct AIPlugin {
    pub player: Player,
    pub difficulty: Difficulty,
    pub delay_seconds: f32,
}

impl Default for AIPlugin {
    fn default() -> Self {
        Self {
            player: Player::One,
            difficulty: Difficulty::Medium,
            delay_seconds: 0.8,
        }
    }
}

impl Plugin for AIPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AIPlayer::with_delay(
            self.player,
            self.difficulty,
            self.delay_seconds,
        ))
        .configure_sets(
            Update,
            (AISystemSet::Think, AISystemSet::Execute).chain(),
        )
        .add_systems(
            Update,
            ai_think_system.in_set(AISystemSet::Think),
        )
        .add_systems(
            Update,
            ai_execute_move_system.in_set(AISystemSet::Execute),
        );
    }
}

/// Helper function to create an AI opponent configuration
pub fn create_ai_opponent(player: Player, difficulty: Difficulty) -> AIPlugin {
    AIPlugin {
        player,
        difficulty,
        delay_seconds: 0.8,
    }
}

/// Helper function to toggle AI on/off
pub fn toggle_ai(mut ai_player: ResMut<AIPlayer>) {
    ai_player.enabled = !ai_player.enabled;
    info!("AI {}", if ai_player.enabled { "enabled" } else { "disabled" });
}

/// Helper function to change AI difficulty
pub fn set_ai_difficulty(mut ai_player: ResMut<AIPlayer>, difficulty: Difficulty) {
    ai_player.set_difficulty(difficulty);
    info!("AI difficulty set to {:?}", difficulty);
}
