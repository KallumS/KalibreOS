# What runs apps of every kind. Each opens through kos-apps, behind walls.
{ config, lib, pkgs, ... }:
let
  wine = pkgs.wineWow64Packages.stable;
  scripts = pkgs.runCommand "kalibre-app-runners" { nativeBuildInputs = [ pkgs.makeWrapper ]; } ''
    mkdir -p $out/bin
    install -m755 ${./apps/kos-wine} $out/bin/kos-wine
    install -m755 ${./apps/kos-container} $out/bin/kos-container
    patchShebangs $out/bin
    wrapProgram $out/bin/kos-wine --prefix PATH : ${lib.makeBinPath [ wine pkgs.coreutils pkgs.findutils pkgs.gnugrep pkgs.pipewire.jack ]} \
      --set KOS_WINEASIO ${pkgs.callPackage ../packages/asio.nix { }} --prefix LD_LIBRARY_PATH : ${pkgs.pipewire.jack}/lib
    # /run/wrappers: podman needs the newuidmap that may give a container its own users
    wrapProgram $out/bin/kos-container --prefix PATH : /run/wrappers/bin:${lib.makeBinPath [ pkgs.podman pkgs.foot pkgs.coreutils ]}
  '';
in
{
  environment.systemPackages = [
    pkgs.kalibre-daw
    scripts
    wine
    pkgs.wineasio
    pkgs.yabridge # Windows plug-ins, in Linux hosts
    pkgs.yabridgectl
    pkgs.bubblewrap
    pkgs.appimage-run
    pkgs.chromium
    pkgs.carla # plug-ins on their own
    pkgs.mpv
    pkgs.gnome-text-editor
    pkgs.foot
    # every popular kind of sound, film and picture
    pkgs.ffmpeg-headless
    pkgs.gst_all_1.gst-plugins-good
    pkgs.gst_all_1.gst-plugins-bad
    pkgs.gst_all_1.gst-plugins-ugly
    pkgs.gst_all_1.gst-libav
    pkgs.libheif
  ];
  services.flatpak.enable = true;
  systemd.user.services.kos-flathub = {
    description = "Knows where Flathub's apps are";
    wantedBy = [ "kalibre-desk.target" ];
    path = [ pkgs.flatpak ];
    serviceConfig.Type = "oneshot";
    script = "flatpak remote-add --user --if-not-exists flathub ${pkgs.writeText "flathub.flatpakrepo" ''
      [Flatpak Repo]
      Title=Flathub
      Url=https://dl.flathub.org/repo/
      Homepage=https://flathub.org/
    ''} || true";
  };
  virtualisation.podman.enable = true;
  virtualisation.containers.enable = true;
  # A Linux program from anywhere, or a plug-in, finds what it needs.
  programs.nix-ld.enable = true;
  programs.nix-ld.libraries = with pkgs; [
    alsa-lib cairo curlWithGnuTls fontconfig freetype gdk-pixbuf glib gtk3 libGL libpng libxkbcommon pango
    libx11 libxcb libxcb-cursor libxcb-keysyms libxcb-util libxcomposite libxcursor libxext libxi libxinerama libxrandr libxrender
  ];
}
