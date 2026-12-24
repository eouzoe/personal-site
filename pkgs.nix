{
  sources ? import ./npins,
  system ? builtins.currentSystem,
}:
let
  pkgs = import sources.nixpkgs {
    inherit system;
    overlays = [ (import "${sources.fenix}/overlay.nix") ];
  };
  toolchain = pkgs.fenix.complete.toolchain;
  declared = (builtins.fromTOML (builtins.readFile ./rust-toolchain.toml)).toolchain.channel;
  declaredDate = builtins.substring 8 10 declared;
  dateMatches = toolchain.name == "rust-nightly-complete-${declaredDate}";
  toolchainWasm = pkgs.fenix.combine [
    toolchain
    (pkgs.fenix.targets.wasm32-unknown-unknown.toolchainOf {
      channel = "nightly";
      date = declaredDate;
    }).rust-std
  ];
in
if dateMatches then
  { inherit sources pkgs toolchain toolchainWasm; }
else
  throw "toolchain date drift: rust-toolchain.toml=${declared} vs fenix=${toolchain.name}"

