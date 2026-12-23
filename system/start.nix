# How it starts. One system runs from a thumb stick or a computer's own drive:
# it finds its root by looking at the drive it was started from.
{ config, lib, pkgs, ... }:
let
  grow = pkgs.writeTextDir "50-root.conf" ''
    [Partition]
    Type=root
    GrowFileSystem=no
  '';
in
{
  system.stateVersion = "26.11";
  networking.hostName = "kalibre";
  time.timeZone = null; # chosen in Settings, and kept
  i18n.defaultLocale = "en_GB.UTF-8";
  i18n.extraLocales = [ "en_US.UTF-8/UTF-8" ];
  documentation.nixos.enable = false;
  documentation.man.enable = false;

  boot = {
    kernelPackages = lib.mkDefault (pkgs.callPackage ./kernel-package.nix { });
    loader = {
      timeout = 0; # hold Space as it starts to choose a build
      efi.canTouchEfiVariables = false; # a stick changes nothing on the computer it's in
      systemd-boot = {
        enable = true;
        editor = false;
        configurationLimit = 5;
        # A new build gets three tries to start well (kos-system health). After
        # that the one before is started, by itself.
        bootCounting = {
          enable = true;
          tries = 3;
        };
      };
    };
    initrd = {
      systemd = {
        root = "gpt-auto";
      };
      luks.forceLuksSupportInInitrd = true;
      supportedFilesystems.btrfs = true;
      # What a computer might have between it and its drive.
      availableKernelModules = [
        "nvme" "ahci" "xhci_pci" "ehci_pci" "usb_storage" "uas" "sd_mod" "mmc_block" "sdhci_pci" "sdhci_acpi"
        "rtsx_pci_sdmmc" "rtsx_usb_sdmmc" "vmd" "thunderbolt" "virtio_pci" "virtio_blk" "virtio_scsi"
        "usbhid" "hid_generic" "hid_apple" "i8042" "atkbd"
      ];
    };
    supportedFilesystems = { btrfs = true; ntfs = true; exfat = true; vfat = true; apfs = false; zfs = false; };
    kernelParams = [ "rootflags=compress=zstd:1,noatime" "quiet" "loglevel=3" "rd.udev.log_level=3" ];
    consoleLogLevel = 3;
    tmp.useTmpfs = true;
  };
  fileSystems."/" = {
    device = "/dev/gpt-auto-root";
    fsType = "btrfs";
    options = [ "compress=zstd:1" "noatime" ];
  };
  zramSwap.enable = true;
  services.journald.settings.Journal.SystemMaxUse = "200M";
  services.fstrim.enable = true;
  services.btrfs.autoScrub.enable = true; # finds a file going bad before you do

  # The person. The name is the installer's; the computer calls them “me”.
  users.users.me = {
    isNormalUser = true;
    uid = 1000;
    description = "Me";
    extraGroups = [ "wheel" "audio" "video" "input" "networkmanager" ];
    initialHashedPassword = "!";
  };

  systemd.services = {
    # Once, on a new stick or drive: use the whole of it, and learn what's on it.
    kos-first = {
      description = "KalibreOS's first start";
      wantedBy = [ "multi-user.target" ];
      before = [ "greetd.service" "nix-daemon.service" "kos-system.service" ];
      unitConfig = {
        ConditionPathExists = "/nix-path-registration";
        RequiresMountsFor = "/boot";
      };
      serviceConfig = { Type = "oneshot"; RemainAfterExit = true; };
      path = [ config.nix.package pkgs.btrfs-progs config.systemd.package pkgs.util-linux ];
      script = ''
        systemd-repart --dry-run=no --definitions=${grow} || echo "The drive is used as it is."
        btrfs filesystem resize max / || true
        nix-store --load-db < /nix-path-registration
        system=$(readlink -f /run/current-system)
        nix-env --profile /nix/var/nix/profiles/system --set "$system"
        touch /etc/NIXOS
        # The start-up menu, in the form updates and going back expect.
        NIXOS_INSTALL_BOOTLOADER=1 "$system/bin/switch-to-configuration" boot && rm -f /boot/loader/entries/kalibre-first.conf
        rm /nix-path-registration
      '';
    };

    # Who this computer is for: the name and password given to the installer,
    # once. The name is given again at each start, as each build says “Me”.
    kos-person = {
      description = "Who this computer is for";
      wantedBy = [ "multi-user.target" ];
      before = [ "greetd.service" ];
      serviceConfig = { Type = "oneshot"; RemainAfterExit = true; };
      path = [ pkgs.jq pkgs.shadow ];
      script = ''
        f=/var/lib/kalibre/person.json
        if [ -e "$f" ]; then
          jq -r '"me:" + .password' "$f" | chpasswd -e
          jq -r .name "$f" > /var/lib/kalibre/name
          touch /var/lib/kalibre/lock
          rm "$f"
        fi
        [ ! -e /var/lib/kalibre/name ] || usermod --comment "$(cat /var/lib/kalibre/name)" me
      '';
    };

    # A build is trusted once the desk, the sound and the services are there.
    # It only turns the computer off and on when there's a build to go back to.
    kos-health = {
      description = "Did KalibreOS start well?";
      requiredBy = [ "boot-complete.target" ];
      before = [ "boot-complete.target" ];
      after = [ "greetd.service" "kos-log.service" ];
      wantedBy = [ "multi-user.target" ];
      onFailure = [ "kos-try-again.service" ];
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = "${config.kalibre.part "kos-system"} health";
      };
    };
    kos-try-again = {
      description = "Start again, towards the build before";
      serviceConfig.Type = "oneshot";
      path = [ config.systemd.package ];
      script = ''
        # “+3-0”, “+2-1”…: this build is on trial. Without it, it started well before.
        if bootctl status --no-pager 2>/dev/null | grep -A20 'Current Boot Loader Entry\|Default Boot Loader Entry' | grep -q '+[0-9]'; then
          systemctl reboot
        else
          echo "It has started well before, so it's left running."
        fi
      '';
    };
  };
}
