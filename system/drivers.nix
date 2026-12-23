# Whatever is plugged in, working, with nothing to choose. Linux carries its
# drivers with it; this adds the firmware they load and the services some
# devices need. Class-compliant sound and MIDI need nothing.
{ pkgs, ... }:
{
  hardware = {
    enableRedistributableFirmware = true;
    firmware = [ pkgs.sof-firmware pkgs.alsa-firmware ];
    cpu.intel.updateMicrocode = true;
    cpu.amd.updateMicrocode = true;
    graphics = { enable = true; enable32Bit = true; }; # Mesa: Intel, AMD, and Nvidia by NVK
    graphics.extraPackages = [ pkgs.intel-media-driver ];
    bluetooth = { enable = true; powerOnBoot = true; };
    usb-modeswitch.enable = true;
  };
  services = {
    fwupd.enable = true; # makers' firmware updates, signed
    hardware.bolt.enable = true; # Thunderbolt
    udisks2.enable = true;
    libinput.enable = true;
    printing = { enable = true; startWhenNeeded = true; };
    avahi = { enable = true; nssmdns4 = true; }; # finds printers, Link and network MIDI
  };
  networking.networkmanager.enable = true;
  systemd.services.NetworkManager-wait-online.enable = false;
}
