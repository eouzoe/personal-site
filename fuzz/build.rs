use std::path::PathBuf;
fn main() {
    let src = std::fs::read_to_string("../main.rs").expect("main.rs");
    let esc_path = std::fs::canonicalize("../formal/esc_char.rs").expect("esc_char.rs");
    let mut out = String::new();
    for line in src.lines() {
        if line.starts_with("#![") {
            continue;
        }
        let line = line.replace(
            "include!(\"formal/esc_char.rs\")",
            &format!("include!(\"{}\")", esc_path.display()),
        );
        let mut line = line.replace("fn main(", "fn site_main_unused(");
        for f in ["md_to_html", "scan_html", "url_ok", "resolve_path", "esc"] {
            let pat = format!("fn {f}(");
            if line.starts_with(&pat) {
                line = format!("pub {line}");
            }
        }
        out.push_str(&line);
        out.push('\n');
    }
    let dest = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("site.rs");
    std::fs::write(dest, out).expect("write site.rs");
}
