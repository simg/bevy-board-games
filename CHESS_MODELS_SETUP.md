# Chess Piece Models Setup

## Current Status

The chess game now supports both:

1. **Procedural meshes** (built-in, always available)
2. **GLTF 3D models** (higher quality, requires downloading)

The game will automatically use GLTF models if they're available, otherwise it falls back to procedural meshes.

## Quick Setup with Quaternius Assets (Easiest - CC0)

**RECOMMENDED**: Quaternius provides excellent free game assets under CC0 license (public domain).

### Step 1: Download

Visit: **https://quaternius.com/packs/ultimatechess.html**

Click "Download" (it's free, no account needed)

Alternative direct download: **https://drive.google.com/drive/folders/1cA7uwWG8PdK-6hcOc6QMEtcV66xwQ6TN**

### Step 2: Convert to GLTF

The download comes in FBX/OBJ format. You'll need to convert to GLTF:

**Option A: Online Converter (Quickest)**

1. Visit: **https://products.aspose.app/3d/conversion/fbx-to-gltf**
2. Upload each chess piece FBX file
3. Convert to GLB format
4. Download and save to `assets/models/chess/`
5. Rename files to match: `pawn.glb`, `knight.glb`, `bishop.glb`, `rook.glb`, `queen.glb`, `king.glb`

**Option B: Use Blender (Free, More Control)**

1. Download Blender: https://www.blender.org/download/
2. Open Blender
3. Delete default objects (select all with A, delete with X)
4. File → Import → FBX
5. Select a chess piece
6. File → Export → glTF 2.0
7. Choose:
   - Format: "Binary (.glb)"
   - Include: Limit to "Selected Objects"
8. Save to `assets/models/chess/` with appropriate name
9. Repeat for each piece

### Alternative Easy Method: Poly Pizza (No Conversion Needed!)

**EASIEST OPTION - Already in GLTF format!**

⚠️ **IMPORTANT**: Download **individual pieces**, not complete chess sets!

Visit: **https://poly.pizza/**

Search for **individual pieces** and download them separately:

- Search "chess pawn" → download ONE pawn model
- Search "chess knight" → download ONE knight model
- Search "chess bishop" → download ONE bishop model
- etc.

**DO NOT download**:

- ❌ Complete chess sets (all 32 pieces)
- ❌ Chess boards with pieces
- ❌ Files with names like "Chess Set" or "Complete Chess"

Save each piece to `assets/models/chess/` and rename to:

- `pawn.glb`, `knight.glb`, `bishop.glb`, `rook.glb`, `queen.glb`, `king.glb`

**Pick models that look similar in style for consistency!**

## Alternative: CGTrader Free Models

CGTrader has many free chess piece models.

Visit: **https://www.cgtrader.com/free-3d-models/sports/toy/chess**

Filter by:

- Price: Free
- Format: GLTF or OBJ/FBX (if you can convert)

Download and place in `assets/models/chess/`

## Alternative: Sketchfab (Detailed Models - Requires Account)

For highly detailed, professional models:

### Recommended Models

**Low Poly Chess Set by Quaternius** (on Sketchfab too):

- URL: https://sketchfab.com/3d-models/low-poly-chess-set-867a4b5cb4d84bbdb9969b7418e2d568
- License: CC0 (Public Domain)
- Single file with all pieces

**Chess Set by Kay Lousberg**:

- URL: https://sketchfab.com/3d-models/chess-set-2e726b7e96294b27b9cbe7cd00bb16f4
- License: CC Attribution (free to use, must credit)

### Steps:

1. Create free Sketchfab account
2. Click "Download 3D Model"
3. Select "glTF" or "Binary glTF" format
4. Extract the downloaded files
5. Copy the individual piece GLB files to `assets/models/chess/`
6. Rename to match: `pawn.glb`, `knight.glb`, `bishop.glb`, `rook.glb`, `queen.glb`, `king.glb`

## Quick Option: Use OpenGameArt

Visit: **https://opengameart.org/**

Search: "chess 3d"

Look for GLTF/GLB or OBJ files. Some good options:

- Low-poly sets (easier to work with)
- Individual pieces (not complete boards)

## Alternative: Quaternius Chess Set

Another excellent free option with more stylized pieces.

### Step 1: Download

Visit: https://quaternius.com/packs/ultimatechess.html

Click "Download" (free)

### Step 2: Convert to GLTF

The download comes in FBX format. You'll need to convert to GLTF:

**Option A: Use Blender (Free)**

1. Download Blender: https://www.blender.org/download/
2. Open Blender
3. File → Import → FBX
4. Select a piece
5. File → Export → glTF 2.0
6. Choose "Binary (.glb)" format
7. Save to `assets/models/chess/`

**Option B: Online Converter**
Visit: https://products.aspose.app/3d/conversion/fbx-to-gltf

- Upload the FBX file
- Download the GLB file
- Save to `assets/models/chess/`

## Alternative: Sketchfab (Detailed Models)

For highly detailed, professional models:

### Recommended Model

Kay Lousberg's Chess Set:

- URL: https://sketchfab.com/3d-models/chess-set-2e726b7e96294b27b9cbe7cd00bb16f4
- License: CC Attribution (free to use, must credit)

### Steps:

1. Create free Sketchfab account
2. Click "Download 3D Model"
3. Select "glTF" format
4. Extract the downloaded files
5. Copy the individual piece GLB files to `assets/models/chess/`
6. Rename to match: `pawn.glb`, `knight.glb`, `bishop.glb`, `rook.glb`, `queen.glb`, `king.glb`

## File Structure

Your final directory should look like:

```
bevy-board/
└── assets/
    └── models/
        └── chess/
            ├── pawn.glb
            ├── knight.glb
            ├── bishop.glb
            ├── rook.glb
            ├── queen.glb
            └── king.glb
```

## Testing

After adding models:

1. Build: `./build-native.sh`
2. Run the game
3. Select "Chess" from the menu
4. You should see the 3D models instead of simple shapes

## Adjusting Scale

If the models appear too large or small, edit `crates/games/chess/src/plugin.rs`:

Find the line:

```rust
.with_scale(Vec3::splat(0.5))
```

Change `0.5` to a different value:

- Smaller number = smaller pieces (e.g., `0.3`)
- Larger number = larger pieces (e.g., `0.8`)

## Troubleshooting

### Models not loading?

1. Check the file names match exactly: `pawn.glb`, `knight.glb`, etc.
2. Make sure files are in `assets/models/chess/` directory
3. Check terminal output for loading errors

### Models look wrong?

- Some models may need rotation adjustment
- Some models may need different scaling
- Open an issue and we can help!

### Want to use your own models?

Place any GLTF/GLB chess pieces in `assets/models/chess/` with the correct names.
The game will use them automatically!

## Material Quality

The game applies improved materials to pieces:

- **White pieces**: Bright with low metallic, smooth finish
- **Black pieces**: Dark with slight metallic and emissive glow for visibility
- **Lighting**: Three-point lighting setup for better piece definition

## License Compliance

If using assets that require attribution:

### Quaternius Assets

- License: CC0 (Public Domain)
- Attribution: Not required but appreciated
- Add to credits: "Chess pieces by Quaternius (quaternius.com)"

### Poly Pizza Assets

- License: CC0 (Public Domain) - check individual models
- Attribution: Check individual model pages

### Sketchfab Assets

- License: Varies by model (check before downloading)
- Usually requires: "Model by [Artist Name] on Sketchfab"
- Add attribution to your project's credits/readme

### CGTrader Assets

- License: Check individual model license
- Some require attribution, some are fully free

## My Personal Recommendation

**For quickest setup**: Use Poly Pizza

1. Visit https://poly.pizza/
2. Search "chess pawn", download a GLB
3. Search "chess knight", download a GLB
4. Repeat for all 6 piece types
5. Make sure they're similar style
6. Drop in `assets/models/chess/`
7. Done! No conversion needed.

**For best quality**: Use Quaternius + online converter

- Consistent style
- Game-ready models
- Just needs one conversion step
