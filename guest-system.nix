{ lib, pkgs, ... }:
{
  virtualisation.vmVariant.virtualisation = {
    useNixStoreImage = true;
    graphics = false;
    memorySize = 1024;
    cores = 1;
  };

  environment.systemPackages = [ (import ./site-package.nix { system = pkgs.stdenv.hostPlatform.system; }) ];

  users.users.guest = {
    isNormalUser = true;
    uid = 1000;
  };
  services.getty.autologinUser = "guest";

  system.stateVersion = "26.05";
}

