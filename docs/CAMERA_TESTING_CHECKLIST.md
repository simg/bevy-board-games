# Camera Controls Testing Checklist

Use this checklist after building to verify all camera controls work correctly.

## Build and Launch

- [ ] Run `cargo build --bin board-games` (compiles successfully)
- [ ] Run `cargo run --bin board-games` (launches without errors)
- [ ] Navigate to game: Main Menu → Play → Draughts
- [ ] 3D board appears with pieces

---

## 🔍 ZOOM CONTROLS

### Mouse Wheel

- [ ] Scroll wheel up = camera zooms in (gets closer)
- [ ] Scroll wheel down = camera zooms out (gets farther)
- [ ] Zoom is smooth and responsive
- [ ] Zoom stops at minimum distance (~4 units)
- [ ] Zoom stops at maximum distance (~20 units)

### Keyboard (Main Keys)

- [ ] Press `+` (or `=`) = camera zooms in
- [ ] Press `-` = camera zooms out
- [ ] Holding key provides continuous zoom
- [ ] Zoom speed feels reasonable

### Keyboard (Numpad)

- [ ] Press `Numpad +` = camera zooms in
- [ ] Press `Numpad -` = camera zooms out
- [ ] Numpad works same as main keyboard

---

## ↔️ PAN CONTROLS (Move Camera Target)

### Keyboard (WASD)

- [ ] Press `W` = camera target moves forward (away from you)
- [ ] Press `S` = camera target moves backward (toward you)
- [ ] Press `A` = camera target moves left
- [ ] Press `D` = camera target moves right
- [ ] Holding keys provides smooth continuous movement
- [ ] Movement respects current camera rotation

### Keyboard (Arrow Keys)

- [ ] Press `↑` = camera target moves forward
- [ ] Press `↓` = camera target moves backward
- [ ] Press `←` = camera target moves left
- [ ] Press `→` = camera target moves right
- [ ] Arrow keys work identically to WASD

### Mouse (Middle Button)

- [ ] Hold middle mouse button (scroll wheel click)
- [ ] Drag mouse left/right = pans camera left/right
- [ ] Drag mouse up/down = pans camera forward/backward
- [ ] Release button = panning stops
- [ ] Panning is smooth and follows mouse movement

---

## 🔄 ROTATION CONTROLS (Orbit Camera)

### Mouse (Right Button)

- [ ] Hold right mouse button
- [ ] Drag mouse left = camera orbits counterclockwise
- [ ] Drag mouse right = camera orbits clockwise
- [ ] Drag mouse up = camera elevation increases (looking more from above)
- [ ] Drag mouse down = camera elevation decreases (looking more from side)
- [ ] Release button = rotation stops
- [ ] Camera can rotate full 360° horizontally
- [ ] Camera cannot flip upside down (pitch limited)
- [ ] Rotation is smooth and responsive
- [ ] Board stays centered in view

---

## 📐 FIXED CAMERA VIEWS (Numpad)

### Default View

- [ ] Press `Numpad 5` = camera returns to default diagonal view
- [ ] Board is visible from comfortable angle (~45°)
- [ ] All pieces are visible

### Cardinal Views

- [ ] Press `Numpad 8` = top-down view (bird's eye)
- [ ] Press `Numpad 2` = bottom view (looking up)
- [ ] Press `Numpad 4` = left side view
- [ ] Press `Numpad 6` = right side view

### Diagonal Views

- [ ] Press `Numpad 7` = front-left corner view
- [ ] Press `Numpad 9` = front-right corner view
- [ ] Press `Numpad 1` = back-left corner view
- [ ] Press `Numpad 3` = back-right corner view

### Preset Behavior

- [ ] All presets snap instantly (no animation)
- [ ] Each preset is clearly different from others
- [ ] Presets maintain consistent distance from board
- [ ] Pressing `Numpad 5` always returns to same default

---

## 🎮 INTEGRATION TESTS

### Camera & Game Interaction

- [ ] Camera controls don't interfere with piece selection
- [ ] Left-clicking pieces still works while camera is active
- [ ] Right-click rotation doesn't select pieces
- [ ] Middle-click panning doesn't select pieces
- [ ] Can rotate camera while a piece is selected
- [ ] Can zoom while planning a move
- [ ] Camera persists during entire game session

### State Transitions

- [ ] Camera appears correctly when entering game
- [ ] Camera controls work immediately
- [ ] Press `ESC` to return to menu = camera is cleaned up
- [ ] Re-enter game = new camera spawns correctly
- [ ] Play game, exit, play again = camera works both times

### Performance

- [ ] No lag when rotating camera
- [ ] No stutter when panning
- [ ] Zoom is smooth
- [ ] Frame rate remains stable during camera movement
- [ ] No visible performance issues

---

## 🔬 EDGE CASES

### Combined Controls

- [ ] Can zoom while rotating
- [ ] Can pan while zooming
- [ ] Can rotate while panning
- [ ] Multiple keys pressed = combined movement works
- [ ] All controls feel natural when combined

### Extreme Positions

- [ ] Zoom to minimum = pieces are still visible
- [ ] Zoom to maximum = entire board is visible
- [ ] Pan far away = can still find board
- [ ] Maximum pitch (looking from above) = board visible
- [ ] Minimum pitch (looking from side) = board visible

### Reset Functionality

- [ ] After extreme movements, `Numpad 5` resets correctly
- [ ] After panning far away, can recover with presets
- [ ] No way to "lose" the board permanently

---

## 📊 CROSS-PLATFORM (If Applicable)

### Linux

- [ ] All controls work on X11
- [ ] Mouse wheel zoom works
- [ ] Middle and right mouse buttons work

### WASM (Browser)

- [ ] Build WASM: `./build-wasm.sh`
- [ ] All keyboard controls work in browser
- [ ] Mouse wheel zoom works
- [ ] Mouse button controls work
- [ ] No browser console errors

---

## ✅ ACCEPTANCE CRITERIA

Camera controls are complete and working if:

- ✅ All zoom controls work (wheel, +/-, numpad)
- ✅ All pan controls work (WASD, arrows, middle mouse)
- ✅ All rotation controls work (right mouse drag)
- ✅ All 9 fixed views work (numpad 1-9)
- ✅ Controls don't interfere with gameplay
- ✅ Camera cleans up properly on state exit
- ✅ Performance is smooth with no lag

---

## 🐛 KNOWN ISSUES TO WATCH FOR

If you encounter these, they may need fixes:

- Mouse input conflicts with UI elements
- Camera rotation speed too fast/slow
- Pan speed not matching expectations
- Preset views not centered on board
- Camera persisting after exiting game
- Performance issues with camera updates

---

## 📝 TESTING NOTES

Date Tested: ******\_\_\_******

Tester: ******\_\_\_******

Platform: ******\_\_\_******

Issues Found:

```
[List any issues here]
```

Overall Assessment:

```
[Pass / Fail / Needs Adjustment]
```

---

**Once all items are checked, camera controls are production-ready! 🎉**
