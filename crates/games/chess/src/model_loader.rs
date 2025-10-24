// Asset loading for chess piece 3D models
use bevy::prelude::*;
use crate::pieces::PieceType;

/// Represents a chess piece set configuration
#[derive(Debug, Clone, Resource)]
pub enum ChessSetConfig {
    /// All pieces in a single GLTF file with named scenes
    SingleFile {
        file_path: String,
        scene_names: ChessSetSceneNames,
    },
    /// Individual files for each piece type
    IndividualFiles {
        base_path: String,
        file_names: ChessPieceFileNames,
    },
}

/// Scene names within a single GLTF file
#[derive(Debug, Clone)]
pub struct ChessSetSceneNames {
    pub pawn: String,
    pub knight: String,
    pub bishop: String,
    pub rook: String,
    pub queen: String,
    pub king: String,
}

impl Default for ChessSetSceneNames {
    fn default() -> Self {
        Self {
            pawn: "Scene0".to_string(),
            knight: "Scene1".to_string(),
            bishop: "Scene2".to_string(),
            rook: "Scene3".to_string(),
            queen: "Scene4".to_string(),
            king: "Scene5".to_string(),
        }
    }
}

/// File names for individual piece files
#[derive(Debug, Clone)]
pub struct ChessPieceFileNames {
    pub pawn: String,
    pub knight: String,
    pub bishop: String,
    pub rook: String,
    pub queen: String,
    pub king: String,
}

impl Default for ChessPieceFileNames {
    fn default() -> Self {
        Self {
            pawn: "pawn.glb".to_string(),
            knight: "knight.glb".to_string(),
            bishop: "bishop.glb".to_string(),
            rook: "rook.glb".to_string(),
            queen: "queen.glb".to_string(),
            king: "king.glb".to_string(),
        }
    }
}

/// Available chess sets
#[derive(Debug, Clone, Resource)]
pub struct AvailableChessSets {
    pub sets: Vec<(String, ChessSetConfig)>,
    pub current_index: usize,
}

impl Default for AvailableChessSets {
    fn default() -> Self {
        let mut sets = Vec::new();
        
        // Default chess set - uses individual piece files from assets/models/chess/
        sets.push((
            "Default".to_string(),
            ChessSetConfig::IndividualFiles {
                base_path: "models/chess".to_string(),
                file_names: ChessPieceFileNames::default(),
            },
        ));
        
        Self {
            sets,
            current_index: 0,
        }
    }
}

impl AvailableChessSets {
    pub fn current_set(&self) -> Option<&ChessSetConfig> {
        self.sets.get(self.current_index).map(|(_, config)| config)
    }
    
    pub fn current_name(&self) -> Option<&str> {
        self.sets.get(self.current_index).map(|(name, _)| name.as_str())
    }
    
    pub fn next_set(&mut self) {
        self.current_index = (self.current_index + 1) % self.sets.len();
    }
    
    pub fn previous_set(&mut self) {
        if self.current_index == 0 {
            self.current_index = self.sets.len() - 1;
        } else {
            self.current_index -= 1;
        }
    }
    
    pub fn set_by_name(&mut self, name: &str) -> bool {
        if let Some(index) = self.sets.iter().position(|(n, _)| n == name) {
            self.current_index = index;
            true
        } else {
            false
        }
    }
}

/// Resource containing handles to all chess piece models
#[derive(Resource, Default)]
pub struct ChessPieceModels {
    pub pawn: Option<Handle<Scene>>,
    pub knight: Option<Handle<Scene>>,
    pub bishop: Option<Handle<Scene>>,
    pub rook: Option<Handle<Scene>>,
    pub queen: Option<Handle<Scene>>,
    pub king: Option<Handle<Scene>>,
}

impl ChessPieceModels {
    /// Get the model handle for a specific piece type
    pub fn get_model(&self, piece_type: PieceType) -> Option<Handle<Scene>> {
        match piece_type {
            PieceType::Pawn => self.pawn.clone(),
            PieceType::Knight => self.knight.clone(),
            PieceType::Bishop => self.bishop.clone(),
            PieceType::Rook => self.rook.clone(),
            PieceType::Queen => self.queen.clone(),
            PieceType::King => self.king.clone(),
        }
    }
}

/// System to load chess piece models from assets
pub fn load_chess_piece_models(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    info!("Loading chess piece 3D models...");
    
    // Initialize available sets
    let available_sets = AvailableChessSets::default();
    let current_set = available_sets.current_set();
    
    info!("Current chess set: {:?}", available_sets.current_name());
    
    let models = if let Some(config) = current_set {
        load_chess_set(&asset_server, config)
    } else {
        ChessPieceModels::default()
    };
    
    commands.insert_resource(available_sets);
    commands.insert_resource(models);
    info!("Chess piece models loaded");
}

/// Load a chess set based on its configuration
fn load_chess_set(asset_server: &AssetServer, config: &ChessSetConfig) -> ChessPieceModels {
    match config {
        ChessSetConfig::SingleFile { file_path, scene_names } => {
            info!("Loading single-file chess set from: {}", file_path);
            ChessPieceModels {
                pawn: Some(asset_server.load(format!("{}#{}", file_path, scene_names.pawn))),
                knight: Some(asset_server.load(format!("{}#{}", file_path, scene_names.knight))),
                bishop: Some(asset_server.load(format!("{}#{}", file_path, scene_names.bishop))),
                rook: Some(asset_server.load(format!("{}#{}", file_path, scene_names.rook))),
                queen: Some(asset_server.load(format!("{}#{}", file_path, scene_names.queen))),
                king: Some(asset_server.load(format!("{}#{}", file_path, scene_names.king))),
            }
        }
        ChessSetConfig::IndividualFiles { base_path, file_names } => {
            info!("Loading individual chess pieces from: {}", base_path);
            ChessPieceModels {
                pawn: Some(asset_server.load(format!("{}/{}#Scene0", base_path, file_names.pawn))),
                knight: Some(asset_server.load(format!("{}/{}#Scene0", base_path, file_names.knight))),
                bishop: Some(asset_server.load(format!("{}/{}#Scene0", base_path, file_names.bishop))),
                rook: Some(asset_server.load(format!("{}/{}#Scene0", base_path, file_names.rook))),
                queen: Some(asset_server.load(format!("{}/{}#Scene0", base_path, file_names.queen))),
                king: Some(asset_server.load(format!("{}/{}#Scene0", base_path, file_names.king))),
            }
        }
    }
}

/// System to reload chess pieces when the set changes
pub fn reload_chess_set_on_change(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    available_sets: Res<AvailableChessSets>,
    mut game_res: ResMut<crate::plugin::ChessGameResource>,
) {
    if !available_sets.is_changed() {
        return;
    }
    
    info!("Chess set changed, reloading models...");
    
    if let Some(config) = available_sets.current_set() {
        let models = load_chess_set(&asset_server, config);
        commands.insert_resource(models);
        
        // Force a re-render by marking the game state as changed
        game_res.set_changed();
    }
}

/// Check if a model exists and is loaded
pub fn is_model_loaded(
    asset_server: &AssetServer,
    handle: &Handle<Scene>,
) -> bool {
    matches!(
        asset_server.get_load_state(handle.id()),
        Some(bevy::asset::LoadState::Loaded)
    )
}

/// Component to track material overrides on spawned models
#[derive(Component)]
pub struct ChessPieceMaterialOverride {
    pub material: Handle<StandardMaterial>,
}
