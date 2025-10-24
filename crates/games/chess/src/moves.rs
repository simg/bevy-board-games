use board_games_core::{Coordinate, GameError, Move, Player};
use crate::game::{ChessGame, ChessState};
use crate::pieces::{Piece, PieceType};

/// Generate all legal moves for the current player
pub fn generate_all_moves(game: &ChessGame, state: &ChessState) -> Vec<Move> {
    let mut moves = Vec::new();
    let current_player = state.current_player;
    
    // Generate pseudo-legal moves for all pieces
    for row in 0..8 {
        for col in 0..8 {
            let pos = Coordinate::new(row, col);
            if let Some(piece) = state.get_piece(pos) {
                if piece.player == current_player {
                    let piece_moves = generate_piece_moves(game, state, pos, piece);
                    moves.extend(piece_moves);
                }
            }
        }
    }
    
    // Filter out moves that leave the king in check
    moves.into_iter()
        .filter(|mv| !move_leaves_king_in_check(state, mv))
        .collect()
}

/// Generate pseudo-legal moves for a specific piece
fn generate_piece_moves(game: &ChessGame, state: &ChessState, from: Coordinate, piece: Piece) -> Vec<Move> {
    match piece.piece_type {
        PieceType::Pawn => generate_pawn_moves(state, from, piece),
        PieceType::Knight => generate_knight_moves(state, from, piece),
        PieceType::Bishop => generate_bishop_moves(state, from, piece),
        PieceType::Rook => generate_rook_moves(state, from, piece),
        PieceType::Queen => generate_queen_moves(state, from, piece),
        PieceType::King => generate_king_moves(game, state, from, piece),
    }
}

/// Generate pawn moves
fn generate_pawn_moves(state: &ChessState, from: Coordinate, piece: Piece) -> Vec<Move> {
    let mut moves = Vec::new();
    let direction = if piece.player == Player::Two { 1 } else { -1 };
    let start_row = if piece.player == Player::Two { 1 } else { 6 };
    
    // Forward move
    let forward = Coordinate::new(from.row + direction, from.col);
    if state.is_valid_square(forward) && state.get_piece(forward).is_none() {
        moves.push(Move::new(from, forward));
        
        // Double forward from start position
        if from.row == start_row {
            let double_forward = Coordinate::new(from.row + 2 * direction, from.col);
            if state.get_piece(double_forward).is_none() {
                moves.push(Move::new(from, double_forward));
            }
        }
    }
    
    // Captures (diagonal)
    for col_offset in [-1, 1] {
        let capture_pos = Coordinate::new(from.row + direction, from.col + col_offset);
        if state.is_valid_square(capture_pos) {
            if let Some(target) = state.get_piece(capture_pos) {
                if target.player != piece.player {
                    let mut mv = Move::new(from, capture_pos);
                    mv.captured.push(capture_pos);
                    moves.push(mv);
                }
            }
            
            // En passant
            if let Some(ep_target) = state.en_passant_target {
                if capture_pos == ep_target {
                    let captured_pawn_pos = Coordinate::new(from.row, from.col + col_offset);
                    let mut mv = Move::new(from, capture_pos);
                    mv.captured.push(captured_pawn_pos);
                    moves.push(mv);
                }
            }
        }
    }
    
    moves
}

/// Generate knight moves
fn generate_knight_moves(state: &ChessState, from: Coordinate, piece: Piece) -> Vec<Move> {
    let mut moves = Vec::new();
    let knight_moves = [
        (-2, -1), (-2, 1), (-1, -2), (-1, 2),
        (1, -2), (1, 2), (2, -1), (2, 1),
    ];
    
    for (row_offset, col_offset) in knight_moves {
        let to = Coordinate::new(from.row + row_offset, from.col + col_offset);
        if state.is_valid_square(to) {
            if let Some(target) = state.get_piece(to) {
                if target.player != piece.player {
                    let mut mv = Move::new(from, to);
                    mv.captured.push(to);
                    moves.push(mv);
                }
            } else {
                moves.push(Move::new(from, to));
            }
        }
    }
    
    moves
}

/// Generate bishop moves (diagonal)
fn generate_bishop_moves(state: &ChessState, from: Coordinate, piece: Piece) -> Vec<Move> {
    let directions = [(-1, -1), (-1, 1), (1, -1), (1, 1)];
    generate_sliding_moves(state, from, piece, &directions)
}

/// Generate rook moves (straight lines)
fn generate_rook_moves(state: &ChessState, from: Coordinate, piece: Piece) -> Vec<Move> {
    let directions = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    generate_sliding_moves(state, from, piece, &directions)
}

/// Generate queen moves (combination of rook and bishop)
fn generate_queen_moves(state: &ChessState, from: Coordinate, piece: Piece) -> Vec<Move> {
    let directions = [
        (-1, -1), (-1, 0), (-1, 1),
        (0, -1),           (0, 1),
        (1, -1),  (1, 0),  (1, 1),
    ];
    generate_sliding_moves(state, from, piece, &directions)
}

/// Helper function to generate moves for sliding pieces (bishop, rook, queen)
fn generate_sliding_moves(
    state: &ChessState,
    from: Coordinate,
    piece: Piece,
    directions: &[(i32, i32)],
) -> Vec<Move> {
    let mut moves = Vec::new();
    
    for (row_dir, col_dir) in directions {
        let mut current = Coordinate::new(from.row + row_dir, from.col + col_dir);
        
        while state.is_valid_square(current) {
            if let Some(target) = state.get_piece(current) {
                if target.player != piece.player {
                    let mut mv = Move::new(from, current);
                    mv.captured.push(current);
                    moves.push(mv);
                }
                break; // Can't move past a piece
            } else {
                moves.push(Move::new(from, current));
            }
            
            current.row += row_dir;
            current.col += col_dir;
        }
    }
    
    moves
}

/// Generate king moves
fn generate_king_moves(game: &ChessGame, state: &ChessState, from: Coordinate, piece: Piece) -> Vec<Move> {
    let mut moves = Vec::new();
    
    // Regular king moves (one square in any direction)
    for row_offset in -1..=1 {
        for col_offset in -1..=1 {
            if row_offset == 0 && col_offset == 0 {
                continue;
            }
            
            let to = Coordinate::new(from.row + row_offset, from.col + col_offset);
            if state.is_valid_square(to) {
                if let Some(target) = state.get_piece(to) {
                    if target.player != piece.player {
                        let mut mv = Move::new(from, to);
                        mv.captured.push(to);
                        moves.push(mv);
                    }
                } else {
                    moves.push(Move::new(from, to));
                }
            }
        }
    }
    
    // Castling
    moves.extend(generate_castling_moves(game, state, from, piece));
    
    moves
}

/// Generate castling moves
fn generate_castling_moves(_game: &ChessGame, state: &ChessState, from: Coordinate, piece: Piece) -> Vec<Move> {
    let mut moves = Vec::new();
    
    if piece.has_moved {
        return moves;
    }
    
    let opponent = if piece.player == Player::One { Player::Two } else { Player::One };
    
    // Can't castle out of check
    if state.is_square_attacked(from, opponent) {
        return moves;
    }
    
    let row = from.row;
    
    // Kingside castling
    let can_castle_kingside = if piece.player == Player::Two {
        state.white_can_castle_kingside
    } else {
        state.black_can_castle_kingside
    };
    
    if can_castle_kingside {
        let f_square = Coordinate::new(row, 5);
        let g_square = Coordinate::new(row, 6);
        
        if state.get_piece(f_square).is_none() &&
           state.get_piece(g_square).is_none() &&
           !state.is_square_attacked(f_square, opponent) &&
           !state.is_square_attacked(g_square, opponent) {
            moves.push(Move::new(from, g_square));
        }
    }
    
    // Queenside castling
    let can_castle_queenside = if piece.player == Player::Two {
        state.white_can_castle_queenside
    } else {
        state.black_can_castle_queenside
    };
    
    if can_castle_queenside {
        let b_square = Coordinate::new(row, 1);
        let c_square = Coordinate::new(row, 2);
        let d_square = Coordinate::new(row, 3);
        
        if state.get_piece(b_square).is_none() &&
           state.get_piece(c_square).is_none() &&
           state.get_piece(d_square).is_none() &&
           !state.is_square_attacked(c_square, opponent) &&
           !state.is_square_attacked(d_square, opponent) {
            moves.push(Move::new(from, c_square));
        }
    }
    
    moves
}

/// Check if a move would leave the player's king in check
fn move_leaves_king_in_check(state: &ChessState, mv: &Move) -> bool {
    let mut test_state = state.clone();
    
    // Make the move on the test board
    if let Some(mut piece) = test_state.get_piece(mv.from) {
        test_state.set_piece(mv.from, None);
        piece.has_moved = true;
        test_state.set_piece(mv.to, Some(piece));
        
        // Remove captured pieces
        for captured_pos in &mv.captured {
            test_state.set_piece(*captured_pos, None);
        }
        
        // Check if the king is in check
        test_state.is_in_check(state.current_player)
    } else {
        true // Invalid move
    }
}

/// Execute a move on the board
pub fn execute_move(state: &mut ChessState, mv: &Move) -> Result<(), GameError> {
    let piece = state.get_piece(mv.from).ok_or(GameError::InvalidMove)?;
    
    // Handle castling
    if piece.piece_type == PieceType::King && (mv.to.col - mv.from.col).abs() == 2 {
        // This is a castling move
        let is_kingside = mv.to.col > mv.from.col;
        let rook_from_col = if is_kingside { 7 } else { 0 };
        let rook_to_col = if is_kingside { 5 } else { 3 };
        
        let rook_from = Coordinate::new(mv.from.row, rook_from_col);
        let rook_to = Coordinate::new(mv.from.row, rook_to_col);
        
        if let Some(mut rook) = state.get_piece(rook_from) {
            rook.has_moved = true;
            state.set_piece(rook_from, None);
            state.set_piece(rook_to, Some(rook));
        }
    }
    
    // Check for en passant setup (pawn moving two squares)
    state.en_passant_target = None;
    if piece.piece_type == PieceType::Pawn && (mv.to.row - mv.from.row).abs() == 2 {
        let direction = if piece.player == Player::Two { 1 } else { -1 };
        state.en_passant_target = Some(Coordinate::new(mv.from.row + direction, mv.from.col));
    }
    
    // Update castling rights
    if piece.piece_type == PieceType::King {
        if piece.player == Player::Two {
            state.white_can_castle_kingside = false;
            state.white_can_castle_queenside = false;
        } else {
            state.black_can_castle_kingside = false;
            state.black_can_castle_queenside = false;
        }
    } else if piece.piece_type == PieceType::Rook {
        if mv.from.col == 0 {
            if piece.player == Player::Two {
                state.white_can_castle_queenside = false;
            } else {
                state.black_can_castle_queenside = false;
            }
        } else if mv.from.col == 7 {
            if piece.player == Player::Two {
                state.white_can_castle_kingside = false;
            } else {
                state.black_can_castle_kingside = false;
            }
        }
    }
    
    // Move the piece
    let mut moved_piece = piece;
    moved_piece.has_moved = true;
    
    // Handle pawn promotion (always promote to queen for now)
    if piece.piece_type == PieceType::Pawn {
        let promotion_row = if piece.player == Player::Two { 7 } else { 0 };
        if mv.to.row == promotion_row {
            moved_piece.piece_type = PieceType::Queen;
        }
    }
    
    state.set_piece(mv.from, None);
    state.set_piece(mv.to, Some(moved_piece));
    
    // Capture pieces
    for captured_pos in &mv.captured {
        if let Some(captured_piece) = state.get_piece(*captured_pos) {
            state.captured_pieces.push(captured_piece);
            state.set_piece(*captured_pos, None);
        }
    }
    
    // Update halfmove clock (for 50-move rule)
    if piece.piece_type == PieceType::Pawn || !mv.captured.is_empty() {
        state.halfmove_clock = 0;
    } else {
        state.halfmove_clock += 1;
    }
    
    // Switch players
    state.current_player = if state.current_player == Player::One {
        Player::Two
    } else {
        state.fullmove_number += 1;
        Player::One
    };
    
    Ok(())
}
