{ lib, ... }:
{
  virtualisation.vmVariant.virtualisation = {
    useNixStoreImage = true;
    graphics = false;
    memorySize = 1024;
    cores = 1;
  };

  environment.systemPackages = [ (import ./site-package.nix) ];

  users.users.guest = {
    isNormalUser = true;
    uid = 1000;
  };
  services.getty.autologinUser = "guest";

  system.stateVersion = "26.05";
}

