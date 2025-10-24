use board_games_core::Player;
use serde::{Deserialize, Serialize};

/// Chess piece types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PieceType {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

/// A chess piece with its player and type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Piece {
    pub player: Player,
    pub piece_type: PieceType,
    pub has_moved: bool, // For castling and pawn double-move
}

impl Piece {
    pub fn new(player: Player, piece_type: PieceType) -> Self {
        Self {
            player,
            piece_type,
            has_moved: false,
        }
    }

    /// Get the material value of this piece
    pub fn value(&self) -> i32 {
        match self.piece_type {
            PieceType::Pawn => 1,
            PieceType::Knight => 3,
            PieceType::Bishop => 3,
            PieceType::Rook => 5,
            PieceType::Queen => 9,
            PieceType::King => 0, // King is invaluable
        }
    }

    /// Get the character representation for algebraic notation
    pub fn to_algebraic(&self) -> char {
        match self.piece_type {
            PieceType::Pawn => 'P',
            PieceType::Knight => 'N',
            PieceType::Bishop => 'B',
            PieceType::Rook => 'R',
            PieceType::Queen => 'Q',
            PieceType::King => 'K',
        }
    }
}
