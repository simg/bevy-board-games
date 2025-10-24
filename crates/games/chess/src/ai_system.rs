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
    time: Res<Time>,
    mut game_res: ResMut<ChessGameResource>,
    mut ai_player: Option<ResMut<AIPlayer>>,
    mut move_events: EventWriter<board_games_core::events::MoveCompleted>,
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
            
            // Split the borrow to avoid conflict
            let ChessGameResource { game, state } = &mut *game_res;
            
            match game.make_move(state, &ai_move) {
                Ok(_) => {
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
