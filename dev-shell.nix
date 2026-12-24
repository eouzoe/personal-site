let
  lib = import ./pkgs.nix { };
  inherit (lib) pkgs toolchainWasm;
in
pkgs.mkShell {
  packages = [ toolchainWasm pkgs.wasm-bindgen-cli pkgs.python3 ];
  SOURCE_DATE_EPOCH = "0";
}

