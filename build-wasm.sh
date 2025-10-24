#!/bin/bash
set -e

echo "Building WASM target..."

# Build for WASM
cargo build --target wasm32-unknown-unknown --release --package board-games-wasm

# Run wasm-bindgen
wasm-bindgen --out-dir www/pkg \
    --target web \
    --no-typescript \
    target/wasm32-unknown-unknown/release/board_games_wasm.wasm

# Optimize with wasm-opt if available
if command -v wasm-opt &> /dev/null; then
    echo "Optimizing WASM with wasm-opt..."
    wasm-opt -Oz -o www/pkg/board_games_wasm_bg.wasm.opt www/pkg/board_games_wasm_bg.wasm
    mv www/pkg/board_games_wasm_bg.wasm.opt www/pkg/board_games_wasm_bg.wasm
fi

# Copy assets to www directory for web access
echo "Copying assets..."
rm -rf www/assets
cp -r assets www/assets

echo "WASM build complete! Files are in www/pkg/"
echo "Run 'cd www && python -m http.server 8000' to test"