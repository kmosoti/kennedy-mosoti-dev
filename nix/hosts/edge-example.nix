{ pkgs, modulesPath, ... }:

{
  imports = [
    (modulesPath + "/profiles/qemu-guest.nix")
  ];

  networking.hostName = "mosoti-edge-example";

  boot.loader.grub = {
    enable = true;
    device = "/dev/vda";
    forceInstall = true;
  };
  boot.kernelParams = [ "console=ttyS0" "panic=1" "boot.panic_on_fail" ];
  boot.initrd.availableKernelModules = [
    "virtio_pci"
    "virtio_blk"
    "virtio_net"
    "virtio_scsi"
    "ext4"
  ];

  fileSystems."/" = {
    device = "/dev/disk/by-label/cloudimg-rootfs";
    fsType = "ext4";
    options = [ "discard" "noatime" ];
  };
  fileSystems."/boot" = {
    device = "/dev/disk/by-label/BOOT";
    fsType = "ext4";
  };

  swapDevices = [
    { device = "/swapfile"; size = 1024; }
  ];

  networking.useDHCP = false;
  systemd.network.enable = true;
  systemd.network.networks."10-eth0" = {
    matchConfig.MACAddress = "02:00:00:00:00:01";
    networkConfig = {
      Address = [
        "203.0.113.10/24"
      ];
      Gateway = "203.0.113.1";
      DNS = [ "1.1.1.1" "9.9.9.9" ];
    };
    linkConfig.RequiredForOnline = "routable";
  };
  systemd.network.networks."20-eth1" = {
    matchConfig.MACAddress = "02:00:00:00:00:02";
    networkConfig = {
      Address = [ "192.0.2.2/24" ];
    };
    linkConfig.RequiredForOnline = "no";
  };

  users.users.dev = {
    isNormalUser = true;
    extraGroups = [ "wheel" ];
    openssh.authorizedKeys.keys = [
      "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIExampleReplaceWithOperatorKey operator@example"
    ];
  };
  security.sudo.wheelNeedsPassword = false;

  services.mosotiEdge = {
    enable = true;
    domain = "kennedy.mosoti.dev";
    enableTls = true;
    acmeEmail = "admin@mosoti.dev";
    spindle.forwarding = {
      enable = true;
      reclaimConfirmed = false;
    };
    sshListenAddresses = [
      { addr = "198.51.100.10"; port = 22; }
      { addr = "2001:db8::1"; port = 22; }
    ];
    deadmanPeerIpv6 = "2001:db8::2";
  };
}
