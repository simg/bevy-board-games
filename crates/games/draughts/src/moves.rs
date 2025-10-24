use board_games_core::Coordinate;
use crate::Piece;

pub struct PieceMovement;

impl PieceMovement {
    /// Get all possible move directions for a piece
    pub fn get_move_directions(piece: &Piece) -> Vec<(i32, i32)> {
        if piece.is_king {
            vec![(-1, -1), (-1, 1), (1, -1), (1, 1)]
        } else if piece.player == board_games_core::Player::One {
            vec![(1, -1), (1, 1)]
        } else {
            vec![(-1, -1), (-1, 1)]
        }
    }
    
    /// Calculate the position after jumping over another piece
    pub fn calculate_jump_position(from: Coordinate, direction: (i32, i32)) -> (Coordinate, Coordinate) {
        let jumped = Coordinate::new(from.row + direction.0, from.col + direction.1);
        let landing = Coordinate::new(from.row + direction.0 * 2, from.col + direction.1 * 2);
        (jumped, landing)
    }
}