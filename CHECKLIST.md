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

- [ ] Main menu buttons are clickable
- [ ] "Play" takes you to game selection
- [ ] "Draughts" starts the game
- [ ] ESC returns to main menu

### Game Board

- [ ] 3D board renders with alternating colors
- [ ] Pieces appear in starting positions
- [ ] Red/dark pieces visible
- [ ] Board is visible from camera angle

### Basic Interaction

- [ ] Can click on board (even if selection doesn't work yet)
- [ ] No crashes when clicking pieces
- [ ] Console shows debug output (optional)

## ☐ Phase 4: Fix Critical Issues (Development)

### Mouse Interaction

- [ ] Enable debug logging: `RUST_LOG=debug cargo run --bin board-games`
- [ ] Click on pieces, watch console for coordinate output
- [ ] Verify raycasting hits correct squares
- [ ] Fix coordinate transformation if needed

### Move Validation

- [ ] Select a piece (should have valid moves)
- [ ] Click destination square
- [ ] Piece should move if valid
- [ ] Invalid moves should be rejected

### Visual Feedback

- [ ] Selected piece should be visually distinct
- [ ] Valid move squares should be highlighted
- [ ] Move animations (nice-to-have)

## ☐ Phase 5: Complete Gameplay Loop

### Full Game Test

- [ ] Start new game
- [ ] Player One makes a move
- [ ] Turn switches to Player Two
- [ ] Player Two makes a move
- [ ] Continue until capture
- [ ] Test multi-jump captures
- [ ] Play until game over
- [ ] Winner is announced

### Edge Cases

- [ ] King promotion works
- [ ] Mandatory captures enforced
- [ ] No valid moves = game over
- [ ] Can start new game after completion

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
- Phase 4: 2-4 hours (debugging)
- Phase 5: 2-3 hours (polish)
- Phase 6: 1-2 hours (if doing WASM)
- Phase 7: 4-8 hours (nice-to-haves)
- Phase 8: 30 minutes

**Total Time to Playable**: ~4-8 hours of focused development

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
