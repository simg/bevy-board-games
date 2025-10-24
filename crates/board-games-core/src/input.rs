use bevy::prelude::*;
use crate::{Coordinate, GameCamera};

/// Resource for tracking the current selection state
#[derive(Resource, Default)]
pub struct SelectionState {
    pub selected_position: Option<Coordinate>,
    pub valid_moves: Vec<Coordinate>,
    pub hovered_position: Option<Coordinate>,
}

impl SelectionState {
    pub fn clear(&mut self) {
        self.selected_position = None;
        self.valid_moves.clear();
        self.hovered_position = None;
    }
    
    pub fn is_valid_move(&self, coord: Coordinate) -> bool {
        self.valid_moves.contains(&coord)
    }
    
    pub fn select(&mut self, position: Coordinate, valid_moves: Vec<Coordinate>) {
        self.selected_position = Some(position);
        self.valid_moves = valid_moves;
    }
}

/// Component marker for pieces that can be interacted with
#[derive(Component)]
pub struct Selectable {
    pub position: Coordinate,
}

/// Component for entities that are currently selected
#[derive(Component)]
pub struct Selected;

/// Component for animating piece movement
#[derive(Component)]
pub struct MovingPiece {
    pub from: Vec3,
    pub to: Vec3,
    pub progress: f32,
    pub speed: f32,
}

impl MovingPiece {
    pub fn new(from: Vec3, to: Vec3, speed: f32) -> Self {
        Self {
            from,
            to,
            progress: 0.0,
            speed,
        }
    }
}

/// System for detecting mouse clicks on the 3D board
pub fn handle_board_click(
    mouse_button: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform), With<GameCamera>>,
    mut click_events: EventWriter<BoardClicked>,
) {
    if !mouse_button.just_pressed(MouseButton::Left) {
        return;
    }
    
    let Ok(window) = windows.get_single() else {
        warn!("No window found for board click detection");
        return;
    };
    
    let Ok((camera, camera_transform)) = camera_query.get_single() else {
        warn!("No camera found for board click detection");
        return;
    };
    
    if let Some(cursor_pos) = window.cursor_position() {
        if let Some(coord) = raycast_to_board(camera, camera_transform, cursor_pos) {
            info!("Board clicked at: {:?}", coord);
            click_events.send(BoardClicked { position: coord });
        }
    }
}

/// System for detecting mouse hover on the 3D board
pub fn handle_board_hover(
    windows: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform), With<GameCamera>>,
    mut selection_state: ResMut<SelectionState>,
) {
    let Ok(window) = windows.get_single() else {
        return;
    };
    
    let Ok((camera, camera_transform)) = camera_query.get_single() else {
        return;
    };
    
    if let Some(cursor_pos) = window.cursor_position() {
        selection_state.hovered_position = raycast_to_board(camera, camera_transform, cursor_pos);
    } else {
        selection_state.hovered_position = None;
    }
}

/// Cast a ray from the camera through the cursor position and find board intersection
fn raycast_to_board(
    camera: &Camera,
    camera_transform: &GlobalTransform,
    cursor_pos: Vec2,
) -> Option<Coordinate> {
    // Cast ray from camera through cursor
    let ray = camera.viewport_to_world(camera_transform, cursor_pos)?;
    
    // Intersect with the board plane at y=0
    if ray.direction.y.abs() > 0.001 {
        let t = -ray.origin.y / ray.direction.y;
        if t > 0.0 {
            let hit_point = ray.origin + ray.direction * t;
            // Floor the coordinates since squares are offset by +0.5
            let col = hit_point.x.floor() as i32;
            let row = hit_point.z.floor() as i32;
            
            let coord = Coordinate::new(row, col);
            if coord.is_valid(8) {
                return Some(coord);
            }
        }
    }
    
    None
}

/// Event fired when the board is clicked
#[derive(Event)]
pub struct BoardClicked {
    pub position: Coordinate,
}

/// System to animate moving pieces smoothly
pub fn animate_moving_pieces(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Transform, &mut MovingPiece)>,
) {
    for (entity, mut transform, mut moving) in query.iter_mut() {
        moving.progress += time.delta_seconds() * moving.speed;
        
        if moving.progress >= 1.0 {
            // Movement complete
            transform.translation = moving.to;
            commands.entity(entity).remove::<MovingPiece>();
        } else {
            // Interpolate position with easing
            let t = ease_out_cubic(moving.progress);
            transform.translation = moving.from.lerp(moving.to, t);
        }
    }
}

/// Ease-out cubic easing function for smooth animation
fn ease_out_cubic(t: f32) -> f32 {
    let t = t - 1.0;
    t * t * t + 1.0
}

/// Plugin for input handling systems
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<SelectionState>()
            .add_event::<BoardClicked>()
            .add_systems(Update, (
                handle_board_click,
                handle_board_hover,
                animate_moving_pieces,
            ));
    }
}
