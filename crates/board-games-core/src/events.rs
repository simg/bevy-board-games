use bevy::prelude::*;
use crate::{Coordinate, Move, Player};

/// Event fired when a player attempts to make a move
#[derive(Event)]
pub struct MoveAttempted {
    pub player: Player,
    pub from: Coordinate,
    pub to: Coordinate,
}

/// Event fired when a move is successfully made
#[derive(Event)]
pub struct MoveCompleted {
    pub player: Player,
    pub mv: Move,
}

/// Event fired when the game ends
#[derive(Event)]
pub struct GameEnded {
    pub winner: Option<Player>,
}

/// Event for piece selection
#[derive(Event)]
pub struct PieceSelected {
    pub position: Coordinate,
    pub player: Player,
}

/// Event for piece deselection
#[derive(Event)]
pub struct PieceDeselected;

/// Event for highlighting valid moves
#[derive(Event)]
pub struct ShowValidMoves {
    pub positions: Vec<Coordinate>,
}

/// Event for clearing move highlights
#[derive(Event)]
pub struct ClearHighlights;

/// Event for undo/redo requests
#[derive(Event)]
pub struct UndoRequested;

#[derive(Event)]
pub struct RedoRequested;

/// Event for game reset
#[derive(Event)]
pub struct GameReset;