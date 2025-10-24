# Bevy Board Games Project - Copilot Instructions

## Project Overview

This is a multi-board game platform built with Rust, Bevy engine, wgpu, and WASM support. The project is structured as a Cargo workspace with the initial game being draughts (checkers).

## Architecture Guidelines

### Project Structure

- **Core Library (`crates/board-games-core/`)**: Common game framework, state management, board abstraction
- **Native Binary (`crates/board-games-native/`)**: Desktop application using Bevy with native windowing
- **WASM Binary (`crates/board-games-wasm/`)**: Web application compiled to WebAssembly
- **Game Implementations (`crates/games/`)**: Individual game logic (draughts, chess, etc.)
- **Assets (`assets/`)**: Sprites, sounds, fonts, and other game resources
- **Build Scripts (`build/`)**: Platform-specific build configurations

### Coding Standards

#### Bevy Best Practices

- Use Systems for game logic, Components for data, Resources for global state
- Implement proper ECS patterns with query filters and change detection
- Use Bevy's built-in state management with `States` trait
- Leverage Bevy's event system for game interactions
- Follow Bevy's plugin architecture for modular game features

#### Rust Conventions

- Follow standard Rust naming conventions (snake_case for functions/variables, PascalCase for types)
- Use `#[derive(Component)]` for ECS components
- Implement `Default` trait where appropriate
- Use `Result<T, E>` for error handling
- Prefer composition over inheritance using traits and generics

#### Board Game Architecture

- Abstract board games using a common `BoardGame` trait
- Implement turn-based state management with `GameState` enum
- Use coordinate systems appropriate for each game (algebraic notation, grid coordinates)
- Separate game logic from rendering/input handling
- Implement game rules as pure functions where possible

### WASM Considerations

- Use `wasm-bindgen` for JavaScript interop
- Minimize bundle size by avoiding unnecessary dependencies in WASM builds
- Handle async operations carefully (no `std::thread`, use Bevy's async systems)
- Test both native and WASM builds regularly
- Use feature flags to conditionally compile platform-specific code

### Game Implementation Patterns

#### State Management

```rust
#[derive(States, Debug, Clone, Eq, PartialEq, Hash, Default)]
enum GameState {
    #[default]
    Menu,
    Playing,
    Paused,
    GameOver,
}
```

#### Board Representation

- Use consistent coordinate systems across games
- Implement efficient move generation and validation
- Store game history for undo/redo functionality
- Use bitboards for performance-critical games when appropriate

#### Input Handling

- Support both mouse and touch input for WASM compatibility
- Implement click-and-drag for piece movement
- Provide keyboard shortcuts for common actions
- Handle input validation at the UI layer

### Dependencies Management

- Pin Bevy version for stability
- Use workspace dependencies to avoid version conflicts
- Minimize external dependencies, especially for WASM builds
- Prefer `no-std` compatible crates when possible

### Testing Strategy

- Unit tests for game logic (rules, move validation, win conditions)
- Integration tests for full game flows
- Visual regression tests for UI changes
- Cross-platform testing (native + WASM)

### Performance Considerations

- Profile both native and WASM builds
- Use Bevy's built-in profiling tools
- Optimize asset loading for web deployment
- Implement level-of-detail for complex board representations

### Documentation Requirements

- Document all public APIs with rustdoc
- Include code examples for game implementation patterns
- Maintain architectural decision records (ADRs) for major choices
- Keep README updated with build instructions and game rules

## Development Workflow

1. Implement game logic as pure Rust functions first
2. Add Bevy components and systems for ECS integration
3. Create UI systems for player interaction
4. Test on both native and WASM targets
5. Add assets and polish visual presentation
6. Update documentation and examples

## Common Patterns to Follow

- Use Bevy's change detection to minimize unnecessary updates
- Implement games as Bevy plugins for modularity
- Use resource-based configuration for game settings
- Follow the "Pure ECS" pattern where possible
- Separate concerns: Logic → ECS → Rendering → Input
