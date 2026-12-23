# The image: what's written to a thumb stick. It's also what's installed: a
# drive gets a copy of the system that's running.
{ config, lib, pkgs, modulesPath, ... }:
let
  top = config.system.build.toplevel;
  registration = pkgs.closureInfo { rootPaths = [ top ]; };
  efi = config.nixpkgs.hostPlatform.efiArch;
  entry = pkgs.writeText "kalibre-first.conf" ''
    title KalibreOS
    version First start
    linux /EFI/kalibre/linux.efi
    initrd /EFI/kalibre/initrd.efi
    options init=${top}/init ${toString config.boot.kernelParams}
  '';
in
{
  imports = [ (modulesPath + "/image/repart.nix") ];
  # A few pieces of the system are only links to others. Copied one at a time
  # they'd arrive as what they link to, and installing, which checks every
  # piece, would stop at them. So they're put in a folder and copied as that.
  system.build.image = lib.mkForce (config.image.repart.image.overrideAttrs {
    postPatch = ''
      mkdir -p links; chmod u+w $finalRepartDefinitions/ $finalRepartDefinitions/*
      for f in $finalRepartDefinitions/*.conf; do
        while read -r p; do
          [ -L "$p" ] || continue
          cp -P "$p" links/
          sed -i "\\|^CopyFiles=$p:$p\$|d" "$f"
          links=$f
        done < <(sed -n 's|^CopyFiles=\(/nix/store/[^:/]*\):/nix/store/[^:/]*$|\1|p' "$f")
      done
      [ -z "''${links:-}" ] || echo "CopyFiles=$PWD/links:/nix/store" >> "$links"
      ls -l links
    '';
  });
  image.repart = {
    enable = true;
    name = "kalibreos";
    sectorSize = 512;
    compression = { enable = false; };
    mkfsOptions.btrfs = [ "--compress=zstd:9" ];
    partitions = {
      "10-boot" = {
        contents = {
          "/EFI/BOOT/BOOT${lib.toUpper efi}.EFI".source = "${config.systemd.package}/lib/systemd/boot/efi/systemd-boot${efi}.efi";
          "/EFI/systemd/systemd-boot${efi}.efi".source = "${config.systemd.package}/lib/systemd/boot/efi/systemd-boot${efi}.efi";
          "/EFI/kalibre/linux.efi".source = "${config.boot.kernelPackages.kernel}/${config.system.boot.loader.kernelFile}";
          "/EFI/kalibre/initrd.efi".source = "${config.system.build.initialRamdisk}/${config.system.boot.loader.initrdFile}";
          "/loader/entries/kalibre-first.conf".source = entry;
          "/loader/loader.conf".source = pkgs.writeText "loader.conf" "timeout 0\neditor no\n";
        };
        repartConfig = { Type = "esp"; Format = "vfat"; Label = "KALIBRE-BOOT"; SizeMinBytes = "1G"; SizeMaxBytes = "1G"; };
      };
      "20-root" = {
        storePaths = [ top ];
        contents."/nix-path-registration".source = "${registration}/registration";
        repartConfig = { Type = "root"; Format = "btrfs"; Label = "KALIBRE"; Minimize = "guess"; };
      };
    };
  };
}
