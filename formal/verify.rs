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

fn esc_char_checked(c: char) -> (out: &'static str)
    ensures
        out == esc_char_spec_str(c),
        forall|x: char| (out@).contains(x) ==> x != '<' && x != '>' && x != '"' && x != '\'',
{
    let out = esc_char(c);
    match c {
        '&' => proof { reveal_strlit("&amp;"); }
        '<' => proof { reveal_strlit("&lt;"); }
        '>' => proof { reveal_strlit("&gt;"); }
        '"' => proof { reveal_strlit("&quot;"); }
        '\'' => proof { reveal_strlit("&#39;"); }
        _ => proof { reveal_strlit(""); }
    }
    out
}

}

fn main() {}
