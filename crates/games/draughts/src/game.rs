use board_games_core::{BoardGame, Coordinate, GameError, Move, Player};
use serde::{Deserialize, Serialize};

/// Draughts game implementation
pub struct DraughtsGame {
    #[allow(dead_code)]
    board_size: i32,
}

impl DraughtsGame {
    pub fn new() -> Self {
        Self { board_size: 8 }
    }
}

impl Default for DraughtsGame {
    fn default() -> Self {
        Self::new()
    }
}

/// The state of a draughts game
#[derive(Clone, Serialize, Deserialize)]
pub struct DraughtsState {
    pub board: Vec<Vec<Option<Piece>>>,
    pub current_player: Player,
    pub captured_pieces: Vec<Piece>,
    pub must_continue_capture: Option<Coordinate>,
}

/// A draughts piece
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Piece {
    pub player: Player,
    pub is_king: bool,
}

impl Piece {
    pub fn new(player: Player) -> Self {
        Self {
            player,
            is_king: false,
        }
    }
    
    pub fn new_king(player: Player) -> Self {
        Self {
            player,
            is_king: true,
        }
    }
}

impl DraughtsState {
    pub fn new() -> Self {
        let mut board = vec![vec![None; 8]; 8];
        
        // Setup starting position - pieces on dark squares only
        // Player One starts at top (rows 0-2)
        for row in 0..3 {
            for col in 0..8 {
                if (row + col) % 2 == 1 {
                    board[row][col] = Some(Piece::new(Player::One));
                }
            }
        }
        
        // Player Two starts at bottom (rows 5-7)
        for row in 5..8 {
            for col in 0..8 {
                if (row + col) % 2 == 1 {
                    board[row][col] = Some(Piece::new(Player::Two));
                }
            }
        }
        
        Self {
            board,
            current_player: Player::One,
            captured_pieces: Vec::new(),
            must_continue_capture: None,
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
    
    pub fn is_dark_square(&self, coord: Coordinate) -> bool {
        (coord.row + coord.col) % 2 == 1
    }
    
    pub fn count_pieces(&self, player: Player) -> usize {
        self.board.iter().flatten()
            .filter(|p| p.map(|piece| piece.player == player).unwrap_or(false))
            .count()
    }
}

impl Default for DraughtsState {
    fn default() -> Self {
        Self::new()
    }
}

impl BoardGame for DraughtsGame {
    type Position = Coordinate;
    type Move = Move;
    type GameState = DraughtsState;
    
    fn name(&self) -> &'static str {
        "Draughts"
    }
    
    fn new_game(&self) -> Self::GameState {
        DraughtsState::new()
    }
    
    fn valid_moves(&self, state: &Self::GameState) -> Vec<Self::Move> {
        let mut moves = Vec::new();
        
        // If we must continue a capture sequence, only allow moves from that piece
        if let Some(capture_pos) = state.must_continue_capture {
            return self.get_capture_moves(state, capture_pos);
        }
        
        // Otherwise, check all pieces for the current player
        for row in 0..8 {
            for col in 0..8 {
                let pos = Coordinate::new(row, col);
                if let Some(piece) = state.get_piece(pos) {
                    if piece.player == state.current_player {
                        let piece_moves = self.get_piece_moves(state, pos);
                        moves.extend(piece_moves);
                    }
                }
            }
        }
        
        // If there are any capture moves available, captures are mandatory
        let capture_moves: Vec<_> = moves.iter()
            .filter(|m| !m.captured.is_empty())
            .cloned()
            .collect();
        
        if !capture_moves.is_empty() {
            capture_moves
        } else {
            moves
        }
    }
    
    fn make_move(&self, state: &mut Self::GameState, mv: &Self::Move) -> Result<(), GameError> {
        // Validate the move
        let valid_moves = self.valid_moves(state);
        if !valid_moves.contains(mv) {
            return Err(GameError::InvalidMove);
        }
        
        // Get the piece and remove it from the starting position
        let piece = state.get_piece(mv.from).ok_or(GameError::InvalidMove)?;
        state.set_piece(mv.from, None);
        
        // Check if piece should be promoted to king
        let mut final_piece = piece;
        let promotion_row = if piece.player == Player::One { 7 } else { 0 };
        if mv.to.row == promotion_row {
            final_piece.is_king = true;
        }
        
        // Place piece at destination
        state.set_piece(mv.to, Some(final_piece));
        
        // Remove captured pieces
        for captured_pos in &mv.captured {
            if let Some(captured_piece) = state.get_piece(*captured_pos) {
                state.captured_pieces.push(captured_piece);
                state.set_piece(*captured_pos, None);
            }
        }
        
        // Check if this piece can make another capture (multi-jump)
        if !mv.captured.is_empty() {
            let additional_captures = self.get_capture_moves(state, mv.to);
            if !additional_captures.is_empty() {
                state.must_continue_capture = Some(mv.to);
                return Ok(()); // Don't switch players yet
            }
        }
        
        // Move is complete, switch players
        state.must_continue_capture = None;
        state.current_player = state.current_player.other();
        
        Ok(())
    }
    
    fn is_game_over(&self, state: &Self::GameState) -> bool {
        // Game is over if a player has no pieces or no valid moves
        let player_one_pieces = state.count_pieces(Player::One);
        let player_two_pieces = state.count_pieces(Player::Two);
        
        if player_one_pieces == 0 || player_two_pieces == 0 {
            return true;
        }
        
        // Check if current player has any valid moves
        self.valid_moves(state).is_empty()
    }
    
    fn get_winner(&self, state: &Self::GameState) -> Option<Player> {
        if !self.is_game_over(state) {
            return None;
        }
        
        let player_one_pieces = state.count_pieces(Player::One);
        let player_two_pieces = state.count_pieces(Player::Two);
        
        if player_one_pieces == 0 {
            Some(Player::Two)
        } else if player_two_pieces == 0 {
            Some(Player::One)
        } else if self.valid_moves(state).is_empty() {
            // Current player has no moves, so they lose
            Some(state.current_player.other())
        } else {
            None
        }
    }
    
    fn current_player(&self, state: &Self::GameState) -> Player {
        state.current_player
    }
}

impl DraughtsGame {
    fn get_piece_moves(&self, state: &DraughtsState, pos: Coordinate) -> Vec<Move> {
        let mut moves = Vec::new();
        
        // First check for captures (mandatory)
        let captures = self.get_capture_moves(state, pos);
        if !captures.is_empty() {
            return captures;
        }
        
        // If no captures, check regular moves
        let piece = match state.get_piece(pos) {
            Some(p) => p,
            None => return moves,
        };
        
        let directions = if piece.is_king {
            // Kings can move in all diagonal directions
            vec![(-1, -1), (-1, 1), (1, -1), (1, 1)]
        } else if piece.player == Player::One {
            // Regular pieces move down the board
            vec![(1, -1), (1, 1)]
        } else {
            // Player Two pieces move up
            vec![(-1, -1), (-1, 1)]
        };
        
        for (dr, dc) in directions {
            let new_pos = Coordinate::new(pos.row + dr, pos.col + dc);
            
            if state.is_valid_square(new_pos) && state.get_piece(new_pos).is_none() {
                moves.push(Move::new(pos, new_pos));
            }
        }
        
        moves
    }
    
    fn get_capture_moves(&self, state: &DraughtsState, pos: Coordinate) -> Vec<Move> {
        let mut moves = Vec::new();
        
        let piece = match state.get_piece(pos) {
            Some(p) => p,
            None => return moves,
        };
        
        // Get valid capture directions based on piece type
        let directions = if piece.is_king {
            // Kings can capture in all diagonal directions
            vec![(-1, -1), (-1, 1), (1, -1), (1, 1)]
        } else if piece.player == Player::One {
            // Regular Player One pieces can only capture forward (downward)
            vec![(1, -1), (1, 1)]
        } else {
            // Regular Player Two pieces can only capture forward (upward)
            vec![(-1, -1), (-1, 1)]
        };
        
        for (dr, dc) in directions {
            let jump_over = Coordinate::new(pos.row + dr, pos.col + dc);
            let land_on = Coordinate::new(pos.row + dr * 2, pos.col + dc * 2);
            
            // Check if we can jump over an enemy piece
            if state.is_valid_square(jump_over) && state.is_valid_square(land_on) {
                if let Some(jumped_piece) = state.get_piece(jump_over) {
                    if jumped_piece.player != piece.player && state.get_piece(land_on).is_none() {
                        moves.push(Move::with_captures(pos, land_on, vec![jump_over]));
                    }
                }
            }
        }
        
        moves
    }
}