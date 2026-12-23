# The screen: straight to the desk, with the bar on the left edge. labwc draws
# windows; KalibreOS's own parts (ui/) are everything else.
{ config, lib, pkgs, ... }:
let
  look = pkgs.runCommand "kalibre-labwc" { } ''
    mkdir -p $out/etc/xdg/labwc
    cp ${./desk/rc.xml} $out/etc/xdg/labwc/rc.xml
    cp ${./desk/themerc-override} $out/etc/xdg/labwc/themerc-override
    cp ${./desk/menu.xml} $out/etc/xdg/labwc/menu.xml
    cp ${./desk/autostart} $out/etc/xdg/labwc/autostart
  '';
  desk = pkgs.writeShellScript "kalibre-desk" ''
    export XDG_CURRENT_DESKTOP=kalibre:wlroots XDG_SESSION_TYPE=wayland QT_QPA_PLATFORM=wayland
    export WLR_RENDERER_ALLOW_SOFTWARE=1 # a computer whose graphics card has no driver still gets a desk
    export XCURSOR_THEME=Adwaita XCURSOR_SIZE=24 NIXOS_OZONE_WL=1 MOZ_ENABLE_WAYLAND=1
    # A keyboard chosen in Settings is read from the person's own file.
    exec labwc -C ${look}/etc/xdg/labwc
  '';
  # What the lock screen says; the ring in its middle is swaylock's.
  lockWords = pkgs.runCommand "kalibre-lock.png" { nativeBuildInputs = [ pkgs.librsvg ]; FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = [ pkgs.inter ]; }; } "rsvg-convert ${./desk/lock.svg} -o $out";
  lock = pkgs.writeShellScriptBin "kos-lock" ''
    # Without a password there's nothing to lock with: a stick is unlocked.
    [ -e /var/lib/kalibre/lock ] || exit 0
    exec ${pkgs.swaylock}/bin/swaylock --daemonize --image ${lockWords} --scaling center --color 111418 --indicator-idle-visible --font Inter --font-size 20 --indicator-radius 70 --indicator-thickness 6 \
      --inside-color 1A1D23 --ring-color A9AFBA --key-hl-color FFF200 --bs-hl-color F2F4F7 --line-color 111418 --separator-color 111418 --text-color F2F4F7 \
      --inside-ver-color 1A1D23 --ring-ver-color FFF200 --text-ver-color F2F4F7 --line-ver-color 111418 \
      --inside-wrong-color 1A1D23 --ring-wrong-color F2F4F7 --text-wrong-color F2F4F7 --line-wrong-color 111418 \
      --inside-clear-color 1A1D23 --ring-clear-color A9AFBA --text-clear-color F2F4F7 --line-clear-color 111418
  '';
in
{
  environment.systemPackages = [ lock pkgs.labwc pkgs.wlrctl pkgs.brightnessctl pkgs.grim pkgs.adwaita-icon-theme pkgs.glib pkgs.xwayland ];
  environment.pathsToLink = [ "/share/kalibre" "/share/icons" ];
  security.pam.services.swaylock = { };
  programs.xwayland.enable = true;
  programs.dconf.enable = true;
  services.graphical-desktop.enable = true;
  services.greetd = {
    enable = true;
    settings.default_session = { user = "me"; command = "${desk}"; };
  };
  fonts = {
    packages = [ pkgs.inter pkgs.noto-fonts pkgs.noto-fonts-cjk-sans pkgs.noto-fonts-color-emoji pkgs.dejavu_fonts ];
    fontconfig.defaultFonts = { sansSerif = [ "Inter" "Noto Sans" ]; monospace = [ "DejaVu Sans Mono" ]; };
  };
  xdg.portal = {
    enable = true;
    wlr.enable = true;
    extraPortals = [ pkgs.xdg-desktop-portal-gtk ];
    config.common.default = [ "gtk" ];
  };

  systemd.user.targets.kalibre-desk = {
    description = "KalibreOS's desk";
    bindsTo = [ "graphical-session.target" ];
    wants = [ "graphical-session-pre.target" ];
    after = [ "graphical-session-pre.target" ];
  };
  systemd.user.services = {
    kalibre-bar = {
      description = "The menu bar";
      partOf = [ "kalibre-desk.target" ];
      wantedBy = [ "kalibre-desk.target" ];
      after = [ "kos-permit.service" "kos-apps.service" "kos-audio.service" ];
      path = [ "/run/current-system/sw" ];
      serviceConfig = { ExecStart = "${config.kalibre.ui}/bin/kos-ui bar"; Restart = "always"; RestartSec = 1; Slice = "session.slice"; };
    };
    kalibre-idle = {
      description = "Locks before sleeping";
      partOf = [ "kalibre-desk.target" ];
      wantedBy = [ "kalibre-desk.target" ];
      path = [ pkgs.bash ];
      serviceConfig = { ExecStart = "${pkgs.swayidle}/bin/swayidle -w before-sleep ${lock}/bin/kos-lock lock ${lock}/bin/kos-lock"; Restart = "always"; };
    };
  };
}
