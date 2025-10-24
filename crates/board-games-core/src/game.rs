use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Core trait that all board games must implement
pub trait BoardGame {
    type Position: Clone + PartialEq + Send + Sync + 'static;
    type Move: Clone + Send + Sync + 'static;
    type GameState: Clone + Send + Sync + 'static;
    
    /// Get the name of the game
    fn name(&self) -> &'static str;
    
    /// Initialize a new game state
    fn new_game(&self) -> Self::GameState;
    
    /// Get all valid moves for the current player
    fn valid_moves(&self, state: &Self::GameState) -> Vec<Self::Move>;
    
    /// Apply a move to the game state
    fn make_move(&self, state: &mut Self::GameState, mv: &Self::Move) -> Result<(), GameError>;
    
    /// Check if the game is over
    fn is_game_over(&self, state: &Self::GameState) -> bool;
    
    /// Get the winner if the game is over
    fn get_winner(&self, state: &Self::GameState) -> Option<Player>;
    
    /// Get the current player whose turn it is
    fn current_player(&self, state: &Self::GameState) -> Player;
}

/// Represents a player in the game
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Component)]
pub enum Player {
    One,
    Two,
}

impl Player {
    pub fn other(self) -> Player {
        match self {
            Player::One => Player::Two,
            Player::Two => Player::One,
        }
    }
}

/// Common game errors
#[derive(Debug, Clone, PartialEq)]
pub enum GameError {
    InvalidMove,
    NotYourTurn,
    GameOver,
    OutOfBounds,
}

/// Game result
#[derive(Debug, Clone, PartialEq, Component)]
pub enum GameResult {
    InProgress,
    Winner(Player),
    Draw,
}

/// Generic board coordinate system
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Coordinate {
    pub row: i32,
    pub col: i32,
}

impl Coordinate {
    pub fn new(row: i32, col: i32) -> Self {
        Self { row, col }
    }
    
    pub fn is_valid(&self, board_size: i32) -> bool {
        self.row >= 0 && self.row < board_size && self.col >= 0 && self.col < board_size
    }
}

/// Generic move representation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Move {
    pub from: Coordinate,
    pub to: Coordinate,
    pub captured: Vec<Coordinate>,
}

impl Move {
    pub fn new(from: Coordinate, to: Coordinate) -> Self {
        Self { from, to, captured: Vec::new() }
    }
    
    pub fn with_captures(from: Coordinate, to: Coordinate, captured: Vec<Coordinate>) -> Self {
        Self { from, to, captured }
    }
}