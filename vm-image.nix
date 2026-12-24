let
  sources = import ./npins;
in
import "${sources.nixpkgs}/nixos" {
  configuration = ./guest-system.nix;
}

