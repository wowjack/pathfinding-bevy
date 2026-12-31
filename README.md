# Pathfinding

An interactive A* pathfinding visualizer built with [Bevy](https://bevy.org). Click and drag on the grid to draw or erase walls, drag the green start and red end tiles to move them, then press **Solve**.

## Setup

The toolchain is defined in `flake.nix` (Linux only). Run `direnv allow` once, or enter it manually with `nix develop`.

## Commands

| Command | Purpose |
| --- | --- |
| `just dev` | Run a debug build of the native app |
| `just build` | Build the optimized native app and WebAssembly version |
| `just build-wasm` | Build only the WebAssembly version |
| `just run` | Run the optimized native app |
| `just fmt` | Format the code |
| `just lint` | Run clippy on the native and wasm builds |
| `just test` | Run the tests |
| `just check` | Run the format check, lints and tests |
| `just clean` | Remove build output |

## WebAssembly

`just build-wasm` writes two files to `dist/`: `pathfinding_bg.wasm` and its JavaScript bindings, `pathfinding.js`. Serve them over HTTP from the same directory and load them from a page. The app adds its own canvas to the page body and needs WebGL2. Enable gzip or Brotli compression for `.wasm` files on the server, which cuts the download to about a third.

```html
<script type="module">
  import init from "./pathfinding.js";
  init();
</script>
```

The `wasm-bindgen` version in `Cargo.toml` and `wasm-bindgen-cli` in `flake.nix` must match exactly, so update them together.
