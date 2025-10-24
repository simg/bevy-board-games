// Example: Using Camera Controls in Your Game

use bevy::prelude::*;
use board_games_core::*;

pub struct MyBoardGamePlugin;

impl Plugin for MyBoardGamePlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(AppState::InGame), setup_my_game)
            .add_systems(OnExit(AppState::InGame), cleanup_my_game);
    }
}

fn setup_my_game(
    mut commands: Commands,
    // ... your other resources
) {
    // Create a GameCamera with default settings
    let game_camera = GameCamera::default();
    
    // Or customize the camera position
    let game_camera = GameCamera {
        target: Vec3::new(4.5, 0.0, 4.5),  // Center of a 10x10 board
        distance: 15.0,                     // Further away
        rotation: Vec2::new(0.0, 1.0),      // Different angle
    };
    
    // Apply the camera settings to a transform
    let mut transform = Transform::default();
    game_camera.apply_to_transform(&mut transform);
    
    // Spawn the camera with the GameCamera component
    commands.spawn((
        Camera3dBundle {
            transform,
            ..default()
        },
        game_camera,  // This component makes it controllable!
    ));
    
    // ... spawn your board, pieces, etc.
}

fn cleanup_my_game(
    mut commands: Commands,
    camera_query: Query<Entity, With<GameCamera>>,
    // ... your other queries
) {
    // Clean up the camera when exiting the game
    for entity in camera_query.iter() {
        commands.entity(entity).despawn();
    }
    
    // ... clean up your other entities
}

// ADVANCED: Customize camera settings for your game
fn customize_camera_settings(
    mut commands: Commands,
) {
    commands.insert_resource(CameraSettings {
        zoom_speed: 1.5,           // Faster zoom
        zoom_min: 3.0,             // Zoom in closer
        zoom_max: 25.0,            // Zoom out further
        pan_speed: 7.0,            // Faster keyboard panning
        pan_mouse_speed: 0.015,    // More sensitive mouse panning
        rotate_speed: 0.004,       // More sensitive rotation
        rotation_min_pitch: 0.2,   // Slightly higher minimum pitch
        rotation_max_pitch: 1.4,   // Slightly lower maximum pitch
    });
}

// ADVANCED: Programmatically control the camera
fn my_camera_animation_system(
    time: Res<Time>,
    mut camera_query: Query<&mut GameCamera>,
) {
    let Ok(mut camera) = camera_query.get_single_mut() else {
        return;
    };
    
    // Example: Slowly rotate the camera around the board
    camera.rotation.x += time.delta_seconds() * 0.1;
    
    // Example: Move the camera target
    camera.target = Vec3::new(
        3.5 + (time.elapsed_seconds() * 0.5).sin(),
        0.0,
        3.5 + (time.elapsed_seconds() * 0.5).cos(),
    );
    
    // Example: Zoom in and out
    camera.distance = 10.0 + (time.elapsed_seconds() * 2.0).sin() * 3.0;
}

// ADVANCED: Reset camera to default when a key is pressed
fn reset_camera_on_keypress(
    keys: Res<ButtonInput<KeyCode>>,
    mut camera_query: Query<&mut GameCamera>,
) {
    if keys.just_pressed(KeyCode::KeyR) {
        if let Ok(mut camera) = camera_query.get_single_mut() {
            *camera = GameCamera::default();
        }
    }
}

// ADVANCED: Create preset views specific to your game
fn my_game_camera_presets(
    keys: Res<ButtonInput<KeyCode>>,
    mut camera_query: Query<&mut GameCamera>,
) {
    let Ok(mut camera) = camera_query.get_single_mut() else {
        return;
    };
    
    if keys.just_pressed(KeyCode::F1) {
        // Player 1's perspective
        camera.rotation = Vec2::new(0.0, 0.3);
        camera.target = Vec3::new(3.5, 0.0, 0.0);
    } else if keys.just_pressed(KeyCode::F2) {
        // Player 2's perspective
        camera.rotation = Vec2::new(std::f32::consts::PI, 0.3);
        camera.target = Vec3::new(3.5, 0.0, 7.0);
    }
}

// ADVANCED: Smooth camera transitions
#[derive(Component)]
struct CameraTransition {
    target_rotation: Vec2,
    target_position: Vec3,
    target_distance: f32,
    duration: f32,
    elapsed: f32,
}

fn smooth_camera_transition_system(
    time: Res<Time>,
    mut query: Query<(&mut GameCamera, &mut CameraTransition)>,
    mut commands: Commands,
) {
    for (mut camera, mut transition) in query.iter_mut() {
        transition.elapsed += time.delta_seconds();
        let t = (transition.elapsed / transition.duration).min(1.0);
        
        // Smooth interpolation (ease-in-out)
        let t = t * t * (3.0 - 2.0 * t);
        
        // Interpolate camera properties
        camera.rotation = camera.rotation.lerp(transition.target_rotation, t);
        camera.target = camera.target.lerp(transition.target_position, t);
        camera.distance = camera.distance + (transition.target_distance - camera.distance) * t;
        
        // Remove transition component when complete
        if t >= 1.0 {
            // Can't remove the component here due to borrow rules,
            // but you get the idea - remove it in a separate system or use an event
        }
    }
}
