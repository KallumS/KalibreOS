{
  description = "KalibreOS: an operating system for making sound";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/1fbe61b5b2777efca71359c92e61e1a638760997";
  outputs = { self, nixpkgs }:
    let pkgs = nixpkgs.legacyPackages.x86_64-linux; in {
      packages.x86_64-linux = {
        kernel = (pkgs.callPackage ./system/kernel-package.nix { }).kernel;
        services = pkgs.callPackage ./packages/services.nix { };
        ui = pkgs.callPackage ./packages/ui.nix { };
      };
    };
}
