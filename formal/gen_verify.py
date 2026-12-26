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
arms = [(m.group(1), m.group(2)) for m in arm_re.finditer(shared)]
else_matches = else_re.findall(shared)
assert len(else_matches) == 1, else_matches
assert len(arms) == 5, arms

ensures_lines = [f"            '{c}' => out == \"{o}\"," for c, o in arms]
ensures_lines.append(f'            _ => out == "{else_matches[0]}",')

spec_lines = []
for c, o in arms:
    seq = ", ".join(f"'{ch}'" for ch in o)
    spec_lines.append(f"        '{c}' => seq![{seq}],")
else_seq = ", ".join(f"'{ch}'" for ch in else_matches[0])
spec_lines.append(f"        _ => seq![{else_seq}],")

spec_str_lines = [f"        '{c}' => \"{o}\"," for c, o in arms]
spec_str_lines.append(f'        _ => "{else_matches[0]}",')

case_lines = [f"        '{c}' => {{}}" for c, _ in arms]
case_lines.append("        _ => {}")
check_lines = [f"        '{c}' => {{ assert(out == esc_char_spec_str('{c}')); }}" for c, _ in arms]
check_lines.append("        _ => { assert(out == esc_char_spec_str(c)); }")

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
__SPEC__
    }
}

spec fn esc_char_spec_str(c: char) -> &'static str {
    match c {
__SPEC_STR__
    }
}

proof fn esc_char_safe_spec(c: char)
    ensures
        forall|x: char| esc_char_spec(c).contains(x) ==> x != '<' && x != '>' && x != '"' && x != '\\'',
{
    match c {
__CASES__
    }
}

fn esc_char_checked(c: char) -> (out: &'static str)
    ensures
        out == esc_char_spec_str(c),
        forall|x: char| esc_char_spec(c).contains(x) ==> x != '<' && x != '>' && x != '"' && x != '\\'',
{
    let out = esc_char(c);
    match c {
__CHECK_CASES__
    }
    assert(forall|x: char| esc_char_spec(c).contains(x) ==> x != '<' && x != '>' && x != '"' && x != '\\'');
    out
}

}

fn main() {}
"""
out_text = (
    template.replace("__ARMS__", "\n".join(ensures_lines))
    .replace("__SPEC_STR__", "\n".join(spec_str_lines))
    .replace("__SPEC__", "\n".join(spec_lines))
    .replace("__CHECK_CASES__", "\n".join(check_lines))
    .replace("__CASES__", "\n".join(case_lines))
    .replace("__BODY__", "{" + body.rstrip() + "\n")
)
target = root / "formal" / "verify.rs"
if len(sys.argv) > 1 and sys.argv[1] == "--check":
    sys.exit(0 if target.read_text() == out_text else 1)
target.write_text(out_text)
print("generated formal/verify.rs")
