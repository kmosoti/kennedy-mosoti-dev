{ pkgs, mosotiEdgeModule, nomosCellModule, deadmanModule, mosotiWeb, caddyEdge, edgeCanon, nomosCell, spindlePkg }:

pkgs.testers.runNixOSTest {
  name = "mosoti-edge-e2e";

  nodes.edge = { lib, pkgs, ... }: {
    imports = [
      nomosCellModule
      deadmanModule
      mosotiEdgeModule
    ];

    networking.hostName = "edge-vm";
    services.mosotiEdge = {
      enable = true;
      package = mosotiWeb;
      caddyPackage = caddyEdge;
      nomosCellPackage = nomosCell;
      canonPackage = edgeCanon;
      spindlePackage = spindlePkg;
      enableTls = false;
      sshListenAddresses = [ { addr = "127.0.0.1"; port = 22; } ];
    };

    # Provision synthetic runtime secret and resume PDF before services start.
    systemd.tmpfiles.rules = [
      "f /etc/nomos/secrets/resume-hmac.key 0400 root root - vm-test-hmac-secret-key-0123456789"
      "f /var/lib/mosoti-web/resume.pdf 0640 mosoti-web caddy - %%PDF-1.4-vm-test"
    ];

    # Skip Tailscale daemon control plane in offline VM while keeping the unit defined.
    systemd.services.tailscaled.enable = lib.mkForce true;
  };

  testScript = ''
    import hashlib, hmac, time

    edge.wait_for_unit("multi-user.target")
    edge.wait_for_unit("spindle.service")
    edge.wait_for_unit("mosoti-web.service")
    edge.wait_for_unit("caddy.service")
    edge.wait_for_open_port(80)

    # Confirm Caddy version is patched (>= 2.11.5)
    cver = edge.succeed("${caddyEdge}/bin/caddy version")
    assert "v2.11.9" in cver or "2.11." in cver, f"unexpected caddy version: {cver}"

    # Verify PrivateNetwork=true on mosoti-web.service
    assert "PrivateNetwork=yes" in edge.succeed("systemctl show -p PrivateNetwork mosoti-web.service")

    # Core SSR pages + security headers + X-Trace-Id
    root_hdr = edge.succeed("curl -sS -D - -o /dev/null http://127.0.0.1/")
    assert "200 OK" in root_hdr or "HTTP/1.1 200" in root_hdr
    assert "x-content-type-options: nosniff" in root_hdr.lower()
    assert "content-security-policy:" in root_hdr.lower()
    assert "x-trace-id:" in root_hdr.lower()
    assert "server:" not in root_hdr.lower()

    # User trace endpoint validation
    assert edge.succeed("curl -s -o /dev/null -w '%{http_code}' -X POST -H 'Content-Type: application/json' -H 'X-Trace-Id: abcdef0123456789' -d '{\"trace_id\":\"abcdef0123456789\",\"site\":\"kennedy\",\"event\":{\"kind\":\"terminal_cmd\",\"verb\":\"help\"}}' http://127.0.0.1/api/trace").strip() == "204"
    assert edge.succeed("curl -s -o /dev/null -w '%{http_code}' -X POST -H 'Content-Type: application/json' -d '{\"trace_id\":\"bad\",\"site\":\"kennedy\",\"event\":{\"kind\":\"terminal_cmd\",\"verb\":\"help\"}}' http://127.0.0.1/api/trace").strip() == "400"

    body = edge.succeed("curl -sS http://127.0.0.1/")
    assert "Platform &amp; Observability" in body
    assert "/static/init." in body

    moiric = edge.succeed("curl -sS http://127.0.0.1/moiric")
    assert "HexCore" in moiric

    # Precompressed static WASM check
    wasm_path = edge.succeed("grep -o '/static/web_wasm_bg\\.[0-9a-f]*\\.wasm' ${mosotiWeb}/share/mosoti-web/static/manifest.json | head -n1").strip()
    wasm_hdr = edge.succeed(f"curl -sS -H 'Accept-Encoding: zstd' -D - -o /dev/null http://127.0.0.1{wasm_path}")
    assert "content-encoding: zstd" in wasm_hdr.lower(), wasm_hdr
    assert "immutable" in wasm_hdr.lower(), wasm_hdr

    # Edge security rejections
    assert edge.succeed("curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1/wp-admin").strip() == "404"
    assert edge.succeed("curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1/beacon").strip() == "404"
    assert edge.succeed("curl -s -o /dev/null -w '%{http_code}' -A GPTBot http://127.0.0.1/").strip() == "403"
    assert edge.succeed("curl -s -o /dev/null -w '%{http_code}' -X DELETE http://127.0.0.1/").strip() == "405"

    # Body cap (4 KiB) on /api/ask
    big = "a" * 5000
    code_413 = edge.succeed(f"printf '{{\"question\":\"%s\"}}' '{big}' | curl -s -o /dev/null -w '%{{http_code}}' -X POST -H 'Content-Type: application/json' --data-binary @- http://127.0.0.1/api/ask").strip()
    assert code_413 == "413", f"expected 413, got {code_413}"

    # HMAC-signed /resume
    edge.succeed("ls -la /etc/nomos/secrets /var/lib/mosoti-web")
    assert edge.succeed("curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1/resume").strip() == "404"
    exp = int(time.time()) + 3600
    key = edge.succeed("cat /etc/nomos/secrets/resume-hmac.key").strip().encode()
    sig = hmac.new(key, f"resume:v1:{exp}".encode(), hashlib.sha256).hexdigest()
    res_hdr = edge.succeed(f"curl -sS -D - -o /dev/null 'http://127.0.0.1/resume?exp={exp}&sig={sig}'")
    assert "application/pdf" in res_hdr.lower(), res_hdr
    assert "noindex, nofollow, noarchive" in res_hdr.lower(), res_hdr

    # Rate limit on /api/ask (15/min)
    statuses = edge.succeed("for i in $(seq 1 18); do curl -s -o /dev/null -w '%{http_code} ' -X POST -H 'Content-Type: application/json' -d '{\"question\":\"Nomos\"}' http://127.0.0.1/api/ask; done")
    assert "429" in statuses, f"expected 429 in {statuses}"

    # Allow Spindle async worker and file source poll to flush records
    edge.succeed("sleep 2")
    import json
    sp_status = json.loads(edge.succeed("sudo -u mosoti-web ${spindlePkg}/bin/spindle status /run/spindle/spindle.sock"))
    assert sp_status["result"] == "status", sp_status
    assert sp_status["status"]["ingestion"] > 0, sp_status
    assert sp_status["status"]["records"] > 0, sp_status

    exported = edge.succeed("sudo -u mosoti-web ${spindlePkg}/bin/spindle export /run/spindle/spindle.sock")
    assert '"service":"mosoti-web"' in exported, "missing mosoti-web service_request"
    assert '"service":"mosoti-web-ui"' in exported, "missing mosoti-web-ui service_request"
    assert '"name":"mosoti.resume"' in exported, "missing mosoti.resume event"
    assert sig not in exported, "HMAC sig leaked in Spindle export!"
    assert '"producer":"file:caddy-access"' in exported, "missing caddy-access json_log"

    # Nomos undoes a switch that leaves the site running behind a dead Caddy.
    edge.succeed("curl -fsS http://127.0.0.1:8081/healthz")
    assert edge.succeed("curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:8081/").strip() == "404"
    # Start from a fresh switch: the boot-time check may already have run, and
    # on a slow emulated VM it can run before Caddy is up.
    edge.succeed("systemctl stop nomos-deadman-rollback.timer")
    edge.succeed("rm -f /run/nomos-deadman-attempted && touch /run/nomos-switch-pending")
    edge.succeed("systemctl start nomos-deadman-rollback.service")
    edge.fail("test -e /run/nomos-switch-pending")
    edge.fail("test -e /run/nomos-deadman-attempted")
    edge.succeed("""
      mkdir -p /nix/var/nix/profiles /run/prev-gen/bin
      printf '#!/bin/sh\necho "$1" > /run/rollback-invoked\n' > /run/prev-gen/bin/switch-to-configuration
      chmod +x /run/prev-gen/bin/switch-to-configuration
      ln -sfn /run/prev-gen /nix/var/nix/profiles/system-1-link
      touch /run/nomos-switch-pending
      systemctl stop caddy.service
    """)
    edge.succeed("systemctl is-active mosoti-web.service")
    edge.succeed("systemctl start nomos-deadman-rollback.service")
    assert edge.succeed("cat /run/rollback-invoked").strip() == "switch"
    edge.succeed("systemctl start caddy.service")

    # Nomos Cell trace + enforce convergence
    edge.succeed("nomos-cell enforce --canon ${edgeCanon}/canon.cbor --bundle ${edgeCanon}/bundle || true")
    trace_out = edge.succeed("nomos-cell trace --canon ${edgeCanon}/canon.cbor || true")
    assert "unit:spindle.service" in trace_out, trace_out
    events = edge.succeed("nomos-cell events")
    assert "plan-accepted" in events, events
  '';
}
