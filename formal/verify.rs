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
    match c {
        '&' => "&amp;",
        '<' => "&lt;",
        '>' => "&gt;",
        '"' => "&quot;",
        '\'' => "&#39;",
        _ => "",
    }
}


spec fn esc_char_spec(c: char) -> Seq<char> {
    match c {
        '<' => seq!['&', 'l', 't', ';'],
        '>' => seq!['&', 'g', 't', ';'],
        '&' => seq!['&', 'a', 'm', 'p', ';'],
        '"' => seq!['&', 'q', 'u', 'o', 't', ';'],
        '\'' => seq!['&', '#', '3', '9', ';'],
        _ => seq![],
    }
}

proof fn esc_char_safe_spec(c: char)
    ensures
        forall|x: char| esc_char_spec(c).contains(x) ==> x != '<' && x != '>' && x != '"' && x != '\'',
{
    match c {
        '<' | '>' | '&' | '"' | '\'' => {}
        _ => {}
    }
}

}

fn main() {}
