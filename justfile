wasm_target := "wasm32-unknown-unknown"

# List available commands
default:
    @just --list

# Run a debug build of the native app
dev:
    cargo run

# Build the optimized native app and WebAssembly version
build: build-wasm
    cargo build --locked --release

# Build dist/pathfinding.js and dist/pathfinding_bg.wasm
build-wasm:
    rm -rf dist
    cargo build --locked --profile wasm-release --target {{ wasm_target }}
    wasm-bindgen --target web --no-typescript --out-dir dist --out-name pathfinding \
        target/{{ wasm_target }}/wasm-release/pathfinding-bevy.wasm
    wasm-opt -Os -o dist/pathfinding_bg.opt.wasm dist/pathfinding_bg.wasm
    mv dist/pathfinding_bg.opt.wasm dist/pathfinding_bg.wasm

# Run the optimized native app
run:
    cargo run --locked --release

# Format the code
fmt:
    cargo fmt

[private]
fmt-check:
    cargo fmt --check

# Lint the native and wasm builds
lint:
    cargo clippy --locked --all-targets -- -D warnings
    cargo clippy --locked --target {{ wasm_target }} -- -D warnings

# Run the tests
test:
    cargo test --locked

# Run every verification step (formatting, lints and tests)
check: fmt-check lint test

# Remove build output
clean:
    cargo clean
    rm -rf dist
