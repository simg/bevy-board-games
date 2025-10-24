use bevy::prelude::*;
use bevy::input::mouse::{MouseMotion, MouseWheel};

/// Plugin for camera controls shared across all board games
pub struct CameraControlPlugin;

impl Plugin for CameraControlPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<CameraSettings>()
            .init_resource::<CameraState>()
            .add_systems(Update, (
                camera_zoom_system,
                camera_pan_keyboard_system,
                camera_pan_mouse_system,
                camera_rotate_system,
                camera_fixed_views_system,
                update_camera_transform_system,
            ));
    }
}

/// Marker component for the game camera that should be controlled
#[derive(Component)]
pub struct GameCamera {
    /// Target point that the camera orbits around
    pub target: Vec3,
    /// Distance from the target
    pub distance: f32,
    /// Rotation angles (yaw, pitch) in radians
    pub rotation: Vec2,
}

impl Default for GameCamera {
    fn default() -> Self {
        Self {
            target: Vec3::new(4.0, 0.0, 4.0), // Center of 8x8 board (now offset by 0.5)
            distance: 10.0,
            rotation: Vec2::new(-std::f32::consts::FRAC_PI_2, 0.955), // -90 degrees (facing from Player One's side), ~55 degrees elevation
        }
    }
}

impl GameCamera {
    /// Calculate the camera position based on target, distance, and rotation
    pub fn calculate_position(&self) -> Vec3 {
        let yaw = self.rotation.x;
        let pitch = self.rotation.y;
        
        let x = self.distance * pitch.sin() * yaw.cos();
        let y = self.distance * pitch.cos();
        let z = self.distance * pitch.sin() * yaw.sin();
        
        self.target + Vec3::new(x, y, z)
    }
    
    /// Apply the calculated position and look-at to the transform
    pub fn apply_to_transform(&self, transform: &mut Transform) {
        transform.translation = self.calculate_position();
        transform.look_at(self.target, Vec3::Y);
    }
}

/// Resource for camera control settings
#[derive(Resource)]
pub struct CameraSettings {
    pub zoom_speed: f32,
    pub zoom_min: f32,
    pub zoom_max: f32,
    pub pan_speed: f32,
    pub pan_mouse_speed: f32,
    pub rotate_speed: f32,
    pub rotation_min_pitch: f32,
    pub rotation_max_pitch: f32,
}

impl Default for CameraSettings {
    fn default() -> Self {
        Self {
            zoom_speed: 1.0,
            zoom_min: 4.0,
            zoom_max: 20.0,
            pan_speed: 5.0,
            pan_mouse_speed: 0.01,
            rotate_speed: 0.003,
            rotation_min_pitch: 0.1,
            rotation_max_pitch: std::f32::consts::FRAC_PI_2 - 0.1,
        }
    }
}

/// Resource to track camera input state
#[derive(Resource, Default)]
pub struct CameraState {
    pub middle_mouse_pressed: bool,
    pub right_mouse_pressed: bool,
    pub mouse_position: Vec2,
}

/// Preset camera views
#[derive(Clone, Copy)]
pub enum CameraPreset {
    Default,      // Numpad 5
    TopDown,      // Numpad 8
    Bottom,       // Numpad 2
    LeftSide,     // Numpad 4
    RightSide,    // Numpad 6
    FrontLeft,    // Numpad 7
    FrontRight,   // Numpad 9
    BackLeft,     // Numpad 1
    BackRight,    // Numpad 3
}

impl CameraPreset {
    pub fn to_rotation(&self) -> Vec2 {
        use std::f32::consts::PI;
        match self {
            CameraPreset::Default => Vec2::new(-PI * 0.5, PI * 0.3),        // Player One's perspective - facing from south (-90°)
            CameraPreset::TopDown => Vec2::new(0.0, PI * 0.5 - 0.01),       // Top view
            CameraPreset::Bottom => Vec2::new(0.0, 0.01),                   // Bottom view
            CameraPreset::LeftSide => Vec2::new(-PI * 0.5, PI * 0.3),       // Left side
            CameraPreset::RightSide => Vec2::new(PI * 0.5, PI * 0.3),       // Right side
            CameraPreset::FrontLeft => Vec2::new(-PI * 0.25, PI * 0.3),     // Front-left
            CameraPreset::FrontRight => Vec2::new(PI * 0.25, PI * 0.3),     // Front-right
            CameraPreset::BackLeft => Vec2::new(-PI * 0.75, PI * 0.3),      // Back-left
            CameraPreset::BackRight => Vec2::new(PI * 0.75, PI * 0.3),      // Back-right
        }
    }
}

/// System for zoom control (mouse wheel and +/- keys)
fn camera_zoom_system(
    time: Res<Time>,
    settings: Res<CameraSettings>,
    keys: Res<ButtonInput<KeyCode>>,
    mut mouse_wheel_events: EventReader<MouseWheel>,
    mut camera_query: Query<&mut GameCamera>,
) {
    let Ok(mut camera) = camera_query.get_single_mut() else {
        return;
    };
    
    let mut zoom_delta = 0.0;
    
    // Mouse wheel zoom
    for event in mouse_wheel_events.read() {
        zoom_delta -= event.y;
    }
    
    // Keyboard zoom
    if keys.pressed(KeyCode::Equal) || keys.pressed(KeyCode::NumpadAdd) {
        zoom_delta += time.delta_seconds() * 10.0;
    }
    if keys.pressed(KeyCode::Minus) || keys.pressed(KeyCode::NumpadSubtract) {
        zoom_delta -= time.delta_seconds() * 10.0;
    }
    
    if zoom_delta != 0.0 {
        camera.distance += zoom_delta * settings.zoom_speed;
        camera.distance = camera.distance.clamp(settings.zoom_min, settings.zoom_max);
    }
}

/// System for keyboard panning (WASD and arrow keys)
fn camera_pan_keyboard_system(
    time: Res<Time>,
    settings: Res<CameraSettings>,
    keys: Res<ButtonInput<KeyCode>>,
    mut camera_query: Query<&mut GameCamera>,
) {
    let Ok(mut camera) = camera_query.get_single_mut() else {
        return;
    };
    
    let mut pan_input = Vec2::ZERO;
    
    // WASD
    if keys.pressed(KeyCode::KeyW) {
        pan_input.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        pan_input.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        pan_input.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        pan_input.x += 1.0;
    }
    
    // Arrow keys
    if keys.pressed(KeyCode::ArrowUp) {
        pan_input.y += 1.0;
    }
    if keys.pressed(KeyCode::ArrowDown) {
        pan_input.y -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowLeft) {
        pan_input.x -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) {
        pan_input.x += 1.0;
    }
    
    if pan_input != Vec2::ZERO {
        let pan_speed = settings.pan_speed * time.delta_seconds();
        
        // Calculate camera's right and forward vectors
        let yaw = camera.rotation.x;
        let right = Vec3::new(yaw.sin(), 0.0, -yaw.cos());
        let forward = Vec3::new(yaw.cos(), 0.0, yaw.sin());
        
        camera.target += right * pan_input.x * pan_speed;
        camera.target -= forward * pan_input.y * pan_speed;  // Inverted for natural feel
    }
}

/// System for mouse panning (middle mouse button + drag)
fn camera_pan_mouse_system(
    mouse_button: Res<ButtonInput<MouseButton>>,
    mut mouse_motion_events: EventReader<MouseMotion>,
    settings: Res<CameraSettings>,
    mut camera_query: Query<&mut GameCamera>,
) {
    let Ok(mut camera) = camera_query.get_single_mut() else {
        return;
    };
    
    if mouse_button.pressed(MouseButton::Middle) {
        for event in mouse_motion_events.read() {
            let delta = event.delta * settings.pan_mouse_speed;
            
            // Calculate camera's right and up vectors in world space
            let yaw = camera.rotation.x;
            let right = Vec3::new(yaw.sin(), 0.0, -yaw.cos());
            let forward = Vec3::new(yaw.cos(), 0.0, yaw.sin());
            
            // Pan based on mouse movement
            camera.target -= right * delta.x;
            camera.target -= forward * delta.y;  // Inverted for natural feel
        }
    }
}

/// System for camera rotation (right mouse button + drag)
fn camera_rotate_system(
    mouse_button: Res<ButtonInput<MouseButton>>,
    mut mouse_motion_events: EventReader<MouseMotion>,
    settings: Res<CameraSettings>,
    mut camera_query: Query<&mut GameCamera>,
    _windows: Query<&Window>,
) {
    let Ok(mut camera) = camera_query.get_single_mut() else {
        return;
    };
    
    if mouse_button.pressed(MouseButton::Right) {
        for event in mouse_motion_events.read() {
            let delta = event.delta * settings.rotate_speed;
            
            // Update rotation (yaw and pitch)
            camera.rotation.x += delta.x; // Yaw (azimuth) - inverted for natural feel
            camera.rotation.y = (camera.rotation.y - delta.y)
                .clamp(settings.rotation_min_pitch, settings.rotation_max_pitch); // Pitch (elevation)
            
            // Normalize yaw to [0, 2π]
            if camera.rotation.x < 0.0 {
                camera.rotation.x += std::f32::consts::TAU;
            }
            if camera.rotation.x > std::f32::consts::TAU {
                camera.rotation.x -= std::f32::consts::TAU;
            }
        }
    }
}

/// System for fixed camera views (numpad keys)
fn camera_fixed_views_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut camera_query: Query<&mut GameCamera>,
) {
    let Ok(mut camera) = camera_query.get_single_mut() else {
        return;
    };
    
    let preset = if keys.just_pressed(KeyCode::Numpad5) {
        Some(CameraPreset::Default)
    } else if keys.just_pressed(KeyCode::Numpad8) {
        Some(CameraPreset::TopDown)
    } else if keys.just_pressed(KeyCode::Numpad2) {
        Some(CameraPreset::Bottom)
    } else if keys.just_pressed(KeyCode::Numpad4) {
        Some(CameraPreset::LeftSide)
    } else if keys.just_pressed(KeyCode::Numpad6) {
        Some(CameraPreset::RightSide)
    } else if keys.just_pressed(KeyCode::Numpad7) {
        Some(CameraPreset::FrontLeft)
    } else if keys.just_pressed(KeyCode::Numpad9) {
        Some(CameraPreset::FrontRight)
    } else if keys.just_pressed(KeyCode::Numpad1) {
        Some(CameraPreset::BackLeft)
    } else if keys.just_pressed(KeyCode::Numpad3) {
        Some(CameraPreset::BackRight)
    } else {
        None
    };
    
    if let Some(preset) = preset {
        camera.rotation = preset.to_rotation();
        // Optionally, you could also reset target and distance here
        // camera.target = Vec3::new(3.5, 0.0, 3.5);
        // camera.distance = 10.0;
    }
}

/// System to update camera transforms based on GameCamera component
pub fn update_camera_transform_system(
    mut camera_query: Query<(&mut Transform, &GameCamera), Changed<GameCamera>>,
) {
    for (mut transform, camera) in camera_query.iter_mut() {
        camera.apply_to_transform(&mut transform);
    }
}
