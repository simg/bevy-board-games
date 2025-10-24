use board_games_core::{BoardGame, Coordinate, Move, Player};
use crate::{ChessGame, ChessState};
use crate::pieces::{Piece, PieceType};
use std::cmp::{max, min};

/// AI difficulty levels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Easy,      // Depth 2, basic evaluation
    Medium,    // Depth 3, moderate evaluation with positional awareness
    Hard,      // Depth 4, advanced evaluation with tactics
}

impl Difficulty {
    pub fn search_depth(&self) -> i32 {
        match self {
            Difficulty::Easy => 2,
            Difficulty::Medium => 3,
            Difficulty::Hard => 4,
        }
    }
}

/// AI player for chess using minimax with alpha-beta pruning
pub struct ChessAI {
    difficulty: Difficulty,
    player: Player,
}

impl ChessAI {
    pub fn new(player: Player, difficulty: Difficulty) -> Self {
        Self { player, difficulty }
    }

    pub fn player(&self) -> Player {
        self.player
    }

    /// Get the best move for the current position
    pub fn get_best_move(&self, game: &ChessGame, state: &ChessState) -> Option<Move> {
        let depth = self.difficulty.search_depth();
        let mut best_move = None;
        let mut best_score = i32::MIN;
        let alpha = i32::MIN;
        let beta = i32::MAX;

        let valid_moves = game.valid_moves(state);
        
        if valid_moves.is_empty() {
            return None;
        }

        // Move ordering: prioritize captures and checks for better pruning
        let ordered_moves = self.order_moves(state, valid_moves);

        // Evaluate each possible move
        for mv in ordered_moves {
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
        state: &ChessState,
        game: &ChessGame,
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

    /// Order moves to improve alpha-beta pruning efficiency
    fn order_moves(&self, state: &ChessState, mut moves: Vec<Move>) -> Vec<Move> {
        // Simple move ordering: captures first, then other moves
        moves.sort_by_key(|mv| {
            let mut score = 0;
            
            // Prioritize captures (most valuable victim - least valuable attacker)
            if !mv.captured.is_empty() {
                if let Some(target) = state.get_piece(mv.to) {
                    score += self.piece_value(target.piece_type) * 10;
                }
                if let Some(attacker) = state.get_piece(mv.from) {
                    score -= self.piece_value(attacker.piece_type);
                }
            }
            
            -score // Negative for descending order
        });
        
        moves
    }

    /// Evaluate the current board position from the AI's perspective
    fn evaluate_position(&self, state: &ChessState) -> i32 {
        // Check for checkmate and stalemate
        if state.is_in_check(self.player) && state.get_all_valid_moves(self.player).is_empty() {
            return -100000; // AI is checkmated
        }
        if state.is_in_check(self.player.other()) && state.get_all_valid_moves(self.player.other()).is_empty() {
            return 100000; // Opponent is checkmated
        }

        let mut score = 0;

        // Material evaluation
        score += self.evaluate_material(state);

        // Positional evaluation (based on difficulty)
        if self.difficulty != Difficulty::Easy {
            score += self.evaluate_position_tables(state);
        }

        // Advanced evaluation for higher difficulties
        if self.difficulty == Difficulty::Hard {
            score += self.evaluate_king_safety(state);
            score += self.evaluate_pawn_structure(state);
            score += self.evaluate_mobility(state);
        }

        score
    }

    /// Evaluate material balance
    fn evaluate_material(&self, state: &ChessState) -> i32 {
        let mut score = 0;

        for row in 0..8 {
            for col in 0..8 {
                let pos = Coordinate::new(row, col);
                if let Some(piece) = state.get_piece(pos) {
                    let value = self.piece_value(piece.piece_type);
                    
                    if piece.player == self.player {
                        score += value;
                    } else {
                        score -= value;
                    }
                }
            }
        }

        score
    }

    /// Get the value of a piece type
    fn piece_value(&self, piece_type: PieceType) -> i32 {
        match piece_type {
            PieceType::Pawn => 100,
            PieceType::Knight => 320,
            PieceType::Bishop => 330,
            PieceType::Rook => 500,
            PieceType::Queen => 900,
            PieceType::King => 20000,
        }
    }

    /// Evaluate piece positions using piece-square tables
    fn evaluate_position_tables(&self, state: &ChessState) -> i32 {
        let mut score = 0;

        for row in 0..8 {
            for col in 0..8 {
                let pos = Coordinate::new(row, col);
                if let Some(piece) = state.get_piece(pos) {
                    let positional_value = self.get_positional_value(piece, pos);
                    
                    if piece.player == self.player {
                        score += positional_value;
                    } else {
                        score -= positional_value;
                    }
                }
            }
        }

        score
    }

    /// Get positional value for a piece at a specific square
    fn get_positional_value(&self, piece: Piece, pos: Coordinate) -> i32 {
        // Adjust row based on player perspective (white plays from bottom, black from top)
        let row = if piece.player == Player::Two {
            pos.row
        } else {
            7 - pos.row
        };
        let col = pos.col;

        match piece.piece_type {
            PieceType::Pawn => Self::pawn_table(row, col),
            PieceType::Knight => Self::knight_table(row, col),
            PieceType::Bishop => Self::bishop_table(row, col),
            PieceType::Rook => Self::rook_table(row, col),
            PieceType::Queen => Self::queen_table(row, col),
            PieceType::King => Self::king_table(row, col),
        }
    }

    // Piece-square tables (simplified)
    fn pawn_table(row: i32, col: i32) -> i32 {
        let table = [
            [0,  0,  0,  0,  0,  0,  0,  0],
            [50, 50, 50, 50, 50, 50, 50, 50],
            [10, 10, 20, 30, 30, 20, 10, 10],
            [5,  5, 10, 25, 25, 10,  5,  5],
            [0,  0,  0, 20, 20,  0,  0,  0],
            [5, -5,-10,  0,  0,-10, -5,  5],
            [5, 10, 10,-20,-20, 10, 10,  5],
            [0,  0,  0,  0,  0,  0,  0,  0],
        ];
        table[row as usize][col as usize]
    }

    fn knight_table(row: i32, col: i32) -> i32 {
        let table = [
            [-50,-40,-30,-30,-30,-30,-40,-50],
            [-40,-20,  0,  0,  0,  0,-20,-40],
            [-30,  0, 10, 15, 15, 10,  0,-30],
            [-30,  5, 15, 20, 20, 15,  5,-30],
            [-30,  0, 15, 20, 20, 15,  0,-30],
            [-30,  5, 10, 15, 15, 10,  5,-30],
            [-40,-20,  0,  5,  5,  0,-20,-40],
            [-50,-40,-30,-30,-30,-30,-40,-50],
        ];
        table[row as usize][col as usize]
    }

    fn bishop_table(row: i32, col: i32) -> i32 {
        let table = [
            [-20,-10,-10,-10,-10,-10,-10,-20],
            [-10,  0,  0,  0,  0,  0,  0,-10],
            [-10,  0,  5, 10, 10,  5,  0,-10],
            [-10,  5,  5, 10, 10,  5,  5,-10],
            [-10,  0, 10, 10, 10, 10,  0,-10],
            [-10, 10, 10, 10, 10, 10, 10,-10],
            [-10,  5,  0,  0,  0,  0,  5,-10],
            [-20,-10,-10,-10,-10,-10,-10,-20],
        ];
        table[row as usize][col as usize]
    }

    fn rook_table(row: i32, col: i32) -> i32 {
        let table = [
            [0,  0,  0,  0,  0,  0,  0,  0],
            [5, 10, 10, 10, 10, 10, 10,  5],
            [-5,  0,  0,  0,  0,  0,  0, -5],
            [-5,  0,  0,  0,  0,  0,  0, -5],
            [-5,  0,  0,  0,  0,  0,  0, -5],
            [-5,  0,  0,  0,  0,  0,  0, -5],
            [-5,  0,  0,  0,  0,  0,  0, -5],
            [0,  0,  0,  5,  5,  0,  0,  0],
        ];
        table[row as usize][col as usize]
    }

    fn queen_table(row: i32, col: i32) -> i32 {
        let table = [
            [-20,-10,-10, -5, -5,-10,-10,-20],
            [-10,  0,  0,  0,  0,  0,  0,-10],
            [-10,  0,  5,  5,  5,  5,  0,-10],
            [ -5,  0,  5,  5,  5,  5,  0, -5],
            [  0,  0,  5,  5,  5,  5,  0, -5],
            [-10,  5,  5,  5,  5,  5,  0,-10],
            [-10,  0,  5,  0,  0,  0,  0,-10],
            [-20,-10,-10, -5, -5,-10,-10,-20],
        ];
        table[row as usize][col as usize]
    }

    fn king_table(row: i32, col: i32) -> i32 {
        let table = [
            [-30,-40,-40,-50,-50,-40,-40,-30],
            [-30,-40,-40,-50,-50,-40,-40,-30],
            [-30,-40,-40,-50,-50,-40,-40,-30],
            [-30,-40,-40,-50,-50,-40,-40,-30],
            [-20,-30,-30,-40,-40,-30,-30,-20],
            [-10,-20,-20,-20,-20,-20,-20,-10],
            [ 20, 20,  0,  0,  0,  0, 20, 20],
            [ 20, 30, 10,  0,  0, 10, 30, 20],
        ];
        table[row as usize][col as usize]
    }

    /// Evaluate king safety
    fn evaluate_king_safety(&self, state: &ChessState) -> i32 {
        let mut score = 0;

        // Evaluate AI's king safety
        if let Some(king_pos) = state.find_king(self.player) {
            score += self.king_safety_score(state, king_pos, self.player);
        }

        // Evaluate opponent's king safety (subtract from score)
        if let Some(king_pos) = state.find_king(self.player.other()) {
            score -= self.king_safety_score(state, king_pos, self.player.other());
        }

        score
    }

    fn king_safety_score(&self, state: &ChessState, king_pos: Coordinate, player: Player) -> i32 {
        let mut safety = 0;

        // Check for pawn shield
        let direction = if player == Player::Two { 1 } else { -1 };
        for col_offset in -1..=1 {
            let shield_pos = Coordinate::new(king_pos.row + direction, king_pos.col + col_offset);
            if state.is_valid_square(shield_pos) {
                if let Some(piece) = state.get_piece(shield_pos) {
                    if piece.player == player && piece.piece_type == PieceType::Pawn {
                        safety += 10;
                    }
                }
            }
        }

        // Penalty for being in check
        if state.is_in_check(player) {
            safety -= 50;
        }

        safety
    }

    /// Evaluate pawn structure
    fn evaluate_pawn_structure(&self, state: &ChessState) -> i32 {
        let mut score = 0;

        for col in 0..8 {
            let ai_pawns = self.count_pawns_in_file(state, col, self.player);
            let opp_pawns = self.count_pawns_in_file(state, col, self.player.other());

            // Penalty for doubled pawns
            if ai_pawns > 1 {
                score -= (ai_pawns - 1) * 10;
            }
            if opp_pawns > 1 {
                score += (opp_pawns - 1) * 10;
            }

            // Bonus for passed pawns (simplified check)
            if ai_pawns > 0 && opp_pawns == 0 {
                score += 20;
            }
            if opp_pawns > 0 && ai_pawns == 0 {
                score -= 20;
            }
        }

        score
    }

    fn count_pawns_in_file(&self, state: &ChessState, col: i32, player: Player) -> i32 {
        let mut count = 0;
        for row in 0..8 {
            if let Some(piece) = state.get_piece(Coordinate::new(row, col)) {
                if piece.player == player && piece.piece_type == PieceType::Pawn {
                    count += 1;
                }
            }
        }
        count
    }

    /// Evaluate piece mobility
    fn evaluate_mobility(&self, state: &ChessState) -> i32 {
        let ai_moves = state.get_all_valid_moves(self.player).len() as i32;
        let opp_moves = state.get_all_valid_moves(self.player.other()).len() as i32;
        
        (ai_moves - opp_moves) * 2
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

    #[test]
    fn test_ai_initialization() {
        let ai = ChessAI::new(Player::One, Difficulty::Medium);
        assert_eq!(ai.player(), Player::One);
        assert_eq!(ai.difficulty(), Difficulty::Medium);
    }

    #[test]
    fn test_piece_values() {
        let ai = ChessAI::new(Player::One, Difficulty::Easy);
        assert_eq!(ai.piece_value(PieceType::Pawn), 100);
        assert_eq!(ai.piece_value(PieceType::Knight), 320);
        assert_eq!(ai.piece_value(PieceType::Bishop), 330);
        assert_eq!(ai.piece_value(PieceType::Rook), 500);
        assert_eq!(ai.piece_value(PieceType::Queen), 900);
        assert_eq!(ai.piece_value(PieceType::King), 20000);
    }

    #[test]
    fn test_difficulty_depths() {
        assert_eq!(Difficulty::Easy.search_depth(), 2);
        assert_eq!(Difficulty::Medium.search_depth(), 3);
        assert_eq!(Difficulty::Hard.search_depth(), 4);
    }
}
