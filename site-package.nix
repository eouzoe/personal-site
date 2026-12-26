{ system ? builtins.currentSystem }:
let
  lib = import ./pkgs.nix { inherit system; };
  inherit (lib) pkgs toolchain;
in
pkgs.stdenv.mkDerivation {
  pname = "personal-site";
  version = "0";
  src = pkgs.lib.fileset.toSource {
    root = ./.;
    fileset = pkgs.lib.fileset.unions [
      (pkgs.lib.fileset.fileFilter
        (f: builtins.elem f.name [ "main.rs" "security.txt" "allowed-signers" "manifest-chain.toml" "rust-toolchain.toml" "claims.toml" "llms.txt" ])
        ./.)
      ./content
      (pkgs.lib.fileset.fileFilter (f: builtins.elem f.name [ "verify_wasm.js" "verify_wasm_bg.wasm" ]) ./display/out/verify-pkg)
      (pkgs.lib.fileset.fileFilter (f: f.name == "esc_char.rs") ./formal)
    ];
  };
  __contentAddressed = true;
  nativeBuildInputs = [ toolchain ];
  SOURCE_DATE_EPOCH = "0";
  buildPhase = ''
    runHook preBuild
    rustc --edition=2021 -C opt-level=2 -C panic=abort -C lto=fat -C codegen-units=1 \
      -C strip=symbols -C debuginfo=0 -C incremental=false \
      -Zunstable-options --remap-path-prefix=$PWD=. \
      -Clinker-features=+lld -Clink-self-contained=+linker -o site main.rs
    ./site
    ./site check --unsigned-ok
    runHook postBuild
  '';
  installPhase = ''
    runHook preInstall
    mkdir -p $out
    cp -r dist $out/dist
    cp security.txt $out/
    runHook postInstall
  '';
}

