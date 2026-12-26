{
  description = "Hardened NixOS 26.11 + Caddy 2.11.9 + Nomos edge appliance for kennedy.mosoti.dev";

  inputs = {
    nomos.url = "github:MoiricDev/Nomos/develop";
    nixpkgs.follows = "nomos/nixpkgs";
    fabrico11y = {
      url = "github:MoiricDev/FabricO11y";
      flake = false;
    };
  };

  outputs = { self, nomos, nixpkgs, fabrico11y }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      mosotiBuild = import ./nix/lib/build-mosoti-web.nix { inherit pkgs; };
      mosotiPkg = mosotiBuild.mosoti-web;
      edgeCanon = import ./nix/lib/build-edge-canon.nix {
        inherit pkgs nomos;
        rustToolchain = mosotiBuild.rustToolchain;
      };
      spindlePkg = import ./nix/lib/build-spindle.nix {
        inherit pkgs fabrico11y;
        rustToolchain = mosotiBuild.rustToolchain;
      };
      caddyEdge = pkgs.caddy.withPlugins {
        plugins = [ "github.com/mholt/caddy-ratelimit@v0.1.0" ];
        hash = "sha256-Vup9N2cWtd3pznLRdFpzOnwHZ8QvbyKRfYl7t2b8EnM=";
      };
      nomosCellPkg = nomos.packages.${system}.nomos-cell;

      mkHost = hostModule: nixpkgs.lib.nixosSystem {
        inherit system;
        modules = [
          nomos.nixosModules.nomos-cell
          nomos.nixosModules.deadman-rollback
          self.nixosModules.mosoti-edge
          hostModule
          {
            services.mosotiEdge = {
              package = mosotiPkg;
              caddyPackage = caddyEdge;
              nomosCellPackage = nomosCellPkg;
              canonPackage = edgeCanon;
              spindlePackage = spindlePkg;
            };
          }
        ];
      };

      # Real hosts are gitignored, so they only exist when the flake is read
      # as `path:.`. Each <name>.nix becomes nixosConfigurations.<name>.
      localDir = ./nix/hosts/local;
      localHosts = nixpkgs.lib.optionalAttrs (builtins.pathExists localDir)
        (nixpkgs.lib.mapAttrs'
          (file: _: nixpkgs.lib.nameValuePair
            (nixpkgs.lib.removeSuffix ".nix" file)
            (mkHost (localDir + "/${file}")))
          (nixpkgs.lib.filterAttrs
            (file: type: type == "regular" && nixpkgs.lib.hasSuffix ".nix" file)
            (builtins.readDir localDir)));
    in
    {
      packages.${system} = {
        mosoti-web = mosotiPkg;
        caddy-edge = caddyEdge;
        edge-canon = edgeCanon;
        spindle = spindlePkg;
        nomos-cell = nomosCellPkg;
        rust-wasm-toolchain = mosotiBuild.rustWasmToolchain;
        mosoti-cargo-vendor = mosotiBuild.cargoVendorDir;
        default = mosotiPkg;
      };

      nixosModules.mosoti-edge = import ./nix/modules/mosoti-edge.nix;

      nixosConfigurations = {
        edge-example = mkHost ./nix/hosts/edge-example.nix;
      } // localHosts;

      checks.${system} = {
        caddy-validate = pkgs.runCommand "caddy-validate" {
          nativeBuildInputs = [ caddyEdge ];
        } ''
          sed "s|/var/log/caddy|$TMPDIR|g" ${./deploy/Caddyfile} > "$TMPDIR/Caddyfile"
          caddy validate --config "$TMPDIR/Caddyfile" --adapter caddyfile
          touch "$out"
        '';
        vm-edge-e2e = import ./nix/tests/vm-edge-e2e.nix {
          inherit pkgs;
          mosotiEdgeModule = self.nixosModules.mosoti-edge;
          nomosCellModule = nomos.nixosModules.nomos-cell;
          deadmanModule = nomos.nixosModules.deadman-rollback;
          mosotiWeb = mosotiPkg;
          caddyEdge = caddyEdge;
          edgeCanon = edgeCanon;
          nomosCell = nomosCellPkg;
          spindlePkg = spindlePkg;
        };
      };
    };
}
