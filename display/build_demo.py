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


def require_pinned_wasm_bindgen():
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


def main():
    require_pinned_wasm_bindgen()
    run(["cargo", "build", "--release", "--locked", "--target", "wasm32-unknown-unknown", "-p", "display-runtime"])
    wasm = ROOT / "target/wasm32-unknown-unknown/release/display_runtime.wasm"
    run(["wasm-bindgen", "--target", "web", "--out-dir", str(OUT / "pkg"), str(wasm)])
    run(["cargo", "run", "--release", "--locked", "-p", "display-build", "--", "content/fox.txt", "out"])
    for name in ["demo.js", "demo.css"]:
        shutil.copyfile(SRC / name, OUT / name)
    wasm_hex = hashlib.sha384((OUT / "pkg" / "display_runtime_bg.wasm").read_bytes()).hexdigest()
    demo_js = (OUT / "demo.js").read_text().replace("__WASM_SHA384__", wasm_hex)
    (OUT / "demo.js").write_text(demo_js)
    html = (SRC / "demo.html").read_text()
    html = html.replace("__JS_SRI__", sri(OUT / "demo.js"))
    html = html.replace("__CSS_SRI__", sri(OUT / "demo.css"))
    html = html.replace("__PKG_SRI__", sri(OUT / "pkg" / "display_runtime.js"))
    (OUT / "demo.html").write_text(html)
    print("built display/out/demo.html")
    print("serve: python3 -m http.server 8736 --directory display/out  ->  http://127.0.0.1:8736/demo.html")


if __name__ == "__main__":
    main()
