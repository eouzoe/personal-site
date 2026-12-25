import pathlib
import re
import sys

root = pathlib.Path(__file__).resolve().parent.parent
shared = (root / "formal" / "esc_char.rs").read_text()
sig = "fn esc_char(c: char) -> &'static str {"
assert shared.startswith(sig), "shared signature drifted"
body = shared[len(sig):]
arm_re = re.compile(r"""c == '(\\'|[^']*)' \{\s*"([^"]*)\"""")
else_re = re.compile(r"""else \{\s*"([^"]*)\"""")
ensures_lines = []
for m in arm_re.finditer(shared):
    ensures_lines.append(f"            '{m.group(1)}' => out == \"{m.group(2)}\",")
else_matches = else_re.findall(shared)
assert len(else_matches) == 1, else_matches
ensures_lines.append(f'            _ => out == "{else_matches[0]}",')
assert len(ensures_lines) == 6, ensures_lines

template = """use vstd::prelude::*;

verus! {

fn esc_char(c: char) -> (out: &'static str)
    ensures
        match c {
__ARMS__
        },
__BODY__

spec fn esc_char_spec(c: char) -> Seq<char> {
    match c {
        '<' => seq!['&', 'l', 't', ';'],
        '>' => seq!['&', 'g', 't', ';'],
        '&' => seq!['&', 'a', 'm', 'p', ';'],
        '"' => seq!['&', 'q', 'u', 'o', 't', ';'],
        '\\'' => seq!['&', '#', '3', '9', ';'],
        _ => seq![],
    }
}

proof fn esc_char_safe_spec(c: char)
    ensures
        forall|x: char| esc_char_spec(c).contains(x) ==> x != '<' && x != '>' && x != '"' && x != '\\'',
{
    match c {
        '<' | '>' | '&' | '"' | '\\'' => {}
        _ => {}
    }
}

}

fn main() {}
"""
out_text = template.replace("__ARMS__", "\n".join(ensures_lines)).replace("__BODY__", "{" + body.rstrip() + "\n")
target = root / "formal" / "verify.rs"
if len(sys.argv) > 1 and sys.argv[1] == "--check":
    sys.exit(0 if target.read_text() == out_text else 1)
target.write_text(out_text)
print("generated formal/verify.rs")
