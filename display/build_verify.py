import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent
OUT = ROOT / "out" / "verify-pkg"


def run(cmd, cwd=None):
    print("+", " ".join(cmd))
    r = subprocess.run(cmd, cwd=cwd or ROOT)
    if r.returncode != 0:
        sys.exit(r.returncode)


def main():
    if shutil.which("wasm-bindgen") is None:
        print("refused: wasm-bindgen not found in PATH (install matching version, then rerun)")
        sys.exit(2)
    lock = (ROOT / "Cargo.lock").read_text()
    locked = None
    for block in lock.split("[[package]]"):
        if 'name = "wasm-bindgen"' in block:
            for line in block.splitlines():
                if line.startswith("version"):
                    locked = line.split('"')[1]
    have = subprocess.run(["wasm-bindgen", "--version"], capture_output=True, text=True)
    have_ver = have.stdout.split()[-1] if have.returncode == 0 else ""
    if locked is None or have_ver != locked:
        print(f"refused: wasm-bindgen {have_ver or '?'} != Cargo.lock {locked or '?'}")
        sys.exit(2)
    run(["cargo", "build", "--release", "--locked", "--target", "wasm32-unknown-unknown", "-p", "verify-wasm"])
    wasm = ROOT / "target/wasm32-unknown-unknown/release/verify_wasm.wasm"
    run(["wasm-bindgen", "--target", "web", "--out-dir", str(OUT), str(wasm)])
    print("built display/out/verify-pkg; now run ./site and ./site check")


if __name__ == "__main__":
    main()
