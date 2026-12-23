# The sound engine: PipeWire, which every app shares, and time to run it in.
#
# Apps that speak ASIO (Windows), JACK, ALSA, PulseAudio or PipeWire all arrive
# at the same graph, on the same clock: that's what makes sound between them
# line up to the sample.
{ config, lib, pkgs, ... }:
let
  run = "/run/user/${toString config.users.users.me.uid}";
  doors = pkgs.runCommand "kalibre-sound" { passthru.requiredLv2Packages = [ ]; } ''
    mkdir -p $out/share/pipewire/{pipewire,pipewire-pulse}.conf.d
    cp ${./audio/sockets.conf} $out/share/pipewire/pipewire.conf.d/20-kalibre-doors.conf
    substitute ${./audio/pulse-sockets.conf} $out/share/pipewire/pipewire-pulse.conf.d/20-kalibre-doors.conf --replace-fail @RUN@ ${run}
  '';
  walls = pkgs.writeTextDir "share/wireplumber/wireplumber.conf.d/20-kalibre-walls.conf" (builtins.readFile ./audio/walls.conf) // { passthru.requiredLv2Packages = [ ]; };
in
{
  services.pipewire = {
    enable = true;
    alsa.enable = true;
    alsa.support32Bit = true;
    pulse.enable = true;
    configPackages = [ doors ];
    extraConfig.pipewire."10-kalibre" = {
      "context.properties" = {
        "default.clock.rate" = 48000;
        "default.clock.allowed-rates" = [ 44100 48000 88200 96000 176400 192000 ];
        "default.clock.quantum" = 64; # kos-audio sets it from there
        "default.clock.min-quantum" = 16;
        "default.clock.max-quantum" = 2048;
        "mem.allow-mlock" = true;
        "mem.mlock-all" = true;
      };
    };
    # A JACK app that picks an input by itself gets a microphone, never the
    # speakers' own sound: that could feed back. Connections still can.
    extraConfig.jack."10-kalibre"."jack.properties"."jack.show-monitor" = false;
    extraConfig.pipewire-pulse."10-kalibre"."stream.properties"."resample.quality" = 10;
    extraConfig.client."10-kalibre"."stream.properties"."resample.quality" = 10;
    wireplumber = {
      extraScripts."kalibre/play-only.lua" = builtins.readFile ./audio/play-only.lua;
      configPackages = [ walls ];
      extraConfig."10-kalibre" = {
        # An interface plugged in by USB, Thunderbolt or FireWire shows every
        # channel it has, straight through, driven by its own interrupts.
        "device.profile.priority.rules" = [
          {
            matches = [ { "device.name" = "~alsa_card.usb-*"; } { "device.bus" = "usb"; } { "device.bus" = "firewire"; } ];
            actions.update-props.priorities = [ "pro-audio" ];
          }
        ];
        # A device kept awake doesn't click, and is ready at once.
        "monitor.alsa.rules" = [
          {
            matches = [ { "node.name" = "~alsa_output.*"; } { "node.name" = "~alsa_input.*"; } ];
            actions.update-props."session.suspend-timeout-seconds" = 0;
          }
        ];
      };
    };
  };
  security.rtkit.enable = true;

  # Time: sound first, always.
  boot.kernelParams = [ "threadirqs" "preempt=full" "nmi_watchdog=0" ];
  boot.kernelModules = [ "snd_seq" "snd_seq_midi" "snd_rawmidi" ];
  boot.extraModprobeConfig = "options snd_hda_intel power_save=0";
  boot.kernel.sysctl = {
    "vm.swappiness" = 10;
    "vm.dirty_background_bytes" = 67108864; # writing a take never comes in one great wave
    "vm.dirty_bytes" = 268435456;
    "fs.inotify.max_user_watches" = 1048576;
  };
  powerManagement.cpuFreqGovernor = "performance";
  systemd.services."user@" = {
    overrideStrategy = "asDropin";
    # Locked memory: a sound app's is never swapped out, and WineASIO needs it to start.
    serviceConfig = { LimitRTPRIO = 95; LimitNICE = -19; LimitMEMLOCK = "infinity"; Delegate = "cpu cpuset io memory pids"; };
  };
  security.pam.loginLimits = [
    { domain = "@audio"; type = "-"; item = "rtprio"; value = "95"; }
    { domain = "@audio"; type = "-"; item = "memlock"; value = "unlimited"; }
    { domain = "@audio"; type = "-"; item = "nice"; value = "-19"; }
  ];

  # The interrupts sound arrives on go ahead of every other: 90, with the
  # engine at 88 and an app's own sound threads below 80.
  systemd.services.kos-irq = {
    description = "Sound's interrupts first";
    wantedBy = [ "multi-user.target" ];
    serviceConfig.Type = "oneshot";
    path = [ pkgs.util-linux pkgs.procps ];
    script = ''
      ps -eo pid=,comm= | grep -E 'irq/[0-9]+-(snd|xhci|ehci|firewire|thunderbolt)' | while read -r pid name; do
        chrt --fifo --pid 90 "$pid" || true
      done
    '';
  };
  services.udev.extraRules = ''
    SUBSYSTEM=="sound", ACTION=="add", KERNEL=="card*", TAG+="systemd", ENV{SYSTEMD_WANTS}+="kos-irq.service"
    KERNEL=="cpu_dma_latency", GROUP="audio", MODE="0660"
    KERNEL=="hpet", GROUP="audio", MODE="0660"
    KERNEL=="rtc0", GROUP="audio", MODE="0660"
  '';
}
