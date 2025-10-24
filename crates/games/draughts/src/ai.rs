use board_games_core::{BoardGame, Coordinate, Move, Player};
use crate::{DraughtsGame, DraughtsState, Piece};
use std::cmp::{max, min};

/// AI difficulty levels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Easy,      // Depth 2, simple evaluation
    Medium,    // Depth 4, moderate evaluation
    Hard,      // Depth 6, advanced evaluation
}

impl Difficulty {
    pub fn search_depth(&self) -> i32 {
        match self {
            Difficulty::Easy => 2,
            Difficulty::Medium => 4,
            Difficulty::Hard => 6,
        }
    }
}

/// AI player for draughts using minimax with alpha-beta pruning
pub struct DraughtsAI {
    difficulty: Difficulty,
    player: Player,
}

impl DraughtsAI {
    pub fn new(player: Player, difficulty: Difficulty) -> Self {
        Self { player, difficulty }
    }

    pub fn player(&self) -> Player {
        self.player
    }

    /// Get the best move for the current position
    pub fn get_best_move(&self, game: &DraughtsGame, state: &DraughtsState) -> Option<Move> {
        let depth = self.difficulty.search_depth();
        let mut best_move = None;
        let mut best_score = i32::MIN;
        let alpha = i32::MIN;
        let beta = i32::MAX;

        let valid_moves = game.valid_moves(state);
        
        if valid_moves.is_empty() {
            return None;
        }

        // Evaluate each possible move
        for mv in valid_moves {
            let mut new_state = state.clone();
            if game.make_move(&mut new_state, &mv).is_ok() {
                let score = self.minimax(&new_state, game, depth - 1, alpha, beta, false);
                
                if score > best_score {
                    best_score = score;
                    best_move = Some(mv);
                }
            }
        }

        best_move
    }

    /// Minimax algorithm with alpha-beta pruning
    fn minimax(
        &self,
        state: &DraughtsState,
        game: &DraughtsGame,
        depth: i32,
        mut alpha: i32,
        mut beta: i32,
        maximizing: bool,
    ) -> i32 {
        // Terminal condition: depth reached or game over
        if depth == 0 || game.is_game_over(state) {
            return self.evaluate_position(state);
        }

        let valid_moves = game.valid_moves(state);
        
        if valid_moves.is_empty() {
            return self.evaluate_position(state);
        }

        if maximizing {
            let mut max_eval = i32::MIN;
            for mv in valid_moves {
                let mut new_state = state.clone();
                if game.make_move(&mut new_state, &mv).is_ok() {
                    let eval = self.minimax(&new_state, game, depth - 1, alpha, beta, false);
                    max_eval = max(max_eval, eval);
                    alpha = max(alpha, eval);
                    if beta <= alpha {
                        break; // Beta cutoff
                    }
                }
            }
            max_eval
        } else {
            let mut min_eval = i32::MAX;
            for mv in valid_moves {
                let mut new_state = state.clone();
                if game.make_move(&mut new_state, &mv).is_ok() {
                    let eval = self.minimax(&new_state, game, depth - 1, alpha, beta, true);
                    min_eval = min(min_eval, eval);
                    beta = min(beta, eval);
                    if beta <= alpha {
                        break; // Alpha cutoff
                    }
                }
            }
            min_eval
        }
    }

    /// Evaluate the current board position from the AI's perspective
    fn evaluate_position(&self, state: &DraughtsState) -> i32 {
        // Check for terminal states first
        let player_pieces = state.count_pieces(self.player);
        let opponent_pieces = state.count_pieces(self.player.other());

        if player_pieces == 0 {
            return -10000; // AI lost
        }
        if opponent_pieces == 0 {
            return 10000; // AI won
        }

        let mut score = 0;

        // Piece count evaluation
        let piece_value = match self.difficulty {
            Difficulty::Easy => 100,
            Difficulty::Medium => 100,
            Difficulty::Hard => 100,
        };

        let king_value = match self.difficulty {
            Difficulty::Easy => 150,
            Difficulty::Medium => 180,
            Difficulty::Hard => 200,
        };

        // Count pieces and evaluate positions
        for row in 0..8 {
            for col in 0..8 {
                let pos = Coordinate::new(row, col);
                if let Some(piece) = state.get_piece(pos) {
                    let mut piece_score = if piece.is_king {
                        king_value
                    } else {
                        piece_value
                    };

                    // Add positional bonuses based on difficulty
                    if self.difficulty != Difficulty::Easy {
                        piece_score += self.evaluate_piece_position(piece, pos);
                    }

                    // Add or subtract based on whose piece it is
                    if piece.player == self.player {
                        score += piece_score;
                    } else {
                        score -= piece_score;
                    }
                }
            }
        }

        // Advanced evaluation for higher difficulties
        if self.difficulty == Difficulty::Hard {
            score += self.evaluate_board_control(state);
            score += self.evaluate_piece_mobility(state);
        }

        score
    }

    /// Evaluate positional value of a piece
    fn evaluate_piece_position(&self, piece: Piece, pos: Coordinate) -> i32 {
        let mut bonus = 0;

        // King pieces don't need positional bonus
        if piece.is_king {
            return 0;
        }

        // Advancement bonus - pieces closer to promotion are more valuable
        let advancement = if piece.player == Player::One {
            pos.row
        } else {
            7 - pos.row
        };
        bonus += advancement * 2;

        // Center control bonus
        let center_distance = ((pos.row - 3).abs() + (pos.col - 3).abs()) as i32;
        bonus += (6 - center_distance) * 2;

        // Edge penalty - pieces on edges are more vulnerable
        if pos.col == 0 || pos.col == 7 {
            bonus -= 5;
        }

        // Back row protection bonus (for non-promoted pieces)
        let back_row = if piece.player == Player::One { 0 } else { 7 };
        if pos.row == back_row {
            bonus += 10;
        }

        bonus
    }

    /// Evaluate board control (for Hard difficulty)
    fn evaluate_board_control(&self, state: &DraughtsState) -> i32 {
        let mut control = 0;

        // Center control
        let center_squares = [
            Coordinate::new(3, 3),
            Coordinate::new(3, 4),
            Coordinate::new(4, 3),
            Coordinate::new(4, 4),
        ];

        for square in center_squares {
            if let Some(piece) = state.get_piece(square) {
                if piece.player == self.player {
                    control += 5;
                } else {
                    control -= 5;
                }
            }
        }

        control
    }

    /// Evaluate piece mobility (for Hard difficulty)
    fn evaluate_piece_mobility(&self, state: &DraughtsState) -> i32 {
        let mut mobility = 0;

        for row in 0..8 {
            for col in 0..8 {
                let pos = Coordinate::new(row, col);
                if let Some(piece) = state.get_piece(pos) {
                    let move_count = self.count_possible_moves(state, pos, piece);
                    
                    if piece.player == self.player {
                        mobility += move_count;
                    } else {
                        mobility -= move_count;
                    }
                }
            }
        }

        mobility
    }

    /// Count possible moves for a piece (simplified)
    fn count_possible_moves(&self, state: &DraughtsState, pos: Coordinate, piece: Piece) -> i32 {
        let mut count = 0;

        let directions = if piece.is_king {
            vec![(-1, -1), (-1, 1), (1, -1), (1, 1)]
        } else if piece.player == Player::One {
            vec![(1, -1), (1, 1)]
        } else {
            vec![(-1, -1), (-1, 1)]
        };

        for (dr, dc) in directions {
            let new_pos = Coordinate::new(pos.row + dr, pos.col + dc);
            
            // Check normal move
            if state.is_valid_square(new_pos) && state.get_piece(new_pos).is_none() {
                count += 1;
            }

            // Check capture move
            let jump_over = Coordinate::new(pos.row + dr, pos.col + dc);
            let land_on = Coordinate::new(pos.row + dr * 2, pos.col + dc * 2);
            
            if state.is_valid_square(jump_over) && state.is_valid_square(land_on) {
                if let Some(jumped_piece) = state.get_piece(jump_over) {
                    if jumped_piece.player != piece.player && state.get_piece(land_on).is_none() {
                        count += 2; // Captures are worth more
                    }
                }
            }
        }

        count
    }

    /// Change the AI's difficulty
    pub fn set_difficulty(&mut self, difficulty: Difficulty) {
        self.difficulty = difficulty;
    }

    /// Get current difficulty
    pub fn difficulty(&self) -> Difficulty {
        self.difficulty
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use board_games_core::BoardGame;

    #[test]
    fn test_ai_finds_winning_move() {
        let game = DraughtsGame::new();
        let mut state = DraughtsState::new();
        
        // Set up a simple position where AI can capture
        state.board = vec![vec![None; 8]; 8];
        state.set_piece(Coordinate::new(2, 2), Some(Piece::new(Player::Two)));
        state.set_piece(Coordinate::new(3, 3), Some(Piece::new(Player::One)));
        state.current_player = Player::Two;

        let ai = DraughtsAI::new(Player::Two, Difficulty::Easy);
        let best_move = ai.get_best_move(&game, &state);

        assert!(best_move.is_some());
        let mv = best_move.unwrap();
        assert_eq!(mv.from, Coordinate::new(2, 2));
        assert_eq!(mv.to, Coordinate::new(4, 4));
        assert_eq!(mv.captured.len(), 1);
    }

    #[test]
    fn test_ai_prefers_king() {
        let game = DraughtsGame::new();
        let ai = DraughtsAI::new(Player::One, Difficulty::Medium);
        
        let mut state = DraughtsState::new();
        state.board = vec![vec![None; 8]; 8];
        
        // AI has a regular piece and a king
        state.set_piece(Coordinate::new(3, 3), Some(Piece::new(Player::One)));
        state.set_piece(Coordinate::new(5, 5), Some(Piece::new_king(Player::One)));
        
        let score = ai.evaluate_position(&state);
        assert!(score > 0); // Should favor having a king
    }
}
