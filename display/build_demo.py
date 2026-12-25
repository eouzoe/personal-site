import base64
import hashlib
import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent
OUT = ROOT / "out"
SRC = ROOT / "demo"


def run(cmd, cwd=None):
    print("+", " ".join(cmd))
    r = subprocess.run(cmd, cwd=cwd or ROOT)
    if r.returncode != 0:
        sys.exit(r.returncode)


def sri(path):
    return "sha384-" + base64.b64encode(hashlib.sha384(path.read_bytes()).digest()).decode()


def main():
    if shutil.which("wasm-bindgen") is None:
        print("refused: wasm-bindgen not found in PATH (install matching version, then rerun)")
        sys.exit(2)
    run(["cargo", "build", "--release", "--locked", "--target", "wasm32-unknown-unknown", "-p", "display-runtime"])
    wasm = ROOT / "target/wasm32-unknown-unknown/release/display_runtime.wasm"
    run(["wasm-bindgen", "--target", "web", "--out-dir", str(OUT / "pkg"), str(wasm)])
    run(["cargo", "run", "--release", "--locked", "-p", "display-build", "--", "content/fox.txt", "out"])
    for name in ["demo.js", "demo.css"]:
        shutil.copyfile(SRC / name, OUT / name)
    html = (SRC / "demo.html").read_text()
    html = html.replace("__JS_SRI__", sri(OUT / "demo.js"))
    html = html.replace("__CSS_SRI__", sri(OUT / "demo.css"))
    (OUT / "demo.html").write_text(html)
    print("built display/out/demo.html")
    print("serve: python3 -m http.server 8736 --directory display/out  ->  http://127.0.0.1:8736/demo.html")


if __name__ == "__main__":
    main()
