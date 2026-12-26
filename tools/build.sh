#!/bin/sh
# Build the DLL and put it in the test copy of the game.
cd "$(dirname "$0")/.." && cargo build --release 2>&1 | grep -E "^(warning|error)|-->|Finished" ; cp "${CARGO_TARGET_DIR:-target}/i686-pc-windows-msvc/release/ddraw.dll" orig/game/
