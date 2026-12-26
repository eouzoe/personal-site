#!/usr/bin/env python3
import hashlib
import json
import pathlib
import re
import subprocess
import sys
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent


def fetch(base, path):
    with urllib.request.urlopen(base.rstrip("/") + path, timeout=30) as r:
        return r.read(), r.headers


def sha256(data):
    return hashlib.sha256(data).digest()


def strip_proof(text):
    return re.sub(r'(<meta name="merkle-proof" content=")[^"]*(">)', r"\1\2", text)


def main():
    base = sys.argv[1] if len(sys.argv) > 1 else ""
    if not (base.startswith("https://") or base.startswith("http://127.0.0.1") or base.startswith("http://localhost")):
        print("refused: origin must be an https URL (http allowed only on loopback)")
        return 2
    errors = []

    def check(cond, msg):
        print(("PASS " if cond else "FAIL ") + msg)
        if not cond:
            errors.append(msg)

    index, headers = fetch(base, "/")
    check("text/html" in headers.get("Content-Type", ""), "index content-type html")
    if base.startswith("https://"):
        check("script-src 'none'" in headers.get("Content-Security-Policy", ""), "global CSP present")
        check(headers.get("X-Frame-Options") == "DENY", "X-Frame-Options DENY")
        check("nosniff" in headers.get("X-Content-Type-Options", ""), "nosniff")
    else:
        print("SKIP header checks on loopback (local servers do not apply _headers)")

    sums, _ = fetch(base, "/SHA256SUMS")
    sums_sig, _ = fetch(base, "/SHA256SUMS.sig")
    root_file, _ = fetch(base, "/MERKLE_ROOT")
    root_sig, _ = fetch(base, "/MERKLE_ROOT.sig")
    signers, _ = fetch(base, "/allowed-signers")
    expected, _ = fetch(base, "/EXPECTED")
    manifest_raw, _ = fetch(base, "/MANIFEST.json")
    principal = signers.decode().split()[0]
    min_generation = 0
    for arg in sys.argv[2:]:
        if arg.startswith("--min-generation="):
            min_generation = int(arg.split("=", 1)[1])
    try:
        manifest = json.loads(manifest_raw)
        check(
            int(manifest.get("generation", 0)) >= min_generation,
            f"manifest generation {manifest.get('generation')} >= {min_generation} (anti-rollback)",
        )
        check(
            len(manifest.get("prev", "")) == 64,
            "manifest prev hash present",
        )
    except (ValueError, TypeError):
        check(False, "MANIFEST.json parses")

    tmp = pathlib.Path("/tmp/verify-deploy-check")
    tmp.mkdir(exist_ok=True)
    (tmp / "SHA256SUMS").write_bytes(sums)
    (tmp / "SHA256SUMS.sig").write_bytes(sums_sig)
    (tmp / "MERKLE_ROOT").write_bytes(root_file)
    (tmp / "MERKLE_ROOT.sig").write_bytes(root_sig)
    (tmp / "allowed-signers").write_bytes(signers)
    for name in ("SHA256SUMS", "MERKLE_ROOT"):
        r = subprocess.run(
            ["ssh-keygen", "-Y", "verify", "-f", str(tmp / "allowed-signers"), "-I", principal, "-n", "site", "-s", str(tmp / f"{name}.sig")],
            input=(tmp / name).read_bytes(),
            capture_output=True,
        )
        check(r.returncode == 0, f"{name} signature verifies")

    listed = {}
    for line in sums.decode().splitlines():
        if line.strip():
            digest, path = line.split("  ", 1)
            listed[path.strip()] = digest
    expected_paths = [ln.strip() for ln in expected.decode().splitlines() if ln.strip()]
    check(sorted(listed) == sorted(expected_paths + ["EXPECTED"]), "SHA256SUMS matches EXPECTED list")

    leaves = {}
    for path in sorted(listed):
        if path == "MERKLE_ROOT":
            check(sha256(root_file).hex() == listed.get(path), "sha256 MERKLE_ROOT")
            continue
        data, _ = fetch(base, "/" + path)
        check(sha256(data).hex() == listed.get(path), f"sha256 {path}")
        if path.endswith(".html"):
            leaves[path] = sha256(strip_proof(data.decode()).encode())
        else:
            leaves[path] = sha256(data)
    leaves.pop("MANIFEST.json", None)
    ordered = sorted(leaves)
    level = [leaves[p] for p in ordered]
    while len(level) > 1:
        nxt = []
        for i in range(0, len(level), 2):
            if i + 1 < len(level):
                nxt.append(sha256(level[i] + level[i + 1]))
            else:
                nxt.append(level[i])
        level = nxt
    check(level[0].hex() == root_file.decode().strip(), "MERKLE_ROOT recomputes")

    for path in ordered:
        if not path.endswith(".html"):
            continue
        data, _ = fetch(base, "/" + path)
        m = re.search(r'<meta name="merkle-proof" content="([^"]*)"', data.decode())
        check(m is not None, f"proof present {path}")
        if not m:
            continue
        cur = leaves[path]
        proof = m.group(1)
        if proof:
            for entry in proof.split(","):
                if entry == "U":
                    continue
                sib = bytes.fromhex(entry[1:])
                cur = sha256(sib + cur) if entry[0] == "L" else sha256(cur + sib)
        check(cur.hex() == root_file.decode().strip(), f"proof verifies {path}")

    print(f"verify-deploy: {len(errors)} failure(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
