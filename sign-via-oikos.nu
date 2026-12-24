#!/usr/bin/env nu

def refuse [msg: string] {
    print $"refused: ($msg)"
    exit 2
}

def main [] {
    if not ("dist/SHA256SUMS" | path exists) {
        refuse "dist/SHA256SUMS missing; run build first"
    }
    ^cargo build --release --offline
    let ws = "tasks/sign-workspace"
    mkdir $ws
    rm -rf $"($ws)/dist" $"($ws)/content" $"($ws)/site" $"($ws)/security.txt" $"($ws)/allowed-signers"
    cp -r dist content security.txt allowed-signers $ws
    cp target/release/site $"($ws)/site"
    let found = (which oikos-run-task-sign-manifest)
    let runner = if ($found | length) > 0 { $found.0.name } else { "" }
    if $runner == "" {
        print $"staged: ($ws)"
        print "refused: oikos-run-task-sign-manifest not found in PATH"
        print "build it from the oikos repo (runTasks) on a NixOS host, with /run/secrets/signing.key as a read-only secret volume (see docs/architecture.md)"
        exit 2
    }
    ^oikos-run-task-sign-manifest
    for f in ["SHA256SUMS.sig", "SHA3SUMS.sig"] {
        let out = $"/oikos-out/($f)"
        if not ($out | path exists) {
            refuse $"runner finished but ($out) missing"
        }
        cp $out $"dist/($f)"
    }
    let v = (^ssh-keygen -Y verify -f allowed-signers -I site-maintainer -n site -s dist/SHA256SUMS.sig < dist/SHA256SUMS | complete)
    if $v.exit_code != 0 {
        refuse "copied signature does not verify"
    }
    print "signed via oikos VM and verified"
}
