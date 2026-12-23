# What's shut, and what's written down.
{ lib, ... }:
{
  networking.firewall = {
    enable = true; # nothing comes in uninvited, but what finds a printer or an Ableton Link
    allowedUDPPorts = [ 5353 20808 ];
  };
  security = {
    sudo.enable = false; # run0 asks for the password and leaves nothing setuid behind
    polkit.enable = true;
    apparmor.enable = true;
    protectKernelImage = true;
    # Who touched what the system stands on. Few lines: writing down every
    # program started would cost time that's sound's. Apps are in kos-log.
    auditd.enable = true;
    audit = {
      enable = true;
      rules = [
        "-w /etc/passwd -p wa -k people"
        "-w /etc/shadow -p wa -k people"
        "-w /boot -p wa -k start"
        "-w /var/lib/kalibre -p wa -k kalibre"
        "-w /var/log/kalibre -p wa -k kalibre-log"
        "-a always,exit -F arch=b64 -S init_module,finit_module,delete_module -k drivers"
      ];
    };
  };
  # The folders it watches have to be there first.
  systemd.services.audit-rules-nixos.after = [ "systemd-tmpfiles-setup.service" "local-fs.target" ];
  boot.kernel.sysctl = {
    "kernel.kptr_restrict" = 2;
    "kernel.dmesg_restrict" = 1;
    "kernel.unprivileged_bpf_disabled" = 1;
    "kernel.yama.ptrace_scope" = lib.mkDefault 1;
    "kernel.kexec_load_disabled" = 1;
  };
  services.openssh.enable = false;
  # Only what NixOS built and signed, or KalibreOS's maker did.
  nix = {
    channel.enable = false;
    settings = {
      experimental-features = [ "nix-command" "flakes" ];
      require-sigs = true;
      allowed-users = [ "root" "@wheel" ];
      trusted-users = lib.mkForce [ "root" ];
    };
    gc = { automatic = true; dates = "weekly"; options = "--delete-older-than 60d"; };
  };
}
