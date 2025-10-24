use bevy::prelude::*;
use crate::{Coordinate, Player};

/// Represents a piece on the board
#[derive(Component, Debug, Clone)]
pub struct BoardPiece {
    pub player: Player,
    pub position: Coordinate,
    pub piece_type: String, // Game-specific piece type
}

/// Component for board squares/tiles
#[derive(Component, Debug, Clone)]
pub struct BoardSquare {
    pub position: Coordinate,
    pub is_light: bool, // For alternating colors
}

/// Component for highlighting squares (valid moves, selection, etc.)
#[derive(Component)]
pub struct Highlight {
    pub highlight_type: HighlightType,
}

#[derive(Debug, Clone)]
pub enum HighlightType {
    Selected,
    ValidMove,
    LastMove,
    Check,
}

/// Component for UI elements that need click handling
#[derive(Component)]
pub struct Clickable {
    pub position: Coordinate,
}

/// Resource for board configuration
#[derive(Resource)]
pub struct BoardConfig {
    pub size: i32,
    pub square_size: f32,
    pub board_offset: Vec2,
}

impl Default for BoardConfig {
    fn default() -> Self {
        Self {
            size: 8,
            square_size: 64.0,
            board_offset: Vec2::ZERO,
        }
    }
}

impl BoardConfig {
    pub fn world_position(&self, coord: Coordinate) -> Vec2 {
        Vec2::new(
            self.board_offset.x + coord.col as f32 * self.square_size,
            self.board_offset.y + (self.size - 1 - coord.row) as f32 * self.square_size,
        )
    }
    
    pub fn coord_from_world(&self, world_pos: Vec2) -> Option<Coordinate> {
        let relative_pos = world_pos - self.board_offset;
        let col = (relative_pos.x / self.square_size).floor() as i32;
        let row = self.size - 1 - (relative_pos.y / self.square_size).floor() as i32;
        
        let coord = Coordinate::new(row, col);
        if coord.is_valid(self.size) {
            Some(coord)
        } else {
            None
        }
    }
}