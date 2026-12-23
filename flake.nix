{
  description = "KalibreOS: an operating system for making sound";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/1fbe61b5b2777efca71359c92e61e1a638760997";
  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      # CI gives each build its number and says where updates are (tools/build.sh).
      said = if builtins.pathExists ./build.json then builtins.fromJSON (builtins.readFile ./build.json) else { };
      make = more: nixpkgs.lib.nixosSystem {
        modules = [
          ./system
          ./system/image.nix
          { nixpkgs.hostPlatform = system; nixpkgs.overlays = [ self.overlays.default ]; kalibre.build = said; }
        ] ++ more;
      };
    in
    {
      overlays.default = final: prev: { kalibre-daw = final.callPackage ./packages/kalibre.nix { }; };
      nixosModules.default = ./system;
      nixosConfigurations = {
        kalibreos = make [ ];
        # For trying in a virtual computer (tools/try.sh): not the slow parts,
        # and it says what it's doing on a serial line.
        try = make [
          ({ lib, pkgs, ... }: {
            boot.kernelPackages = pkgs.linuxPackages;
            nixpkgs.overlays = [ (_: _: { kalibre-daw = pkgs.writeShellScriptBin "kalibre" "exec foot"; }) ];
            boot.kernelParams = [ "console=ttyS0" "systemd.journald.forward_to_console=1" ];
            boot.consoleLogLevel = lib.mkForce 5;
            systemd.services.kos-health.environment.KOS_HEALTH_SECS = "900";
          })
        ];
      };
      packages.${system} = {
        kernel = (pkgs.callPackage ./system/kernel-package.nix { }).kernel;
        services = pkgs.callPackage ./packages/services.nix { };
        ui = pkgs.callPackage ./packages/ui.nix { };
        kalibre = pkgs.callPackage ./packages/kalibre.nix { };
        system = self.nixosConfigurations.kalibreos.config.system.build.toplevel;
        image = self.nixosConfigurations.kalibreos.config.system.build.image;
        default = self.packages.${system}.image;
      };
      # What working on KalibreOS needs: nix develop
      devShells.${system}.default = pkgs.mkShell {
        inputsFrom = [ self.packages.${system}.ui ];
        packages = with pkgs; [
          cargo rustc rustfmt clippy sqlite bubblewrap ffmpeg-headless imagemagick poppler-utils python3
          pipewire wireplumber dbus pulseaudio qemu zstd jq openssl
        ];
        FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = [ pkgs.inter pkgs.dejavu_fonts ]; };
        QT_QPA_PLATFORM = "offscreen";
      };
    };
}
