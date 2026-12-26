#![no_main]
use libfuzzer_sys::fuzz_target;
mod site {
    include!(concat!(env!("OUT_DIR"), "/site.rs"));
}
fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        let rendered = site::md_to_html(text);
        let doc = format!("<html><head></head><body>{rendered}</body></html>");
        let existing: std::collections::HashSet<String> = ["index.html".to_string()].into_iter().collect();
        let _ = site::scan_html("index.html", &doc, &existing, &None, None);
        let _ = site::url_ok(text);
        let _ = site::resolve_path("a/b/c.html", text);
        let _ = site::esc(text);
    }
});
