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
    run(["cargo", "build", "--release", "--locked", "--target", "wasm32-unknown-unknown", "-p", "verify-wasm"])
    wasm = ROOT / "target/wasm32-unknown-unknown/release/verify_wasm.wasm"
    run(["wasm-bindgen", "--target", "web", "--out-dir", str(OUT), str(wasm)])
    print("built display/out/verify-pkg; now run ./site and ./site check")


if __name__ == "__main__":
    main()
