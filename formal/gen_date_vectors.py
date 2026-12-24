import datetime
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
TARGET = ROOT / "formal" / "date_vectors.txt"


def generate():
    lines = []
    for y in range(1899, 2102):
        for m in range(0, 14):
            mask = 0
            for d in range(0, 33):
                try:
                    datetime.date(y, m, d)
                    mask |= 1 << d
                except ValueError:
                    pass
            lines.append(f"{y}-{m:02}|{mask:x}")
    return "\n".join(lines) + "\n"


def main():
    text = generate()
    if len(sys.argv) > 1 and sys.argv[1] == "--check":
        sys.exit(0 if TARGET.read_text() == text else 1)
    TARGET.write_text(text)
    print("generated formal/date_vectors.txt")


if __name__ == "__main__":
    main()
