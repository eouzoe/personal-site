use vstd::prelude::*;

verus! {

fn esc_char(c: char) -> (out: &'static str)
    ensures
        match c {
            '&' => out == "&amp;",
            '<' => out == "&lt;",
            '>' => out == "&gt;",
            '"' => out == "&quot;",
            '\'' => out == "&#39;",
            _ => out == "",
        },
{
    if c == '&' {
        "&amp;"
    } else if c == '<' {
        "&lt;"
    } else if c == '>' {
        "&gt;"
    } else if c == '"' {
        "&quot;"
    } else if c == '\'' {
        "&#39;"
    } else {
        ""
    }
}


spec fn esc_char_spec(c: char) -> Seq<char> {
    match c {
        '&' => seq!['&', 'a', 'm', 'p', ';'],
        '<' => seq!['&', 'l', 't', ';'],
        '>' => seq!['&', 'g', 't', ';'],
        '"' => seq!['&', 'q', 'u', 'o', 't', ';'],
        '\'' => seq!['&', '#', '3', '9', ';'],
        _ => seq![],
    }
}

spec fn esc_char_spec_str(c: char) -> &'static str {
    match c {
        '&' => "&amp;",
        '<' => "&lt;",
        '>' => "&gt;",
        '"' => "&quot;",
        '\'' => "&#39;",
        _ => "",
    }
}

proof fn esc_char_safe_spec(c: char)
    ensures
        forall|x: char| esc_char_spec(c).contains(x) ==> x != '<' && x != '>' && x != '"' && x != '\'',
{
    match c {
        '&' => {}
        '<' => {}
        '>' => {}
        '"' => {}
        '\'' => {}
        _ => {}
    }
}

fn esc_char_checked(c: char) -> (out: &'static str)
    ensures
        out == esc_char_spec_str(c),
        forall|x: char| esc_char_spec(c).contains(x) ==> x != '<' && x != '>' && x != '"' && x != '\'',
{
    let out = esc_char(c);
    match c {
        '&' => { assert(out == esc_char_spec_str('&')); }
        '<' => { assert(out == esc_char_spec_str('<')); }
        '>' => { assert(out == esc_char_spec_str('>')); }
        '"' => { assert(out == esc_char_spec_str('"')); }
        '\'' => { assert(out == esc_char_spec_str('\'')); }
        _ => { assert(out == esc_char_spec_str(c)); }
    }
    assert(forall|x: char| esc_char_spec(c).contains(x) ==> x != '<' && x != '>' && x != '"' && x != '\'');
    out
}

}

fn main() {}
