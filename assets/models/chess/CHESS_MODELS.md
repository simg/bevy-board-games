# Chess Piece 3D Models

## Recommended Sources

### Option 1: Poly Pizza (Easiest - No Conversion!)
- **URL**: https://poly.pizza/ (search for "chess")
- **License**: CC0 (Public Domain) for most models
- **Format**: GLTF/GLB ready to use
- **Style**: Various styles available
- **Advantage**: No conversion needed!

### Option 2: Quaternius Chess Set (High Quality - CC0)
- **URL**: https://quaternius.com/packs/ultimatechess.html
- **License**: CC0 (Public Domain)
- **Format**: FBX/OBJ (needs conversion to GLTF)
- **Style**: Stylized, professional, game-ready
- **Advantage**: Consistent set, excellent quality

### Option 3: Sketchfab
Search for "chess pieces" with filters:
- **URL**: https://sketchfab.com/search?q=chess+pieces&type=models
- **License Filter**: Creative Commons
- **Download Format**: Choose GLTF
- **Style**: Highly detailed options available

## Recommended: Low Poly Chess by Quaternius on Sketchfab
- **URL**: https://sketchfab.com/3d-models/low-poly-chess-set-867a4b5cb4d84bbdb9969b7418e2d568
- **Author**: Quaternius
- **License**: CC0 (Public Domain)
- **Format**: GLTF/GLB
- **Features**: Complete set in one file

### Option 4: CGTrader Free Models
- **URL**: https://www.cgtrader.com/free-3d-models/sports/toy/chess
- **License**: Various (check each model)
- **Format**: Multiple formats including GLTF
- **Style**: Many options

## Directory Structure

Place downloaded models in this directory structure:

```
assets/models/chess/
├── pawn_white.glb
├── knight_white.glb
├── bishop_white.glb
├── rook_white.glb
├── queen_white.glb
├── king_white.glb
├── pawn_black.glb
├── knight_black.glb
├── bishop_black.glb
├── rook_black.glb
├── queen_black.glb
└── king_black.glb
```

OR if the model comes as a single file with all pieces:

```
assets/models/chess/
└── chess_set.glb
```

## Converting Models

If you download FBX or OBJ files, convert them to GLTF using:

**Blender** (free):

1. Open Blender
2. Import the model (File → Import → FBX/OBJ)
3. Export as GLTF (File → Export → glTF 2.0)
4. Choose "Binary (.glb)" format

**Online Converter**:

- https://products.aspose.app/3d/conversion/fbx-to-gltf

## Quick Start - Using Poly Pizza (Easiest)

1. Visit: https://poly.pizza/
2. Search for each chess piece type: "chess pawn", "chess knight", etc.
3. Download GLB files (already in correct format!)
4. Save to `assets/models/chess/`
5. Rename files to:
   - `pawn.glb`
   - `knight.glb`
   - `bishop.glb`
   - `rook.glb`
   - `queen.glb`
   - `king.glb`

**Pro tip**: Pick models from the same artist or similar style for consistency!

## Quick Start - Using Quaternius

1. Download: https://quaternius.com/packs/ultimatechess.html
2. Extract the archive
3. Convert FBX files to GLTF:
   - Online: https://products.aspose.app/3d/conversion/fbx-to-gltf
   - Or use Blender (File → Import FBX → Export glTF)
4. Copy converted GLB files to `assets/models/chess/`
5. Rename to match required names (see above)

## Implementation Notes

The code will need to:

1. Load GLTF/GLB files using Bevy's asset loader
2. Apply white/black materials to the models
3. Handle model scaling to fit the board
4. Potentially adjust lighting for better appearance
