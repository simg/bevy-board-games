#!/bin/bash
set -e

echo "Building native release..."

cargo build --release --bin board-games

echo "Native build complete!"
echo "Binary location: target/release/board-games"