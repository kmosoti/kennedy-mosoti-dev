{ config, lib, pkgs, ... }:

let
  cfg = config.services.mosotiEdge;

  siteHeader =
    if cfg.enableTls then
      cfg.domain
    else
      ":80";

  # Loopback only. Nomos probes it after each switch, so a healthy answer means
  # that Caddy and the site behind it are both up.
  healthAddr = "http://127.0.0.1:8081";

  spindleConfigFile = pkgs.writeText "spindle.toml" ''
    version = 1
    socket = "/run/spindle/spindle.sock"
    storage = "/var/lib/fabrico11y/spindle"
    quota_bytes = ${toString cfg.spindle.quotaBytes}
    max_connections = 16
    client_timeout_ms = 500

    [[files]]
    id = "caddy-access"
    path = "/var/log/caddy/mosoti-web.log"
    format = "jsonl"
    replay = false

    [host]
    interval_ms = 30000
    filesystems = ["/"]
    ${lib.optionalString cfg.spindle.forwarding.enable ''

    [forwarding]
    endpoint = ${builtins.toJSON cfg.spindle.forwarding.endpoint}
    authority = ${builtins.toJSON cfg.spindle.forwarding.authority}
    credential_file = ${builtins.toJSON cfg.spindle.forwarding.credentialFile}
    reclaim_confirmed = ${if cfg.spindle.forwarding.reclaimConfirmed then "true" else "false"}
    ''}
  '';

  caddyfileText = ''
    {
    	admin off
    	${lib.optionalString (!cfg.enableTls) "auto_https off"}
    	${lib.optionalString (cfg.enableTls && cfg.acmeEmail != null) "email ${cfg.acmeEmail}"}
    	order rate_limit before reverse_proxy
    	servers {
    		max_header_size 16KB
    		timeouts {
    			read_body 10s
    			read_header 5s
    			write 30s
    			idle 2m
    		}
    	}
    }

    ${healthAddr} {
    	bind 127.0.0.1
    	handle /healthz {
    		reverse_proxy unix//run/mosoti-web/server.sock
    	}
    	handle {
    		respond 404
    	}
    }

    ${siteHeader} {
    	log {
    		output file /var/log/caddy/mosoti-web.log {
    			mode 640
    			roll_size 5MB
    			roll_keep 3
    			roll_keep_for 168h
    		}
    		format filter {
    			wrap json
    			fields {
    				request>remote_ip ip_mask {
    					ipv4 24
    					ipv6 48
    				}
    				request>client_ip ip_mask {
    					ipv4 24
    					ipv6 48
    				}
    				request>uri query {
    					replace sig REDACTED
    				}
    				request>headers>Cookie delete
    				request>headers>Authorization delete
    				resp_headers delete
    			}
    		}
    	}

    	header {
    		${lib.optionalString (cfg.enableTls && !lib.hasSuffix ".ts.net" cfg.domain) ''Strict-Transport-Security "max-age=31536000; includeSubDomains; preload"''}
    		${lib.optionalString (cfg.enableTls && lib.hasSuffix ".ts.net" cfg.domain) ''Strict-Transport-Security "max-age=31536000"''}
    		X-Content-Type-Options "nosniff"
    		X-Frame-Options "DENY"
    		Referrer-Policy "strict-origin-when-cross-origin"
    		Permissions-Policy "geolocation=(), microphone=(), camera=(), payment=(), usb=()"
    		Cross-Origin-Opener-Policy "same-origin"
    		Cross-Origin-Resource-Policy "same-origin"
    		Content-Security-Policy "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'; object-src 'none'"
    		-Server
    	}

    	route {
    		@bad_method not method GET HEAD POST
    		respond @bad_method "method not allowed" 405

    		@probes path /wp-admin* /wp-login.php /xmlrpc.php /.env* /.git/* /.aws/* /vendor/* /phpmyadmin* /phpinfo.php /server-status /actuator/* /.ssh/* /config.json /telescope* /beacon*
    		respond @probes "not found" 404

    		@ai_crawlers header_regexp User-Agent "(?i)(GPTBot|ChatGPT-User|OAI-SearchBot|CCBot|ClaudeBot|anthropic-ai|Claude-Web|Bytespider|Amazonbot|FacebookBot|meta-externalagent|Diffbot|ImagesiftBot|Omgilibot|PerplexityBot|Applebot-Extended|cohere-ai)"
    		respond @ai_crawlers "no" 403

    		rate_limit {
    			zone ask {
    				match {
    					method POST
    					path /api/ask
    				}
    				key {remote_host}
    				events 15
    				window 1m
    			}
    			zone spec {
    				match {
    					method GET
    					path /api/spec/*
    				}
    				key {remote_host}
    				events 60
    				window 1m
    			}
    			zone resume {
    				match {
    					method GET
    					path /resume*
    				}
    				key {remote_host}
    				events 3
    				window 10m
    			}
    			zone trace {
    				match {
    					method POST
    					path /api/trace
    				}
    				key {remote_host}
    				events 30
    				window 1m
    			}
    			zone browse {
    				key {remote_host}
    				events 240
    				window 1m
    			}
    		}

    		handle /robots.txt {
    			header Content-Type "text/plain; charset=utf-8"
    			respond <<TXT
    				User-agent: *
    				Disallow: /resume
    				Disallow: /api/
    				TXT
    		}

    		handle /static/* {
    			uri strip_prefix /static
    			root * ${cfg.package}/share/mosoti-web/static
    			header Cache-Control "public, max-age=31536000, immutable"
    			file_server {
    				precompressed zstd gzip
    			}
    		}

    		handle /api/ask {
    			request_body {
    				max_size 4KB
    			}
    			encode zstd gzip
    			reverse_proxy unix//run/mosoti-web/server.sock
    		}

    		handle /api/trace {
    			request_body {
    				max_size 2KB
    			}
    			encode zstd gzip
    			reverse_proxy unix//run/mosoti-web/server.sock
    		}

    		handle {
    			encode zstd gzip
    			reverse_proxy unix//run/mosoti-web/server.sock
    		}
    	}
    }
  '';
in
{
  options.services.mosotiEdge = {
    enable = lib.mkEnableOption "Hardened mosoti-web + Caddy 2.11.9 + Nomos NixOS edge appliance";

    package = lib.mkOption {
      type = lib.types.package;
      description = "Package providing web-server and share/mosoti-web/static.";
    };

    caddyPackage = lib.mkOption {
      type = lib.types.package;
      description = "Caddy package compiled with github.com/mholt/caddy-ratelimit.";
    };

    nomosCellPackage = lib.mkOption {
      type = lib.types.package;
      description = "Package providing the nomos-cell binary.";
    };

    canonPackage = lib.mkOption {
      type = lib.types.package;
      description = "Package providing canon.cbor and bundle/.";
    };

    spindlePackage = lib.mkOption {
      type = lib.types.package;
      description = "Package providing the FabricO11y spindle daemon.";
    };

    spindle = {
      enable = lib.mkOption {
        type = lib.types.bool;
        default = true;
        description = "Enable resident FabricO11y Spindle local custody and telemetry collection.";
      };

      quotaBytes = lib.mkOption {
        type = lib.types.ints.positive;
        default = 67108864;
        description = "Local Spindle custody quota in bytes (default 64 MiB).";
      };

      forwarding = {
        enable = lib.mkOption {
          type = lib.types.bool;
          default = false;
          description = "Enable canonical shadow forwarding to the global FabricO11y receiver over loopback SSH bridge.";
        };

        endpoint = lib.mkOption {
          type = lib.types.str;
          default = "127.0.0.1:17440";
          description = "Loopback TCP endpoint for canonical forwarding.";
        };

        authority = lib.mkOption {
          type = lib.types.str;
          default = "c3e6b0a3-4d3c-4977-860a-7297b1a5b2ae";
          description = "Expected authority UUID of the canonical FabricO11y receiver.";
        };

        credentialFile = lib.mkOption {
          type = lib.types.str;
          default = "/var/lib/fabrico11y/spindle-node.token";
          description = "Runtime path to node credential file (0400, owned by mosoti-web).";
        };

        reclaimConfirmed = lib.mkOption {
          type = lib.types.bool;
          default = false;
          description = "Keep false for shadow forwarding until backfill verification completes.";
        };
      };
    };

    domain = lib.mkOption {
      type = lib.types.str;
      default = "kennedy.mosoti.dev";
      description = "Primary public domain served by Caddy when enableTls = true.";
    };

    enableTls = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = "Enable automatic HTTPS for domain (keep false on pre-DNS canary hosts).";
    };

    acmeEmail = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = "Optional ACME contact email passed to Caddy global options when enableTls = true.";
    };

    sshListenAddresses = lib.mkOption {
      type = lib.types.listOf (lib.types.submodule {
        options = {
          addr = lib.mkOption { type = lib.types.str; };
          port = lib.mkOption { type = lib.types.port; default = 22; };
        };
      });
      default = [ ];
      description = "Addresses OpenSSH binds to (locked to tailscale0 IPs).";
    };

    deadmanPeerIpv6 = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = "Optional Tailscale IPv6 peer probed by nomos-deadman-rollback.";
    };

    resumeKeyFile = lib.mkOption {
      type = lib.types.str;
      default = "/etc/nomos/secrets/resume-hmac.key";
      description = "Runtime path to HMAC-SHA256 signing key for /resume (never in /nix/store).";
    };

    resumePdfFile = lib.mkOption {
      type = lib.types.str;
      default = "/var/lib/mosoti-web/resume.pdf";
      description = "Runtime path to resume PDF served only for valid HMAC-signed links.";
    };
  };

  config = lib.mkIf cfg.enable {
    system.stateVersion = "26.11";
    services.userborn.enable = lib.mkDefault true;
    nix.daemon.enable = lib.mkDefault false;
    documentation.enable = lib.mkDefault false;

    zramSwap = {
      enable = lib.mkDefault true;
      algorithm = lib.mkDefault "zstd";
      memoryPercent = lib.mkDefault 50;
    };

    services.journald.settings.Journal = {
      SystemMaxUse = lib.mkDefault "64M";
      RuntimeMaxUse = lib.mkDefault "16M";
    };

    boot.kernel.sysctl = {
      "net.ipv4.tcp_syncookies" = 1;
      "net.ipv4.conf.all.rp_filter" = 1;
      "net.ipv4.conf.default.rp_filter" = 1;
      "net.ipv4.ip_forward" = 0;
      "net.ipv4.ip_nonlocal_bind" = 1;
      "net.ipv6.ip_nonlocal_bind" = 1;
      "kernel.kptr_restrict" = 2;
      "kernel.dmesg_restrict" = 1;
      "kernel.unprivileged_bpf_disabled" = 1;
    };

    networking.nftables.enable = true;
    networking.firewall = {
      enable = true;
      allowedTCPPorts = [ 80 443 ];
      trustedInterfaces = [ "tailscale0" ];
    };

    services.tailscale = {
      enable = true;
      openFirewall = true;
      disableTaildrop = true;
      permitCertUid = lib.mkIf (cfg.enableTls && lib.hasSuffix ".ts.net" cfg.domain) "caddy";
    };

    services.openssh = {
      enable = true;
      openFirewall = false;
      listenAddresses = cfg.sshListenAddresses;
      settings = {
        PermitRootLogin = "no";
        PasswordAuthentication = false;
        KbdInteractiveAuthentication = false;
        AllowTcpForwarding = "no";
        AllowStreamLocalForwarding = "no";
        AllowAgentForwarding = false;
        X11Forwarding = false;
      };
      extraConfig = lib.mkIf cfg.spindle.enable ''
        Match User dev
          AllowTcpForwarding remote
          PermitListen 127.0.0.1:17440
      '';
    };

    users.users.mosoti-web = {
      isSystemUser = true;
      group = "caddy";
      description = "mosoti-web unprivileged service user";
    };

    systemd.tmpfiles.rules = [
      "d /etc/mosoti-web 0750 root root - -"
      "d /etc/nomos/secrets 0750 root root - -"
      "d /var/lib/mosoti-web 0750 mosoti-web caddy - -"
      "d /var/log/caddy 0750 caddy caddy - -"
      "d /var/lib/fabrico11y 0700 mosoti-web caddy - -"
    ];

    systemd.slices.fabrico11y = lib.mkIf cfg.spindle.enable {
      description = "FabricO11y Spindle Telemetry Slice";
      sliceConfig = {
        CPUAccounting = true;
        MemoryAccounting = true;
        IOAccounting = true;
        TasksAccounting = true;
        MemoryHigh = "32M";
        MemoryMax = "48M";
        CPUQuota = "15%";
        IOWeight = 30;
        TasksMax = 32;
      };
    };

    systemd.services.spindle = lib.mkIf cfg.spindle.enable {
      description = "FabricO11y Spindle local observation custody";
      wantedBy = [ "multi-user.target" ];
      after = [ "local-fs.target" "systemd-tmpfiles-setup.service" ];
      serviceConfig = {
        Type = "notify";
        NotifyAccess = "main";
        Slice = "fabrico11y.slice";
        User = "mosoti-web";
        Group = "caddy";
        RuntimeDirectory = "spindle";
        RuntimeDirectoryMode = "0700";
        StateDirectory = "fabrico11y";
        StateDirectoryMode = "0700";
        UMask = "0077";
        ExecStart = "${cfg.spindlePackage}/bin/spindle serve ${spindleConfigFile}";
        ExecStop = "${cfg.spindlePackage}/bin/spindle stop /run/spindle/spindle.sock";
        Restart = "on-failure";
        RestartSec = "2s";
        TimeoutStopSec = "10s";
        NoNewPrivileges = true;
        PrivateTmp = true;
        PrivateDevices = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        ProtectKernelTunables = true;
        ProtectKernelModules = true;
        ProtectControlGroups = true;
        ProtectClock = true;
        ProtectHostname = true;
        LockPersonality = true;
        MemoryDenyWriteExecute = true;
        RestrictRealtime = true;
        RestrictSUIDSGID = true;
        RestrictNamespaces = true;
        CapabilityBoundingSet = "";
        AmbientCapabilities = "";
        SystemCallArchitectures = "native";
        SystemCallFilter = "@system-service";
        ReadOnlyPaths = [
          "/var/log/caddy"
        ];
        ReadWritePaths = [
          "/var/lib/fabrico11y"
        ];
      };
    };

    environment.etc."mosoti-web/robots.txt" = {
      text = "User-agent: *\nDisallow: /resume\nDisallow: /api/\n";
      mode = "0644";
    };

    systemd.services.mosoti-web = {
      description = "mosoti-web hardened Axum SSR/API server (UDS, PrivateNetwork)";
      wantedBy = [ "multi-user.target" ];
      after = lib.optional cfg.spindle.enable "spindle.service";
      wants = lib.optional cfg.spindle.enable "spindle.service";
      environment = {
        MOSOTI_WEB_UNIX_SOCKET = "/run/mosoti-web/server.sock";
        MOSOTI_WEB_BEHIND_PROXY = "1";
        MOSOTI_WEB_STATIC_MANIFEST = "${cfg.package}/share/mosoti-web/static/manifest.json";
        MOSOTI_WEB_RESUME_KEY_FILE = "/run/credentials/mosoti-web.service/resume-hmac.key";
        MOSOTI_WEB_RESUME_PDF_FILE = cfg.resumePdfFile;
        MOSOTI_WEB_HOST_RESOURCE = "host/${config.networking.hostName}";
        MALLOC_ARENA_MAX = "2";
      } // lib.optionalAttrs cfg.spindle.enable {
        SPINDLE_SOCKET = "/run/spindle/spindle.sock";
      };
      serviceConfig = {
        Type = "simple";
        User = "mosoti-web";
        Group = "caddy";
        RuntimeDirectory = "mosoti-web";
        RuntimeDirectoryMode = "0750";
        ExecStart = "${cfg.package}/bin/web-server";
        Restart = "on-failure";
        RestartSec = "2s";
        PrivateNetwork = true;
        MemoryMax = "64M";
        CPUQuota = "50%";
        TasksMax = 32;
        NoNewPrivileges = true;
        PrivateTmp = true;
        PrivateDevices = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        ProtectKernelTunables = true;
        ProtectKernelModules = true;
        ProtectControlGroups = true;
        ProtectClock = true;
        ProtectHostname = true;
        LockPersonality = true;
        MemoryDenyWriteExecute = true;
        RestrictRealtime = true;
        RestrictSUIDSGID = true;
        RestrictNamespaces = true;
        CapabilityBoundingSet = "";
        AmbientCapabilities = "";
        SystemCallArchitectures = "native";
        SystemCallFilter = "@system-service";
        ReadOnlyPaths = [
          "${cfg.package}/share/mosoti-web"
        ];
        ReadWritePaths = lib.optional cfg.spindle.enable "/run/spindle";
        LoadCredential = [
          "resume-hmac.key:${cfg.resumeKeyFile}"
        ];
      };
    };

    services.caddy = {
      enable = true;
      enableReload = false;
      package = cfg.caddyPackage;
      configFile = pkgs.writeText "Caddyfile" caddyfileText;
      openFirewall = false;
    };

    systemd.services.caddy = {
      after = [ "mosoti-web.service" ] ++ lib.optional (cfg.enableTls && lib.hasSuffix ".ts.net" cfg.domain) "tailscaled.service";
      wants = [ "mosoti-web.service" ] ++ lib.optional (cfg.enableTls && lib.hasSuffix ".ts.net" cfg.domain) "tailscaled.service";
      serviceConfig = {
        UMask = "0027";
        StateDirectoryMode = "0750";
        MemoryMax = "128M";
        CPUQuota = "75%";
      };
    };

    services.nomos.cell = {
      enable = true;
      package = cfg.nomosCellPackage;
      canonPath = "${cfg.canonPackage}/canon.cbor";
      bundlePath = "${cfg.canonPackage}/bundle";
      mode = "system-switch";
      onBootSec = "90s";
      onUnitActiveSec = "15min";
    };

    services.nomos.deadmanRollback = {
      enable = true;
      graceSeconds = 120;
      healthUrl = "${healthAddr}/healthz";
      probePeerIpv6 = cfg.deadmanPeerIpv6;
    };

    environment.systemPackages = with pkgs; [
      cfg.nomosCellPackage
      cfg.spindlePackage
      curl
      htop
      iproute2
      jq
      tailscale
    ];
  };
}
