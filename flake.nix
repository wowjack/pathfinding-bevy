{
  description = "Interactive A* pathfinding visualizer built with Bevy";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";

  outputs =
    { nixpkgs, ... }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      devShells = forAllSystems (
        pkgs:
        let
          # Bevy loads these at runtime rather than linking against them.
          runtimeLibs = with pkgs; [
            libx11
            libxcb
            libxcursor
            libxi
            libxkbcommon
            libxrandr
            vulkan-loader
            wayland
          ];
        in
        {
          default = pkgs.mkShell {
            nativeBuildInputs = with pkgs; [
              cargo
              clippy
              just
              pkg-config
              rustc
              rustfmt

              # WebAssembly build. Keep wasm-bindgen-cli in step with Cargo.toml.
              binaryen
              lld
              wasm-bindgen-cli_0_2_130
            ];
            buildInputs = runtimeLibs ++ [ pkgs.udev ];
            LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath runtimeLibs;
          };
        }
      );

      formatter = forAllSystems (pkgs: pkgs.nixfmt);
    };
}
