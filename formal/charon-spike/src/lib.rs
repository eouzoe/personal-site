#![forbid(unsafe_code)]

include!("../../esc_char.rs");

pub fn esc_char_pub(c: char) -> &'static str {
    esc_char(c)
}
