# Adding New Chess Sets

## Overview

The chess game now supports multiple chess piece sets that can be switched at runtime. Sets can be either:

1. **Single-file sets** - All pieces in one GLTF file with named scenes
2. **Multi-file sets** - Individual GLB files for each piece type

## Quick Start: Adding Your Set

### Important: Individual Pieces vs Complete Sets

⚠️ **You need INDIVIDUAL piece files, not a complete chess board!**

When downloading from Poly Pizza or other sources, look for:

- ✅ "Chess Pawn" (single piece)
- ✅ "Chess Knight" (single piece)
- ❌ "Chess Set" (all pieces together - won't work easily)
- ❌ "Chess Board" (complete board - won't work)

### Step 1: Place Your Model File(s)

Put your chess piece model(s) in the `assets/models/` directory.

**For single-file sets** (like pia_leung.glb):

```
assets/models/your_set_name.glb
```

**For multi-file sets**:

```
assets/models/your_set_name/
├── pawn.glb
├── knight.glb
├── bishop.glb
├── rook.glb
├── queen.glb
└── king.glb
```

### Step 2: Register Your Set

Edit `crates/games/chess/src/model_loader.rs` and add your set to the `AvailableChessSets::default()` function.

#### For Single-File Sets:

```rust
sets.push((
    "Your Set Name".to_string(),
    ChessSetConfig::SingleFile {
        file_path: "models/your_set_name.glb".to_string(),
        scene_names: ChessSetSceneNames {
            pawn: "Pawn".to_string(),    // Scene name in GLTF
            knight: "Knight".to_string(),
            bishop: "Bishop".to_string(),
            rook: "Rook".to_string(),
            queen: "Queen".to_string(),
            king: "King".to_string(),
        },
    },
));
```

**Finding Scene Names:**

- Open your GLTF file in Blender or a text editor
- Look for scene names in the GLTF JSON
- Common patterns: "Scene0", "Scene1", etc., or named like "Pawn", "Knight"
- Try "Scene0" first if unsure - many exporters use this

#### For Multi-File Sets:

```rust
sets.push((
    "Your Set Name".to_string(),
    ChessSetConfig::IndividualFiles {
        base_path: "models/your_set_name".to_string(),
        file_names: ChessPieceFileNames {
            pawn: "pawn.glb".to_string(),
            knight: "knight.glb".to_string(),
            bishop: "bishop.glb".to_string(),
            rook: "rook.glb".to_string(),
            queen: "queen.glb".to_string(),
            king: "king.glb".to_string(),
        },
    },
));
```

**Custom File Names:**
If your files have different names (like `chess_pawn.glb`), just update the `file_names`:

```rust
file_names: ChessPieceFileNames {
    pawn: "chess_pawn.glb".to_string(),
    knight: "chess_knight.glb".to_string(),
    // ... etc
},
```

### Step 3: Build and Test

```bash
./build-native.sh
```

Your new set will be available in the game!

## Current Sets

### Pia Leung (Default)

- Source: poly.pizza
- Type: Single file
- File: `models/pia_leung.glb`
- Scenes: Named "Pawn", "Knight", etc.

### Custom

- Type: Multi-file
- Directory: `models/chess/`
- Files: Individual GLB files for each piece

## Switching Sets at Runtime

In the future, you'll be able to switch sets in-game. For now, change the `current_index` in the `AvailableChessSets::default()` function to select a different default set:

```rust
Self {
    sets,
    current_index: 0,  // Change this to select a different set by default
}
```

## Troubleshooting

### Models not loading?

1. **Check file paths** - Make sure the path in the config matches your actual file location
2. **Check scene names** - Single-file sets require correct scene names
3. **Check terminal output** - Look for loading errors
4. **Try the default "Scene0"** - Many exporters use this

### Models look weird?

You may need to adjust:

- **Scale** - Edit `render_pieces_system` in `plugin.rs`, change `Vec3::splat(0.5)` to a different value
- **Rotation** - Add `.with_rotation(Quat::from_rotation_y(std::f32::consts::PI))` to the transform
- **Position** - Adjust the `y` value in `Transform::from_xyz(x, y, z)`

### How do I inspect my GLTF file?

**Online viewers:**

- https://gltf-viewer.donmccurdy.com/
- https://sandbox.babylonjs.com/

**Desktop tools:**

- Blender (free)
- Microsoft 3D Viewer (Windows)

## Example: Adding the Quaternius Set

Let's say you downloaded the Quaternius chess set and converted it to GLTF:

```rust
// In AvailableChessSets::default()
sets.push((
    "Quaternius".to_string(),
    ChessSetConfig::IndividualFiles {
        base_path: "models/quaternius_chess".to_string(),
        file_names: ChessPieceFileNames::default(), // Uses standard names
    },
));
```

That's it! The game will automatically load from `models/quaternius_chess/pawn.glb`, etc.

## Advanced: Programmatic Set Selection

To switch sets from code:

```rust
fn switch_to_next_set(mut available_sets: ResMut<AvailableChessSets>) {
    available_sets.next_set();
    // The reload system will automatically trigger
}

fn switch_to_specific_set(mut available_sets: ResMut<AvailableChessSets>) {
    available_sets.set_by_name("Pia Leung");
}
```

## Future Plans

- [ ] UI button to cycle through sets in-game
- [ ] Preview thumbnails for each set
- [ ] Auto-detection of sets in the assets folder
- [ ] Per-player set selection (white vs black pieces)
- [ ] Download sets from URL
