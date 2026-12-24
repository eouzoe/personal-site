let
  lib = import ./pkgs.nix { };
  inherit (lib) pkgs toolchain;
in
pkgs.mkShell {
  packages = [ toolchain ];
  SOURCE_DATE_EPOCH = "0";
}

