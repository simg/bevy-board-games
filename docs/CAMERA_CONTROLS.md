# Camera Controls Documentation

## Overview

The camera control system provides intuitive 3D camera manipulation for all board games. The camera orbits around a target point (center of the board) and can be controlled through multiple input methods.

## Controls

### Zoom

- **Mouse Wheel**: Scroll up to zoom in, scroll down to zoom out
- **Keyboard**:
  - `+` or `Numpad +`: Zoom in
  - `-` or `Numpad -`: Zoom out
- **Range**: 4 to 20 units from target

### Pan (Move Target Point)

- **Keyboard**:
  - `W` or `Arrow Up`: Move forward
  - `S` or `Arrow Down`: Move backward
  - `A` or `Arrow Left`: Move left
  - `D` or `Arrow Right`: Move right
- **Mouse**:
  - Hold `Middle Mouse Button` and drag to pan in any direction

### Rotation

- **Mouse**:
  - Hold `Right Mouse Button` and drag to rotate the camera
  - Horizontal movement: Rotate around the target (yaw/azimuth)
  - Vertical movement: Change viewing angle (pitch/elevation)
- **Constraints**:
  - Pitch is limited to prevent flipping (approximately 5° to 85° from horizontal)
  - Yaw is unrestricted (full 360° rotation)

### Fixed Camera Views (Numpad)

Press numpad keys to instantly switch to preset camera angles:

- `Numpad 5`: **Default View** - Diagonal view from corner (45°)
- `Numpad 8`: **Top-Down View** - Bird's eye view
- `Numpad 2`: **Bottom View** - View from below
- `Numpad 4`: **Left Side** - View from left
- `Numpad 6`: **Right Side** - View from right
- `Numpad 7`: **Front-Left Corner** - Diagonal from front-left
- `Numpad 9`: **Front-Right Corner** - Diagonal from front-right
- `Numpad 1`: **Back-Left Corner** - Diagonal from back-left
- `Numpad 3`: **Back-Right Corner** - Diagonal from back-right

## Technical Details

### Architecture

The camera system consists of:

1. **`GameCamera` Component**: Attached to the 3D camera entity, stores:

   - `target`: Vec3 - The point the camera looks at (board center)
   - `distance`: f32 - Distance from target
   - `rotation`: Vec2 - Yaw (x) and pitch (y) in radians

2. **`CameraSettings` Resource**: Configurable camera behavior:

   - Zoom speed and range
   - Pan speed (keyboard and mouse)
   - Rotation speed and pitch constraints

3. **`CameraState` Resource**: Tracks input state for mouse-based controls

4. **Systems**:
   - `camera_zoom_system`: Handles zoom input
   - `camera_pan_keyboard_system`: Handles WASD/arrow key panning
   - `camera_pan_mouse_system`: Handles middle mouse button panning
   - `camera_rotate_system`: Handles right mouse button rotation
   - `camera_fixed_views_system`: Handles numpad preset views
   - `update_camera_transform_system`: Applies camera changes to transform

### Coordinate System

The camera uses a spherical coordinate system:

- **Yaw (rotation.x)**: Horizontal rotation around Y axis (0 = looking down +Z axis)
- **Pitch (rotation.y)**: Vertical angle from horizontal (0 = horizontal, π/2 = straight down)
- **Distance**: Radial distance from target point

Position calculation:

```rust
x = distance * sin(pitch) * cos(yaw)
y = distance * cos(pitch)
z = distance * sin(pitch) * sin(yaw)
position = target + Vec3(x, y, z)
```

### Integration

To use the camera system in a game:

1. Add `CameraControlPlugin` to your app
2. Spawn a camera with the `GameCamera` component:

   ```rust
   let game_camera = GameCamera::default();
   let mut transform = Transform::default();
   game_camera.apply_to_transform(&mut transform);

   commands.spawn((
       Camera3dBundle { transform, ..default() },
       game_camera,
   ));
   ```

3. The camera will automatically respond to player input
4. Clean up the camera when exiting the game state

### Customization

You can customize camera behavior by modifying the `CameraSettings` resource:

```rust
fn customize_camera(mut settings: ResMut<CameraSettings>) {
    settings.zoom_speed = 2.0;        // Faster zoom
    settings.pan_speed = 10.0;        // Faster panning
    settings.rotate_speed = 0.005;    // More sensitive rotation
    settings.zoom_min = 2.0;          // Zoom in closer
    settings.zoom_max = 30.0;         // Zoom out further
}
```

### Default Camera Position

The default camera is positioned for an 8x8 board centered at (3.5, 0, 3.5):

- Target: (3.5, 0, 3.5)
- Distance: 10 units
- Rotation: ~45° azimuth, ~55° elevation

This provides a good diagonal view of the board with all pieces visible.

## Cross-Platform Compatibility

The camera system works on:

- **Native Desktop**: Full keyboard and mouse support
- **WASM/Browser**: Full keyboard and mouse support
- **Future Mobile**: Pan and rotation can be adapted to touch gestures

## Tips for Players

1. **Start with Numpad 5** to reset the camera if you get disoriented
2. **Use Numpad 8** for top-down view when planning strategy
3. **Right-click drag** to get the perfect angle for your viewing preference
4. **Middle-click drag** is useful for examining specific board areas
5. **Zoom in/out** to see piece details or get an overview

## Performance Notes

- Camera updates only trigger when input is detected (change detection)
- Transform updates are efficient using Bevy's change detection
- No continuous updates when camera is stationary
- Mouse events are consumed efficiently without polling

## Future Enhancements

Potential additions for future versions:

- Camera shake effects for captures
- Smooth camera transitions (lerping) between views
- Camera focus on selected piece
- Follow mode for piece movement
- Cinematic camera paths for game replays
- Save/restore custom camera positions
- Per-game camera preferences
