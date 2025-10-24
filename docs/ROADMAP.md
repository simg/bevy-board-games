# Project Roadmap

## Phase 1: Core Draughts Game ✓ (Current)

**Goal**: Basic playable draughts game with 3D graphics

### Completed

- [x] Project structure with Cargo workspace
- [x] Core game framework (ECS, state management, events)
- [x] Draughts game logic (rules, moves, captures)
- [x] 3D rendering system with Bevy
- [x] Basic UI (main menu, game selection)
- [x] Native and WASM build configurations
- [x] Mouse interaction with 3D board (raycasting)
- [x] Move validation and highlighting (visual feedback)
- [x] Turn-based gameplay (local human vs human)
- [x] Turn indicator UI
- [x] Camera controls (zoom, pan, rotate, view presets)

### In Progress

- [ ] Win condition detection and game over screen
- [ ] Multi-jump capture testing
- [ ] King piece promotion animation

### Next Steps

- [ ] Visual polish (animations, effects)
- [ ] Sound effects for moves
- [ ] King piece promotion animation

## Phase 2: Draughts Variants & Features

**Goal**: Multiple draughts variants and quality-of-life features

### Features

- [ ] Multiple draughts variants:
  - [ ] International Draughts (10x10)
  - [ ] Russian Draughts (8x8, different rules)
  - [ ] Brazilian Draughts
  - [ ] Pool Checkers
- [ ] Move history display
- [ ] Undo/Redo functionality
- [ ] Save/Load game state (JSON format)
- [ ] Game replay system
- [ ] Scenario editor for custom positions
- [ ] Tutorial mode for beginners

## Phase 3: AI Opponent

**Goal**: Computer opponent with adjustable difficulty

### Features

- [ ] Minimax algorithm with alpha-beta pruning
- [ ] Difficulty levels (Easy, Medium, Hard, Expert)
- [ ] Position evaluation heuristics
- [ ] Opening book for common positions
- [ ] Monte Carlo Tree Search (MCTS) for advanced AI
- [ ] AI move hints for learning
- [ ] Analysis mode showing AI's evaluation

## Phase 4: Networked Multiplayer (WebRTC)

**Goal**: Play online against other players

### Architecture

- [ ] WebRTC server component (Rust + Actix-web):
  - [ ] Signaling server for peer discovery
  - [ ] STUN/TURN server integration
  - [ ] Matchmaking system
  - [ ] Room creation and joining
- [ ] Client-side networking:
  - [ ] WebRTC data channel integration
  - [ ] Game state synchronization
  - [ ] Lag compensation
  - [ ] Reconnection handling
- [ ] Features:
  - [ ] Friend invitations
  - [ ] Spectator mode
  - [ ] Chat system
  - [ ] Player profiles

### Server Structure

```
crates/
└── board-games-server/
    ├── src/
    │   ├── main.rs
    │   ├── signaling.rs
    │   ├── matchmaking.rs
    │   └── rooms.rs
    ├── Cargo.toml
    └── README.md
```

## Phase 5: Additional Board Games

**Goal**: Platform for multiple classic board games

### Games

- [ ] Chess
  - [ ] Standard chess rules
  - [ ] Chess variants (Chess960, Crazyhouse, etc.)
  - [ ] PGN import/export
- [ ] Risk
  - [ ] World map board
  - [ ] Dice rolling mechanics
  - [ ] Territory control
- [ ] Monopoly
  - [ ] Property trading
  - [ ] Chance/Community Chest cards
  - [ ] Multiplayer economy
- [ ] Extensible plugin system for adding arbitrary games

### Shared Infrastructure

- [ ] Common 3D asset pipeline
- [ ] Unified UI theme across all games
- [ ] Shared networking layer
- [ ] Cross-game player statistics

## Phase 6: Scoring & Competitive Features

**Goal**: Global competitive platform

### Features

- [ ] Universal scoring system across all games
- [ ] ELO rating system per game
- [ ] Overall player ranking/league table
- [ ] Achievements and badges
- [ ] Season-based competitive play
- [ ] Tournaments and brackets
- [ ] Spectator mode for high-level matches
- [ ] Replay sharing and commenting
- [ ] Player statistics dashboard

### Backend Requirements

- [ ] PostgreSQL database for persistent data
- [ ] User authentication (OAuth, email/password)
- [ ] REST API for scores and rankings
- [ ] Admin dashboard for tournament management

## Phase 7: Visual & UX Polish

**Goal**: Premium gaming experience

### Features

- [ ] Multiple 3D themes (classic, modern, minimalist)
- [ ] Custom board textures and piece designs
- [ ] Particle effects for moves and captures
- [ ] Smooth camera transitions
- [ ] Accessibility features:
  - [ ] Screen reader support
  - [ ] Colorblind modes
  - [ ] Keyboard-only navigation
  - [ ] Adjustable UI scale
- [ ] Mobile responsive design for web version
- [ ] Touch controls optimization
- [ ] Background music and ambient sounds
- [ ] Settings persistence (local storage)

## Phase 8: Advanced Editor & Content Creation

**Goal**: Community-driven content

### Features

- [ ] Advanced scenario editor:
  - [ ] Drag-and-drop piece placement
  - [ ] Custom rules configuration
  - [ ] Victory condition editor
  - [ ] AI behavior scripting (Lua/WASM)
- [ ] Share custom scenarios online
- [ ] Workshop-style community hub
- [ ] Mod support for custom games
- [ ] Asset import tools (3D models, textures)

## Technical Debt & Infrastructure

### Ongoing

- [ ] Comprehensive unit test coverage (>80%)
- [ ] Integration tests for multiplayer
- [ ] Performance profiling and optimization
- [ ] WASM bundle size optimization
- [ ] CI/CD pipeline (GitHub Actions)
- [ ] Automated releases
- [ ] Documentation (rustdoc)
- [ ] Example scenarios and tutorials
- [ ] Benchmarking suite

### Future Considerations

- [ ] Mobile apps (iOS/Android) using Bevy
- [ ] Console port (Steam Deck optimization)
- [ ] VR support for immersive board gaming
- [ ] Procedural board generation
- [ ] Board game notation standard
- [ ] Internationalization (i18n)
- [ ] Cloud save synchronization

## Technology Decisions

### WebRTC Choice

- **Pros**: Peer-to-peer, low latency, NAT traversal
- **Cons**: Requires signaling server, browser compatibility
- **Alternative**: WebSocket with relay server (backup option)

### 3D Rendering

- **Current**: Bevy + wgpu (WebGL2 for browser)
- **Future**: Consider WebGPU when broadly available

### State Management

- **Current**: Local game state with event-driven updates
- **Multiplayer**: CRDT or deterministic lockstep (TBD)

## Success Metrics

### Phase 1

- [ ] Game is playable locally
- [ ] Builds successfully on Linux, macOS, Windows, and WASM
- [ ] No critical bugs in core gameplay

### Phase 4

- [ ] Sub-100ms latency for online matches
- [ ] 99% uptime for signaling server
- [ ] Successful game completion rate >95%

### Phase 6

- [ ] 1000+ registered players
- [ ] 10+ active games at any time
- [ ] Average session length >15 minutes

## Contributing

See individual phase documentation in `docs/phases/` for detailed task breakdown and contribution opportunities.
