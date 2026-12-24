import functools
import http.server
import pathlib

ROOT = pathlib.Path(__file__).parent / "out"
HEADERS = [
    ("Content-Security-Policy", "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'none'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'"),
    ("X-Content-Type-Options", "nosniff"),
    ("Referrer-Policy", "no-referrer"),
    ("Cross-Origin-Resource-Policy", "same-origin"),
    ("X-Frame-Options", "DENY"),
    ("Cache-Control", "no-store"),
]


class Handler(http.server.SimpleHTTPRequestHandler):
    server_version = "display"
    sys_version = ""

    def version_string(self):
        return self.server_version

    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(ROOT), **kwargs)

    def list_directory(self, path):
        self.send_error(404, "Not Found")

    def end_headers(self):
        for key, value in HEADERS:
            self.send_header(key, value)
        super().end_headers()


if __name__ == "__main__":
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 8736), Handler)
    print("serving http://127.0.0.1:8736/demo.html")
    server.serve_forever()
