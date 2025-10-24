# Development Setup Guide

## Prerequisites

### 1. Install Rust

The project requires Rust 1.70 or later. Install using rustup:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

Verify installation:

```bash
rustc --version
cargo --version
```

### 2. Add WASM Target (for browser builds)

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli
```

### 3. Install System Dependencies

#### Linux (Ubuntu/Debian)

```bash
sudo apt-get update
sudo apt-get install -y \
    build-essential \
    pkg-config \
    libasound2-dev \
    libudev-dev \
    libxcb-render0-dev \
    libxcb-shape0-dev \
    libxcb-xfixes0-dev \
    libxkbcommon-dev \
    libssl-dev
```

**What these are for:**

- `libasound2-dev` - ALSA audio support (for sound effects)
- `libudev-dev` - Device detection (keyboard, mouse, gamepads)
- `libxcb-*` - X11 window system libraries
- Others - Standard build tools and dependencies

**Note:** This project uses X11 instead of Wayland by default. If you prefer Wayland, you can add `libwayland-dev` and enable the `wayland` feature in `crates/board-games-core/Cargo.toml`.

#### Linux (Fedora)

```bash
sudo dnf install -y \
    gcc \
    alsa-lib-devel \
    systemd-devel \
    libxcb-devel \
    libxkbcommon-devel \
    openssl-devel
```

#### macOS

```bash
# Rust and build tools should work out of the box
# Optionally install wasm-opt for optimization:
brew install binaryen
```

#### Windows

No additional dependencies needed beyond Rust toolchain.

## Building the Project

### Native Desktop Build

```bash
# Development build (fast compile, slower runtime)
cargo run --bin board-games

# Release build (optimized)
./build-native.sh
# or manually:
cargo build --release --bin board-games
./target/release/board-games
```

### WASM Browser Build

```bash
# Build for web
./build-wasm.sh

# Or manually:
cargo build --target wasm32-unknown-unknown --release --package board-games-wasm
wasm-bindgen --out-dir www/pkg --target web target/wasm32-unknown-unknown/release/board_games_wasm.wasm

# Serve locally
cd www && python -m http.server 8000
# Then open http://localhost:8000 in your browser
```

## Development Workflow

### Running Tests

```bash
# Run all tests
cargo test

# Run tests for a specific crate
cargo test -p draughts
cargo test -p board-games-core
```

### Code Formatting

```bash
# Check formatting
cargo fmt --check

# Auto-format code
cargo fmt
```

### Linting

```bash
# Run Clippy linter
cargo clippy -- -D warnings
```

### Hot Reload (Native Development)

The native build uses Bevy's dynamic linking feature for faster iteration:

```bash
cargo run --bin board-games
# Code changes will compile faster on subsequent runs
```

## VS Code Setup

### Recommended Extensions

- `rust-analyzer` - Rust language server
- `CodeLLDB` - Debugger for Rust
- `Even Better TOML` - TOML file support

### Debug Configuration

Create `.vscode/launch.json`:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "type": "lldb",
      "request": "launch",
      "name": "Debug Board Games",
      "cargo": {
        "args": ["build", "--bin=board-games", "--package=board-games-native"],
        "filter": {
          "name": "board-games",
          "kind": "bin"
        }
      },
      "args": [],
      "cwd": "${workspaceFolder}"
    }
  ]
}
```

## Troubleshooting

### Linux: Window doesn't appear

- Ensure X11 or Wayland display server is running
- Check `DISPLAY` environment variable is set

### WASM: White screen in browser

- Open browser console (F12) to see error messages
- Ensure `www/pkg/` contains the built WASM files
- Check browser console for WASM loading errors

### Build Errors

```bash
# Clean build artifacts and rebuild
cargo clean
cargo build
```

### Performance Issues

- Use release builds for testing game performance
- Development builds are significantly slower

## Next Steps

See [README.md](../README.md) for project overview and architecture.
See [CONTRIBUTING.md](../CONTRIBUTING.md) for contribution guidelines (if available).
