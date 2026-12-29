{
  description = "KalibreOS: an operating system for making sound";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/1fbe61b5b2777efca71359c92e61e1a638760997";
  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      # CI gives each build its number and says where updates are (.github/workflows/build.yml).
      said = if builtins.pathExists ./build.json then builtins.fromJSON (builtins.readFile ./build.json) else { };
      make = more: nixpkgs.lib.nixosSystem {
        modules = [
          ./system
          ./system/image.nix
          { nixpkgs.hostPlatform = system; nixpkgs.overlays = [ self.overlays.default ]; kalibre.build = said; }
        ] ++ more;
      };
      trial = { lib, pkgs, ... }: {
        boot.kernelPackages = pkgs.linuxPackages;
        nixpkgs.overlays = [ (_: _: { kalibre-daw = pkgs.writeShellScriptBin "kalibre" "exec foot"; }) ];
        boot.kernelParams = [ "console=ttyS0" "systemd.journald.forward_to_console=1" ];
        boot.consoleLogLevel = lib.mkForce 5;
        systemd.services.kos-health.environment.KOS_HEALTH_SECS = "900";
        systemd.services.try-orders = {
          wantedBy = [ "multi-user.target" ];
          path = [ "/run/current-system/sw" pkgs.curl pkgs.python3 ];
          script = "n=1; while sleep 3; do curl -sf http://10.0.2.2:8123/order-$n -o /tmp/order || continue; echo \"ORDER $n\"; bash /tmp/order 2>&1 | sed 's/^/SAID /' || true; echo \"DONE $n\"; n=$((n + 1)); done";
        };
      };
    in
    {
      overlays.default = final: prev: { kalibre-daw = final.callPackage ./packages/kalibre.nix { }; };
      nixosModules.default = ./system;
      nixosConfigurations = {
        kalibreos = make [ ];
        # For trying in a virtual computer (tools/try.py), and never anywhere
        # else: without the slow parts, saying what it's doing on a serial
        # line, and doing as the machine it's imitated on tells it.
        try = make [ trial ];
        # What `try` updates to: one that's well, and one whose desk never comes.
        try-next = make [ trial { environment.etc."kalibre/next".text = "It updated."; } ];
        try-broken = make [ trial ({ lib, ... }: {
          systemd.user.services.kalibre-bar.enable = lib.mkForce false;
          systemd.services.kos-health.environment.KOS_HEALTH_SECS = lib.mkForce "240";
        }) ];
      };
      packages.${system} = {
        kernel = (pkgs.callPackage ./system/kernel-package.nix { }).kernel;
        services = pkgs.callPackage ./packages/services.nix { };
        ui = pkgs.callPackage ./packages/ui.nix { };
        asio = pkgs.callPackage ./packages/asio.nix { };
        asio-test = pkgs.callPackage ./packages/asio-test.nix { };
        kalibre = pkgs.callPackage ./packages/kalibre.nix { };
        system = self.nixosConfigurations.kalibreos.config.system.build.toplevel;
        image = self.nixosConfigurations.kalibreos.config.system.build.image;
        default = self.packages.${system}.image;
      };
      # What working on KalibreOS needs: nix develop
      devShells.${system}.default = pkgs.mkShell {
        inputsFrom = [ self.packages.${system}.ui ];
        packages = with pkgs; [
          cargo rustc rustfmt clippy sqlite bubblewrap ffmpeg-headless imagemagick poppler-utils (python3.withPackages (p: [ p.xlib ]))
          pipewire wireplumber dbus pulseaudio util-linux qemu zstd jq openssl
          wineWow64Packages.stable
          labwc xwayland # for tools/test-desk.py
        ];
        # for tools/test-asio.sh
        KOS_WINEASIO = self.packages.${system}.asio;
        KOS_JACK = "${pkgs.pipewire.jack}/lib";
        KOS_ASIO_TEST = "${self.packages.${system}.asio-test}/bin/asio-test.exe";
        FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = [ pkgs.inter pkgs.dejavu_fonts ]; };
        QT_QPA_PLATFORM = "offscreen";
      };
    };
}
