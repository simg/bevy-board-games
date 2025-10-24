use board_games_core::{BoardGame, Coordinate, GameError, Move, Player};
use serde::{Deserialize, Serialize};
use crate::pieces::{Piece, PieceType};

/// Chess game implementation
pub struct ChessGame {
    #[allow(dead_code)]
    board_size: i32,
}

impl ChessGame {
    pub fn new() -> Self {
        Self { board_size: 8 }
    }
}

impl Default for ChessGame {
    fn default() -> Self {
        Self::new()
    }
}

/// The state of a chess game
#[derive(Clone, Serialize, Deserialize)]
pub struct ChessState {
    pub board: Vec<Vec<Option<Piece>>>,
    pub current_player: Player,
    pub captured_pieces: Vec<Piece>,
    pub en_passant_target: Option<Coordinate>,
    pub halfmove_clock: u32, // For 50-move rule
    pub fullmove_number: u32,
    pub white_can_castle_kingside: bool,
    pub white_can_castle_queenside: bool,
    pub black_can_castle_kingside: bool,
    pub black_can_castle_queenside: bool,
}

impl ChessState {
    pub fn new() -> Self {
        let mut board = vec![vec![None; 8]; 8];
        
        // Setup starting position
        // Row 0 = White's back rank (Player Two)
        // Row 7 = Black's back rank (Player One)
        
        // White pieces (Player Two) - bottom
        board[0][0] = Some(Piece::new(Player::Two, PieceType::Rook));
        board[0][1] = Some(Piece::new(Player::Two, PieceType::Knight));
        board[0][2] = Some(Piece::new(Player::Two, PieceType::Bishop));
        board[0][3] = Some(Piece::new(Player::Two, PieceType::Queen));
        board[0][4] = Some(Piece::new(Player::Two, PieceType::King));
        board[0][5] = Some(Piece::new(Player::Two, PieceType::Bishop));
        board[0][6] = Some(Piece::new(Player::Two, PieceType::Knight));
        board[0][7] = Some(Piece::new(Player::Two, PieceType::Rook));
        
        for col in 0..8 {
            board[1][col] = Some(Piece::new(Player::Two, PieceType::Pawn));
        }
        
        // Black pieces (Player One) - top
        board[7][0] = Some(Piece::new(Player::One, PieceType::Rook));
        board[7][1] = Some(Piece::new(Player::One, PieceType::Knight));
        board[7][2] = Some(Piece::new(Player::One, PieceType::Bishop));
        board[7][3] = Some(Piece::new(Player::One, PieceType::Queen));
        board[7][4] = Some(Piece::new(Player::One, PieceType::King));
        board[7][5] = Some(Piece::new(Player::One, PieceType::Bishop));
        board[7][6] = Some(Piece::new(Player::One, PieceType::Knight));
        board[7][7] = Some(Piece::new(Player::One, PieceType::Rook));
        
        for col in 0..8 {
            board[6][col] = Some(Piece::new(Player::One, PieceType::Pawn));
        }
        
        Self {
            board,
            current_player: Player::Two, // White (Player Two) moves first
            captured_pieces: Vec::new(),
            en_passant_target: None,
            halfmove_clock: 0,
            fullmove_number: 1,
            white_can_castle_kingside: true,
            white_can_castle_queenside: true,
            black_can_castle_kingside: true,
            black_can_castle_queenside: true,
        }
    }
    
    pub fn get_piece(&self, coord: Coordinate) -> Option<Piece> {
        if coord.row >= 0 && coord.row < 8 && coord.col >= 0 && coord.col < 8 {
            self.board[coord.row as usize][coord.col as usize]
        } else {
            None
        }
    }
    
    pub fn set_piece(&mut self, coord: Coordinate, piece: Option<Piece>) {
        if coord.row >= 0 && coord.row < 8 && coord.col >= 0 && coord.col < 8 {
            self.board[coord.row as usize][coord.col as usize] = piece;
        }
    }
    
    pub fn is_valid_square(&self, coord: Coordinate) -> bool {
        coord.row >= 0 && coord.row < 8 && coord.col >= 0 && coord.col < 8
    }
    
    pub fn find_king(&self, player: Player) -> Option<Coordinate> {
        for row in 0..8 {
            for col in 0..8 {
                let coord = Coordinate::new(row, col);
                if let Some(piece) = self.get_piece(coord) {
                    if piece.player == player && piece.piece_type == PieceType::King {
                        return Some(coord);
                    }
                }
            }
        }
        None
    }
    
    /// Check if a square is under attack by the opponent
    pub fn is_square_attacked(&self, coord: Coordinate, by_player: Player) -> bool {
        // Check all opponent pieces to see if they can attack this square
        for row in 0..8 {
            for col in 0..8 {
                let pos = Coordinate::new(row, col);
                if let Some(piece) = self.get_piece(pos) {
                    if piece.player == by_player {
                        if self.can_piece_attack(pos, coord, piece) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
    
    /// Check if a piece at 'from' can attack the square 'to'
    fn can_piece_attack(&self, from: Coordinate, to: Coordinate, piece: Piece) -> bool {
        if from == to {
            return false;
        }
        
        let row_diff = to.row - from.row;
        let col_diff = to.col - from.col;
        
        match piece.piece_type {
            PieceType::Pawn => {
                let direction = if piece.player == Player::Two { 1 } else { -1 };
                // Pawns attack diagonally
                row_diff == direction && col_diff.abs() == 1
            }
            PieceType::Knight => {
                (row_diff.abs() == 2 && col_diff.abs() == 1) ||
                (row_diff.abs() == 1 && col_diff.abs() == 2)
            }
            PieceType::Bishop => {
                row_diff.abs() == col_diff.abs() && self.is_path_clear(from, to)
            }
            PieceType::Rook => {
                (row_diff == 0 || col_diff == 0) && self.is_path_clear(from, to)
            }
            PieceType::Queen => {
                (row_diff.abs() == col_diff.abs() || row_diff == 0 || col_diff == 0) &&
                self.is_path_clear(from, to)
            }
            PieceType::King => {
                row_diff.abs() <= 1 && col_diff.abs() <= 1
            }
        }
    }
    
    /// Check if the path between two squares is clear (no pieces in between)
    pub fn is_path_clear(&self, from: Coordinate, to: Coordinate) -> bool {
        let row_diff = to.row - from.row;
        let col_diff = to.col - from.col;
        
        let row_step = row_diff.signum();
        let col_step = col_diff.signum();
        
        let mut current = Coordinate::new(from.row + row_step, from.col + col_step);
        
        while current != to {
            if self.get_piece(current).is_some() {
                return false;
            }
            current.row += row_step;
            current.col += col_step;
        }
        
        true
    }
    
    /// Check if the current player is in check
    pub fn is_in_check(&self, player: Player) -> bool {
        if let Some(king_pos) = self.find_king(player) {
            let opponent = if player == Player::One { Player::Two } else { Player::One };
            self.is_square_attacked(king_pos, opponent)
        } else {
            false
        }
    }
    
    /// Get all valid moves for a specific player (used by AI for mobility calculation)
    pub fn get_all_valid_moves(&self, player: Player) -> Vec<Move> {
        // Create a temporary game instance to generate moves
        let game = ChessGame::new();
        
        // Create a temporary state with the specified player as current
        let mut temp_state = self.clone();
        temp_state.current_player = player;
        
        crate::moves::generate_all_moves(&game, &temp_state)
    }
}

impl Default for ChessState {
    fn default() -> Self {
        Self::new()
    }
}

impl BoardGame for ChessGame {
    type Position = Coordinate;
    type Move = Move;
    type GameState = ChessState;
    
    fn name(&self) -> &'static str {
        "Chess"
    }
    
    fn new_game(&self) -> Self::GameState {
        ChessState::new()
    }
    
    fn valid_moves(&self, state: &Self::GameState) -> Vec<Self::Move> {
        // This will be implemented in moves.rs
        crate::moves::generate_all_moves(self, state)
    }
    
    fn make_move(&self, state: &mut Self::GameState, mv: &Self::Move) -> Result<(), GameError> {
        // Validate the move
        let valid_moves = self.valid_moves(state);
        if !valid_moves.contains(mv) {
            return Err(GameError::InvalidMove);
        }
        
        // Execute the move
        crate::moves::execute_move(state, mv)
    }
    
    fn current_player(&self, state: &Self::GameState) -> Player {
        state.current_player
    }
    
    fn is_game_over(&self, state: &Self::GameState) -> bool {
        // Game is over if there are no valid moves (checkmate or stalemate)
        self.valid_moves(state).is_empty() ||
        // Or if 50-move rule applies
        state.halfmove_clock >= 100 // 50 full moves = 100 half moves
    }
    
    fn get_winner(&self, state: &Self::GameState) -> Option<Player> {
        if !self.is_game_over(state) {
            return None;
        }
        
        // If in check and no moves, it's checkmate
        if state.is_in_check(state.current_player) {
            Some(if state.current_player == Player::One { Player::Two } else { Player::One })
        } else {
            // Stalemate or 50-move rule - no winner
            None
        }
    }
}
