{
  description = "personal-site: generator, checker, nix sandbox deployment";

  outputs =
    { self }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      lib0 = (import ./pkgs.nix { system = "x86_64-linux"; }).pkgs.lib;
      mkFor =
        system:
        let
          lib = import ./pkgs.nix { inherit system; };
          inherit (lib) pkgs;
          site = import ./site-package.nix { inherit system; };
          nixosTest = pkgs.testers.nixosTest or pkgs.nixosTest;
        in
        {
          packages.site = site;

          checks.vm = nixosTest {
            name = "personal-site-vm";
            nodes.machine =
              { pkgs, ... }:
              {
                imports = [ ./guest-system.nix ];
                systemd.services.site-http = {
                  wantedBy = [ "multi-user.target" ];
                  serviceConfig.ExecStart = "${pkgs.python3}/bin/python3 -m http.server 8794 --bind 127.0.0.1 --directory ${site}/dist";
                };
              };
            testScript = ''
              start_all()
              machine.wait_for_open_port(8794)
              out = machine.succeed("curl -s http://127.0.0.1:8794/.well-known/security.txt")
              assert "Contact:" in out, out
              out = machine.succeed("curl -s http://127.0.0.1:8794/")
              assert "個人檔案室" in out, out[:200]
              machine.succeed("ss -tlnp | grep -q 127.0.0.1:8794")
              code = machine.succeed("curl -s -o /dev/null -w '%{http_code}' --path-as-is http://127.0.0.1:8794/../etc/shadow")
              assert code.strip() != "200", code
              machine.succeed("grep -q Content-Security-Policy ${site}/dist/_headers")
              machine.succeed("grep -q generation ${site}/dist/MANIFEST.json")
            '';
          };

          apps.verify = {
            type = "app";
            program = "${pkgs.writeShellApplication {
              name = "verify";
              runtimeInputs = [ lib.toolchain pkgs.curl ];
              text = ''cargo run --offline --quiet -- verify-url "$@"'';
            }}/bin/verify";
          };

          apps.audit = {
            type = "app";
            program = "${pkgs.writeShellApplication {
              name = "audit";
              runtimeInputs = [ lib.toolchain ];
              text = "CLAIMCHECK_SKIP=esc-model,resolve-containment,slug-policy,rle-bounded cargo run --offline --quiet -- claimcheck";
            }}/bin/audit";
          };
        };
    in
    {
      packages = lib0.genAttrs systems (s: (mkFor s).packages);
      checks = lib0.genAttrs systems (s: (mkFor s).checks);
      apps = lib0.genAttrs systems (s: (mkFor s).apps);
    };
}
