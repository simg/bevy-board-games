# Quick Start Checklist

Use this checklist to get your Board Games platform up and running.

## ☐ Phase 1: Environment Setup

### Install Prerequisites

- [ ] Install Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- [ ] Restart terminal or run: `source $HOME/.cargo/env`
- [ ] Verify: `rustc --version` should show 1.70 or later
- [ ] Install system dependencies (Ubuntu/Debian):
  ```bash
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config \
      libasound2-dev libudev-dev \
      libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
      libxkbcommon-dev libssl-dev
  ```
  _(See docs/SETUP.md for other Linux distributions)_

### Verify Installation

- [ ] Run: `cargo --version`
- [ ] Run: `rustc --version`
- [ ] Both commands should complete without errors

## ☐ Phase 2: Build Native Version

### First Build (Takes 10-15 minutes)

- [ ] Navigate to project: `cd /home/sgardner/development/ai-hack-day/bevy-board`
- [ ] Run: `cargo build`
- [ ] Wait for compilation (grab coffee ☕)
- [ ] Should complete without errors

### Run the Game

- [ ] Run: `cargo run --bin board-games`
- [ ] Window should open
- [ ] Main menu should appear
- [ ] Click "Play" button
- [ ] Click "Draughts" button
- [ ] 3D board should render

### Troubleshooting

- [ ] If window doesn't appear, check DISPLAY variable (Linux)
- [ ] If errors occur, run: `cargo clean && cargo build`
- [ ] Check docs/SETUP.md troubleshooting section

## ☐ Phase 3: Test Core Functionality

### UI Navigation

- [x] Main menu buttons are clickable
- [x] "Play" takes you to game selection
- [x] "Draughts" starts the game
- [x] ESC returns to main menu

### Game Board

- [x] 3D board renders with alternating colors
- [x] Pieces appear in starting positions
- [x] Red/dark pieces visible
- [x] Board is visible from camera angle
- [x] Pieces properly centered in squares
- [x] Camera positioned from player's perspective

### Basic Interaction

- [x] Can click on board
- [x] Mouse hover detection works
- [x] No crashes when clicking pieces
- [x] Console shows debug output

## ☐ Phase 4: Piece Selection & Movement (COMPLETED)

### Mouse Interaction

- [x] Click on pieces to select them
- [x] Selected piece shows yellow highlight
- [x] Valid moves show green highlights
- [x] Hover shows blue highlight on squares
- [x] Raycasting correctly detects board coordinates
- [x] Coordinate transformation working properly

### Move Validation

- [x] Select a piece (shows valid moves)
- [x] Click destination square
- [x] Piece moves to valid destination
- [x] Invalid moves are rejected
- [x] Captures work correctly
- [x] Turn switches after valid move

### Visual Feedback

- [x] Selected piece has yellow highlight
- [x] Valid move squares have green highlights
- [x] Hover feedback shows blue highlight
- [x] Turn indicator in top-right corner
- [x] Turn indicator changes color with player

## ☐ Phase 5: Complete Gameplay Loop

### Full Game Test

- [x] Start new game
- [x] Player One makes a move
- [x] Turn switches to Player Two
- [x] Player Two makes a move
- [x] Pieces capture correctly
- [x] Pieces capture correctly
- [ ] Test multi-jump captures
- [ ] Play until game over
- [ ] Winner is announced

### Edge Cases

- [ ] King promotion works
- [ ] Mandatory captures enforced
- [ ] No valid moves = game over
- [ ] Can start new game after completion

### Camera Controls

- [x] Mouse wheel zoom works
- [x] WASD/Arrow keys pan camera
- [x] Middle mouse drag rotates camera
- [x] Right mouse drag pans camera
- [x] NumPad 5 resets to player view
- [x] Other NumPad keys change view angles

## ☐ Phase 6: WASM Build (Optional)

### Setup WASM Tools

- [ ] Install target: `rustup target add wasm32-unknown-unknown`
- [ ] Install wasm-bindgen: `cargo install wasm-bindgen-cli`
- [ ] Verify: `wasm-bindgen --version`

### Build for Web

- [ ] Run: `./build-wasm.sh`
- [ ] Check www/pkg/ directory contains .wasm and .js files
- [ ] Start server: `cd www && python -m http.server 8000`
- [ ] Open browser: http://localhost:8000
- [ ] Game should load in browser

### Browser Testing

- [ ] Test in Chrome/Chromium
- [ ] Test in Firefox
- [ ] Test in Safari (if on macOS)
- [ ] Check browser console for errors

## ☐ Phase 7: Add Features

### Quality of Life

- [ ] Add turn indicator text
- [ ] Show captured pieces count
- [ ] Add move history display
- [ ] Implement undo button

### Visual Polish

- [ ] Add move animations
- [ ] Add capture animations
- [ ] Add sound effects (optional)
- [ ] Improve lighting

### Gameplay Features

- [ ] Save game state
- [ ] Load saved games
- [ ] Game replay mode
- [ ] Statistics tracking

## ☐ Phase 8: Share & Deploy

### Repository

- [ ] Initialize git: `git init`
- [ ] Add files: `git add .`
- [ ] Commit: `git commit -m "Initial commit: Board games platform"`
- [ ] Push to GitHub/GitLab

### Deploy Web Version

- [ ] Build optimized WASM
- [ ] Test locally
- [ ] Deploy to hosting (GitHub Pages, Netlify, Vercel)
- [ ] Share link with friends
- [ ] Gather feedback

## 🎯 Success Criteria

You've successfully completed setup when:

- ✅ Game runs without crashes
- ✅ Can play a full game of draughts
- ✅ Winner is correctly determined
- ✅ Can start new games
- ✅ (Bonus) Works in web browser

## 📝 Notes

**Estimated Time by Phase:**

- Phase 1: 15 minutes
- Phase 2: 20 minutes (first build is slow)
- Phase 3: 5 minutes
- Phase 4: ✅ COMPLETED (piece selection & movement working)
- Phase 5: 1-2 hours (remaining: multi-jump, game over UI)
- Phase 6: 1-2 hours (if doing WASM)
- Phase 7: 4-8 hours (nice-to-haves)
- Phase 8: 30 minutes

**Total Time to Playable**: ✅ Game is now playable! Remaining time for polish: ~2-4 hours

## 🆘 Getting Stuck?

1. Check docs/GETTING_STARTED.md for detailed guidance
2. Review docs/ARCHITECTURE.md to understand the code
3. Look at console output for error messages
4. Use `cargo clippy` for code suggestions
5. Search Bevy documentation and examples

## 🎉 Next Steps After Completion

Once you've checked all boxes:

1. Review docs/ROADMAP.md for next features
2. Consider adding AI opponent
3. Plan multiplayer implementation
4. Add more board games
5. Build your competitive gaming platform!

---

**Current Status**: [ ] Not Started | [ ] In Progress | [ ] Complete

**Date Started**: \***\*\_\_\_\*\***

**Date Completed**: \***\*\_\_\_\*\***
