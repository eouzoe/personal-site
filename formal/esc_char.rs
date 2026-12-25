fn esc_char(c: char) -> &'static str {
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
