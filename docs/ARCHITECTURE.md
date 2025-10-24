# Architecture Overview

## System Design

The Board Games platform uses a modular, plugin-based architecture built on Bevy's Entity Component System (ECS).

## High-Level Architecture

```
┌─────────────────────────────────────────────────────────┐
│                     User Interface                       │
│  (Menus, Game Selection, Settings, HUD, Notifications)  │
└────────────────────┬────────────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────────────┐
│               Core Game Framework                        │
│  (State Management, Events, Board Abstraction)          │
└────┬─────────────┬─────────────┬────────────────────────┘
     │             │             │
┌────▼────┐  ┌────▼────┐  ┌────▼────┐
│Draughts │  │  Chess  │  │  Risk   │  ...more games
│ Plugin  │  │ Plugin  │  │ Plugin  │
└────┬────┘  └────┬────┘  └────┬────┘
     │             │             │
┌────▼─────────────▼─────────────▼────────────────────────┐
│                 Bevy Engine (ECS)                        │
│  (Rendering, Input, Audio, Networking)                  │
└────────────────────┬────────────────────────────────────┘
                     │
       ┌─────────────┴─────────────┐
       │                           │
┌──────▼──────┐           ┌───────▼────────┐
│   Native    │           │   WASM/WebGL   │
│   (wgpu)    │           │  (Web Browser) │
└─────────────┘           └────────────────┘
```

## Workspace Structure

```
bevy-board/
├── crates/
│   ├── board-games-core/      # Core framework
│   ├── board-games-native/    # Native binary
│   ├── board-games-wasm/      # WASM binary
│   ├── board-games-server/    # WebRTC signaling (future)
│   └── games/
│       ├── draughts/          # Draughts implementation
│       ├── chess/             # Chess (future)
│       └── ...
├── assets/                    # Game assets
├── www/                       # Web deployment
├── docs/                      # Documentation
└── build/                     # Build scripts
```

## Core Components

### 1. Core Game Framework (`board-games-core`)

**Responsibilities:**

- Define `BoardGame` trait for game implementations
- Provide common UI components (menus, dialogs, HUD)
- Manage application state (menu, in-game, paused, etc.)
- Define standard events (move attempted, game over, etc.)
- Provide board rendering utilities
- Handle input abstraction

**Key Abstractions:**

```rust
pub trait BoardGame {
    type Position;
    type Move;
    type GameState;

    fn name(&self) -> &'static str;
    fn new_game(&self) -> Self::GameState;
    fn valid_moves(&self, state: &Self::GameState) -> Vec<Self::Move>;
    fn make_move(&self, state: &mut Self::GameState, mv: &Self::Move) -> Result<(), GameError>;
    fn is_game_over(&self, state: &Self::GameState) -> bool;
    fn get_winner(&self, state: &Self::GameState) -> Option<Player>;
    fn current_player(&self, state: &Self::GameState) -> Player;
}
```

### 2. Game Implementations (`games/*`)

Each game is a separate crate that:

- Implements the `BoardGame` trait
- Provides a Bevy `Plugin` for registration
- Defines game-specific components and systems
- Handles 3D rendering and animations
- Implements game-specific UI elements

**Example: Draughts Plugin**

```rust
pub struct DraughtsPlugin;

impl Plugin for DraughtsPlugin {
    fn build(&self, app: &mut App) {
        app
            .insert_resource(DraughtsGameResource::default())
            .add_systems(OnEnter(AppState::InGame), setup_draughts_game)
            .add_systems(Update, (
                handle_piece_selection,
                handle_move_execution,
                render_board_system,
                render_pieces_system,
            ));
    }
}
```

### 3. Platform Binaries

**Native (`board-games-native`):**

- Full Bevy with dynamic linking for fast iteration
- Desktop windowing
- Native file system access
- Full GPU acceleration

**WASM (`board-games-wasm`):**

- WebGL2 rendering
- Canvas-based windowing
- Browser storage for saves
- Optimized bundle size

## State Management

### Application States

```rust
#[derive(States)]
pub enum AppState {
    MainMenu,       // Main menu screen
    GameSelection,  // Choose which game to play
    InGame,         // Active gameplay
    Settings,       // Settings screen
}
```

### Gameplay States

```rust
#[derive(States)]
pub enum GameplayState {
    WaitingForInput,    // Player can make a move
    ProcessingMove,     // Animating move/AI thinking
    GameOver,           // Game has ended
    Paused,             // Game is paused
}
```

## Event-Driven Architecture

All game interactions use Bevy events:

```rust
// User attempts to move a piece
MoveAttempted { player, from, to }

// Move is validated and executed
MoveCompleted { player, mv }

// Game ends with winner/draw
GameEnded { winner }

// UI events
PieceSelected { position, player }
ShowValidMoves { positions }
```

## 3D Rendering Pipeline

### Board Rendering

1. Generate board mesh (grid of squares)
2. Apply materials (alternating colors)
3. Position camera for optimal view
4. Add lighting (directional + ambient)

### Piece Rendering

1. Spawn pieces as 3D entities
2. Attach physics components (for interaction)
3. Add animations (selection, movement, capture)
4. Update positions based on game state

### Interaction

1. Raycast from mouse to 3D world
2. Detect board square intersection
3. Translate to game coordinate
4. Trigger appropriate events

## Networking Architecture (Future)

### WebRTC Multiplayer

```
┌─────────┐                    ┌─────────┐
│ Client  │◄───────────────────►│ Client  │
│   A     │   WebRTC P2P Data  │   B     │
└────┬────┘                    └────┬────┘
     │                              │
     │    WebSocket Signaling       │
     └───────────┬──────────────────┘
                 │
          ┌──────▼──────┐
          │  Signaling  │
          │   Server    │
          │ (Rust/Actix)│
          └─────────────┘
```

**Signaling Server Responsibilities:**

- Matchmaking and room management
- WebRTC peer connection setup (ICE, SDP)
- Player authentication
- Lobby management

**Client Networking:**

- Establish WebRTC data channel
- Synchronize game state
- Handle disconnects/reconnects
- Lag compensation

### State Synchronization

**Approach: Deterministic Lockstep**

- Both clients maintain identical game state
- Inputs are sent to peer
- Game advances only when both clients have inputs
- Hash-based validation for consistency

**Alternative: Server Authority** (for preventing cheating)

- Dedicated game server validates all moves
- Clients send move requests
- Server broadcasts validated state updates

## Data Flow

### Local Game Flow

```
User Input
    ↓
Input System (detect click/touch)
    ↓
Coordinate Translation (world → board)
    ↓
Event: PieceSelected / MoveAttempted
    ↓
Game Logic (validate move)
    ↓
Update Game State Resource
    ↓
Event: MoveCompleted
    ↓
Render System (update 3D entities)
    ↓
Display Updated Board
```

### Multiplayer Game Flow

```
Local Player Input
    ↓
Send Move via WebRTC
    ↓
Await Peer Move
    ↓
Both Moves Received
    ↓
Deterministic Update
    ↓
Verify State Hash
    ↓
Render Update
```

## Storage & Persistence

### Game Saves (Local)

- Serialized as JSON via serde
- Stored in browser LocalStorage (WASM)
- Stored in user config directory (Native)

### Format Example:

```json
{
  "game": "draughts",
  "variant": "standard",
  "state": {
    "board": [...],
    "current_player": "One",
    "move_history": [...]
  },
  "metadata": {
    "saved_at": "2025-10-24T12:00:00Z",
    "players": ["Alice", "Bob"]
  }
}
```

### Cloud Saves (Future)

- User authentication via OAuth
- REST API for save sync
- Conflict resolution strategy

## Performance Considerations

### WASM Optimizations

- Aggressive LTO and size optimization
- Feature flags to exclude unused code
- Lazy loading of game modules
- Asset streaming

### Native Optimizations

- Dynamic linking in development
- Profile-guided optimization for release
- Multi-threading for AI calculations
- GPU instancing for pieces

### Rendering

- Level-of-detail (LOD) for piece meshes
- Frustum culling
- Occlusion culling for complex boards
- Texture atlasing

## Testing Strategy

### Unit Tests

- Pure game logic (move validation, rules)
- Coordinate transformations
- State serialization/deserialization

### Integration Tests

- Full game playthrough
- State transitions
- Event propagation

### Visual Tests

- Screenshot comparison
- Layout verification

### Performance Tests

- Frame time budgets
- WASM bundle size limits
- Network latency simulation

## Security Considerations

### Input Validation

- All moves validated server-side (multiplayer)
- Sanitize player names and chat
- Rate limiting for actions

### Cheating Prevention

- Server-authoritative game state (online)
- Move validation on server
- Client-side prediction with reconciliation
- Replay verification

## Extensibility Points

### Adding a New Game

1. Create crate: `crates/games/your-game/`
2. Implement `BoardGame` trait
3. Create Bevy `Plugin`
4. Add rendering systems
5. Register in platform binaries
6. Add menu entry

### Custom Themes

1. Define material variants
2. Load custom assets
3. Apply via resource configuration
4. Persist user preference

### Mods/Plugins (Future)

- WASM plugin system
- Hot-reload in development
- Sandboxed execution
- API versioning

## Technology Stack

| Component     | Technology     | Rationale                                      |
| ------------- | -------------- | ---------------------------------------------- |
| Core Engine   | Bevy 0.14      | Modern ECS, WASM support, active development   |
| Rendering     | wgpu           | Cross-platform, WebGL2/WebGPU support          |
| Networking    | WebRTC         | P2P, low latency, NAT traversal                |
| Serialization | serde          | De-facto Rust standard, JSON/binary support    |
| Server        | Actix-web      | Fast, async, WebSocket support                 |
| AI            | Custom Minimax | Predictable, deterministic, no ML dependencies |

## Future Considerations

- **Mobile Support**: Touch controls, responsive UI
- **VR Mode**: Immersive board game experience
- **Procedural Content**: AI-generated scenarios
- **Blockchain**: NFT pieces, tournament prizes (controversial)
- **Streaming**: Twitch integration for tournaments
