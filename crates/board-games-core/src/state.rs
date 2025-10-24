use bevy::prelude::*;

/// Application states for the game
#[derive(States, Debug, Clone, Eq, PartialEq, Hash, Default)]
pub enum AppState {
    #[default]
    MainMenu,
    GameSelection,
    InGame,
    Settings,
}

/// Game-specific states during gameplay
#[derive(States, Debug, Clone, Eq, PartialEq, Hash, Default)]
pub enum GameplayState {
    #[default]
    WaitingForInput,
    ProcessingMove,
    GameOver,
    Paused,
}

/// Resource to track the currently selected game
#[derive(Resource, Default)]
pub struct CurrentGame {
    pub name: Option<String>,
}

/// Resource for game history (moves, undo/redo)
#[derive(Resource, Default)]
pub struct GameHistory {
    pub moves: Vec<String>, // JSON serialized moves
    pub current_index: usize,
}

impl GameHistory {
    pub fn new() -> Self {
        Self {
            moves: Vec::new(),
            current_index: 0,
        }
    }
    
    pub fn add_move(&mut self, move_data: String) {
        // Truncate history if we're not at the end (for undo/redo)
        self.moves.truncate(self.current_index);
        self.moves.push(move_data);
        self.current_index = self.moves.len();
    }
    
    pub fn can_undo(&self) -> bool {
        self.current_index > 0
    }
    
    pub fn can_redo(&self) -> bool {
        self.current_index < self.moves.len()
    }
    
    pub fn undo(&mut self) -> Option<&String> {
        if self.can_undo() {
            self.current_index -= 1;
            self.moves.get(self.current_index)
        } else {
            None
        }
    }
    
    pub fn redo(&mut self) -> Option<&String> {
        if self.can_redo() {
            let mv = self.moves.get(self.current_index);
            self.current_index += 1;
            mv
        } else {
            None
        }
    }
}