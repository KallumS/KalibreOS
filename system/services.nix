# KalibreOS's own services. Each is one small program with one job, walls of
# its own, and no more rights than the job needs. Only kos-system is
# privileged. If one falls over it's started again and the rest carry on.
{ config, lib, pkgs, ... }:
let
  cfg = config.kalibre;
  # Any part can be replaced alone, without reinstalling: a program put in
  # /var/lib/kalibre/parts (which only root can write) is run in its place.
  part = name: "${pkgs.writeShellScript "part-${name}" ''
    own=/var/lib/kalibre/parts/${name}
    if [ -x "$own" ]; then exec "$own" "$@"; fi
    exec ${cfg.services}/bin/${name} "$@"
  ''}";
  walls = {
    NoNewPrivileges = true;
    LockPersonality = true;
    MemoryDenyWriteExecute = true;
    RestrictRealtime = true;
    RestrictSUIDSGID = true;
    SystemCallArchitectures = "native";
    UMask = "0077";
  };
  person = name: about: { path ? [ ], serviceConfig ? { }, ... }@more: {
    description = about;
    partOf = [ "kalibre-desk.target" ];
    wantedBy = [ "kalibre-desk.target" ];
    after = [ "pipewire.service" ];
    path = path;
    environment = more.environment or { };
    serviceConfig = {
      Type = "notify";
      ExecStart = part name;
      Restart = "always";
      RestartSec = 1;
      Slice = "session.slice";
    } // serviceConfig;
  };
in
{
  options.kalibre = {
    services = lib.mkOption { type = lib.types.package; default = pkgs.callPackage ../packages/services.nix { }; };
    ui = lib.mkOption { type = lib.types.package; default = pkgs.callPackage ../packages/ui.nix { }; };
    part = lib.mkOption { type = lib.types.functionTo lib.types.str; default = part; readOnly = true; internal = true; };
    build = lib.mkOption {
      type = lib.types.attrs;
      default = { };
      description = "What this build says of itself: build, revision, updates (where they are) and key (what proves them).";
    };
  };

  config = {
    environment.etc."kalibre/build.json".text = builtins.toJSON ({ build = 0; revision = ""; updates = ""; key = ""; } // cfg.build);
    environment.systemPackages = [ cfg.services cfg.ui ];

    users.users.kos-log = { isSystemUser = true; group = "kos-log"; };
    users.groups.kos-log = { };
    systemd.tmpfiles.rules = [
      "d /run/kalibre 1775 root kos-log -"
      "d /var/log/kalibre 0750 kos-log kos-log -"
      "d /var/lib/kalibre 0755 root root -"
      "d /var/lib/kalibre/parts 0755 root root -"
      "d /var/cache/kalibre 0700 root root -"
    ];
    systemd.user.tmpfiles.rules = [ "d %t/kalibre 0700 - - -" "d %t/pulse 0700 - - -" ]
      ++ map (f: "d %h/${f} 0755 - - -") [ "Music" "Documents" "Pictures" "Videos" "Downloads" "Plug-ins" "Plug-ins/VST3" "Plug-ins/CLAP" "Plug-ins/LV2" ]
      # Where plug-ins are looked for is hidden from the Explorer: these lead there.
      ++ map (f: "L %h/.${lib.toLower f} - - - - Plug-ins/${f}") [ "VST3" "CLAP" "LV2" ];
    systemd.user.services = {
      # The doors in sound.nix are in this folder.
      pipewire.after = [ "systemd-tmpfiles-setup.service" ];
      pipewire-pulse.after = [ "systemd-tmpfiles-setup.service" ];

      kos-permit = person "kos-permit" "Asks you before an app may" { serviceConfig = walls; };
      kos-audio = person "kos-audio" "The buffer, the devices and the connections" {
        path = [ config.services.pipewire.package config.services.pipewire.wireplumber.package ];
        serviceConfig = walls;
      };
      kos-apps = person "kos-apps" "Opens apps, each behind its walls" {
        path = [ "/run/current-system/sw" ];
        environment = {
          LD_LIBRARY_PATH = "${pkgs.pipewire.jack}/lib"; # JACK apps find PipeWire, not a JACK of their own
          XDG_DATA_DIRS = "/run/current-system/sw/share";
          LANG = config.i18n.defaultLocale;
        };
        # An app may have quick sound threads, but below the engine's; and one
        # that never rests in them for half a minute is stopped. Not sooner: a
        # song too heavy for the computer looks the same until the buffer has
        # grown (buffer.rs, up to 16 s), and stopping it would lose work.
        serviceConfig = { LimitRTPRIO = 79; LimitRTTIME = 30000000; Slice = "app.slice"; };
      };
      kos-index = person "kos-index" "Gets to know your files" {
        path = [ pkgs.bubblewrap pkgs.ffmpeg-headless pkgs.imagemagick pkgs.poppler-utils pkgs.glib ];
        # Looking through files puts itself last in every queue (only_when_idle);
        # opening one that's been asked for doesn't wait.
        serviceConfig = { MemoryHigh = "1G"; };
      };
      kos-mcp = person "kos-mcp" "Lets an AI you choose use the computer" {
        path = [ pkgs.grim pkgs.wtype pkgs.glib ];
        serviceConfig = walls; # it listens on this computer alone (127.0.0.1)
      };
    };

    systemd.services = {
      kos-log = {
        description = "Writes down what's done";
        wantedBy = [ "multi-user.target" ];
        after = [ "systemd-tmpfiles-setup.service" ];
        serviceConfig = walls // {
          Type = "notify";
          ExecStart = part "kos-log";
          User = "kos-log";
          Group = "kos-log";
          Restart = "always";
          UMask = "0027";
          ProtectSystem = "strict";
          ReadWritePaths = [ "/run/kalibre" "/var/log/kalibre" ];
          ProtectHome = true;
          PrivateDevices = true;
          PrivateNetwork = true;
          PrivateTmp = true;
          ProtectKernelModules = true;
          ProtectKernelTunables = true;
          CapabilityBoundingSet = "";
          SystemCallFilter = "@system-service";
        };
      };
      # The one privileged service: updates, installing, networks, power.
      kos-system = {
        description = "Updates, installing and power";
        wantedBy = [ "multi-user.target" ];
        after = [ "kos-log.service" "systemd-tmpfiles-setup.service" ];
        path = with pkgs; [
          config.nix.package config.systemd.package util-linux curl zstd gptfdisk cryptsetup dosfstools btrfs-progs
          mkpasswd networkmanager bluez config.system.build.nixos-install coreutils bash
        ];
        environment.KOS_USER_UID = toString config.users.users.me.uid;
        serviceConfig = {
          Type = "notify";
          ExecStart = part "kos-system";
          Restart = "always";
          NoNewPrivileges = true;
          ProtectHome = true;
          PrivateTmp = true;
          RestrictRealtime = true;
        };
      };
    };
  };
}
