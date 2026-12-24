let
  lib = import ./pkgs.nix { };
in
{
  packages = [ lib.toolchain lib.pkgs.python3 ];
  env.SOURCE_DATE_EPOCH = "0";

  processes.site-server.exec = "python3 -m http.server 8794 --bind 127.0.0.1 -d dist";

  tasks = {
    "site:build" = {
      exec = "cargo build --release --offline";
      description = "Build the generator binary (release)";
    };
    "site:test" = {
      exec = "cargo test --offline";
      description = "Unit + differential tests";
    };
    "site:lint" = {
      exec = "cargo clippy --offline --all-targets -- -D warnings && cargo fmt --check";
      description = "Clippy and format gate";
    };
    "site:lean" = {
      exec = "~/.elan/bin/lean formal/spec.lean && ~/.elan/bin/lean --run formal/spec.lean";
      description = "Lean spec compile + regenerate differential vectors";
    };
  };
}
