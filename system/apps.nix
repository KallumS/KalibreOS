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
    serviceConfig = { Type = "oneshot"; RuntimeDirectory = "kos-flathub"; };
    # Its key proves each app came from Flathub. Given again at every start: the
    # first builds had none, and Flathub's next one (this ends in June 2027)
    # comes with an update.
    script = ''
      flatpak remote-add --user --if-not-exists flathub ${./apps/flathub.flatpakrepo} || true
      sed -n 's/^GPGKey=//p' ${./apps/flathub.flatpakrepo} | base64 -d > "$RUNTIME_DIRECTORY/key"
      flatpak remote-modify --user --gpg-verify --gpg-import="$RUNTIME_DIRECTORY/key" flathub
    '';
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
