# Chess Game Implementation

A complete chess game implementation for the Bevy Board Games platform, featuring AI opponents with multiple difficulty levels.

## Features

- ✅ Full chess rules implementation

  - All piece movements (pawns, knights, bishops, rooks, queens, kings)
  - Special moves (castling, en passant)
  - Check and checkmate detection
  - Stalemate detection
  - 50-move rule

- ✅ AI Opponent
  - Three difficulty levels (Easy, Medium, Hard)
  - Minimax algorithm with alpha-beta pruning
  - Position evaluation with:
    - Material counting
    - Piece-square tables
    - King safety analysis
    - Pawn structure evaluation
    - Piece mobility scoring

## Usage

### Basic Setup

```rust
use bevy::prelude::*;
use chess::ChessPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(ChessPlugin)
        .run();
}
```

### With AI Opponent

```rust
use bevy::prelude::*;
use chess::{ChessPlugin, AIPlugin, Difficulty};
use board_games_core::Player;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(ChessPlugin)
        .add_plugins(AIPlugin {
            player: Player::One,           // AI plays as black
            difficulty: Difficulty::Medium,
            delay_seconds: 0.8,            // Thinking animation delay
        })
        .run();
}
```

### Using Helper Functions

```rust
use bevy::prelude::*;
use chess::{ChessPlugin, create_ai_opponent, Difficulty};
use board_games_core::Player;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(ChessPlugin)
        // Easy to setup AI opponent
        .add_plugins(create_ai_opponent(Player::One, Difficulty::Hard))
        .run();
}
```

## AI Difficulty Levels

### Easy

- **Search Depth**: 2 plies
- **Evaluation**: Basic material counting only
- **Best For**: Beginners learning chess
- **Playing Style**: Makes obvious mistakes, doesn't plan ahead

### Medium

- **Search Depth**: 3 plies
- **Evaluation**: Material + positional awareness (piece-square tables)
- **Best For**: Intermediate players
- **Playing Style**: Solid positional play, some tactical awareness

### Hard

- **Search Depth**: 4 plies
- **Evaluation**: Full evaluation including:
  - Material and position
  - King safety (pawn shield, check detection)
  - Pawn structure (doubled pawns, passed pawns)
  - Piece mobility
- **Best For**: Advanced players
- **Playing Style**: Strong tactical and positional play

## Runtime Controls

You can toggle AI on/off or change difficulty during gameplay:

```rust
use bevy::prelude::*;
use chess::{toggle_ai, set_ai_difficulty, Difficulty, AIPlayer};

fn control_ai_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut ai_player: ResMut<AIPlayer>,
) {
    // Toggle AI on/off with 'A' key
    if keyboard.just_pressed(KeyCode::KeyA) {
        ai_player.enabled = !ai_player.enabled;
    }

    // Change difficulty with number keys
    if keyboard.just_pressed(KeyCode::Digit1) {
        ai_player.set_difficulty(Difficulty::Easy);
    }
    if keyboard.just_pressed(KeyCode::Digit2) {
        ai_player.set_difficulty(Difficulty::Medium);
    }
    if keyboard.just_pressed(KeyCode::Digit3) {
        ai_player.set_difficulty(Difficulty::Hard);
    }
}
```

## Architecture

The AI follows the same pattern as the Draughts AI:

- **`ai.rs`**: Core AI logic
  - `ChessAI` struct with minimax algorithm
  - Position evaluation functions
  - Piece-square tables
- **`ai_system.rs`**: Bevy integration
  - `AIPlayer` resource for state management
  - `ai_think_system`: Calculates best move when AI's turn
  - `ai_execute_move_system`: Executes move after thinking delay
  - `AIPlugin`: Bevy plugin to wire everything together

## Implementation Details

### Minimax with Alpha-Beta Pruning

The AI uses a classic minimax algorithm enhanced with:

- Alpha-beta pruning for efficiency (reduces search tree by ~50%)
- Move ordering (captures first) for better pruning
- Configurable search depth based on difficulty

### Position Evaluation

The evaluation function considers multiple factors:

1. **Material Balance** (100-900 points per piece)

   - Pawn: 100, Knight: 320, Bishop: 330
   - Rook: 500, Queen: 900, King: 20000

2. **Piece-Square Tables**

   - Encourages pieces toward good squares
   - Different tables for each piece type
   - Perspective-adjusted for both players

3. **King Safety** (Hard difficulty only)

   - Pawn shield bonus (+10 per pawn)
   - Check penalty (-50)

4. **Pawn Structure** (Hard difficulty only)

   - Doubled pawns penalty (-10 per extra)
   - Passed pawns bonus (+20)

5. **Mobility** (Hard difficulty only)
   - Rewards having more legal moves
   - +2 points per move advantage

### Performance Characteristics

- **Easy**: ~100-500 positions evaluated per move
- **Medium**: ~1,000-5,000 positions evaluated per move
- **Hard**: ~10,000-50,000 positions evaluated per move

Search depth is intentionally limited to maintain real-time performance while providing challenging gameplay.

## Testing

Run the tests with:

```bash
cargo test --package chess
```

The test suite includes:

- AI initialization and configuration
- Piece value verification
- Search depth validation
- Position evaluation correctness

## Future Enhancements

Potential improvements:

- Opening book integration
- Endgame tablebase support
- Iterative deepening for time management
- Transposition tables for position caching
- Quiescence search for tactical stability
- More sophisticated move ordering
- Parallel search (multi-threading)
