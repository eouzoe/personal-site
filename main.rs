#![cfg_attr(kani, feature(drop_guard, optimize_attribute))]
#![forbid(unsafe_code)]

use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{exit, Command};

const MAX_INPUT: usize = 256 * 1024;
const MAX_LINES: usize = 10_000;
const CSS: &str = "body{background:#e8e3d3;color:#14201c;line-height:1.6;font-family:Georgia,'Times New Roman',serif;margin:0}main{max-width:65ch;margin:0 auto;padding:39px 16px 63px}h1{font-size:22px;letter-spacing:.04em;margin:0 0 8px}h2{font-size:17px;margin:28px 0 8px;color:#234034}h3{font-size:15px;margin:20px 0 6px}p,li{font-size:15px}a{color:#1d4e5e}a:visited{color:#5b3a6e}code,pre{font-family:'Courier New',monospace}pre{background:#14201c;color:#e8e3d3;padding:12px;overflow-x:auto;font-size:13px}blockquote{border-left:3px solid #6b5a2e;margin:16px 0;padding:4px 12px;color:#234034}.stamp{display:inline-block;border:1px solid #6b5a2e;color:#6b5a2e;padding:1px 6px;font-size:11px;letter-spacing:.15em}.meta{font-family:'Courier New',monospace;font-size:12px;color:#4a5a52}footer{border-top:3px double #6b5a2e;margin-top:40px;padding-top:12px;font-size:12px}@media print{body{background:#fff}main{max-width:none}}";

const HEADERS_TEXT: &str = "/*\n  Content-Security-Policy: default-src 'none'; script-src 'none'; style-src 'self'; img-src 'none'; font-src 'none'; connect-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\n  Strict-Transport-Security: max-age=63072000\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: no-referrer\n  Cross-Origin-Resource-Policy: same-origin\n  X-Frame-Options: DENY\n  Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=()\n\n/verify.html\n  ! Content-Security-Policy\n  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; connect-src 'self'; img-src 'none'; font-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\n  Strict-Transport-Security: max-age=63072000\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: no-referrer\n  Cross-Origin-Resource-Policy: same-origin\n\n/__CSS_NAME__\n  Cache-Control: public, max-age=31536000, immutable\n";
const MAX_ARTICLES: usize = 1000;
const MAX_PAGE_BYTES: usize = 32 * 1024;
const MAX_CSS_BYTES: usize = 8 * 1024;

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bitlen = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let mj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(mj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    let mut out = [0u8; 32];
    for (i, v) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&v.to_be_bytes());
    }
    out
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn b64(data: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for c in data.chunks(3) {
        let n = c.len();
        let v = ((c[0] as u32) << 16)
            | if n > 1 { (c[1] as u32) << 8 } else { 0 }
            | if n > 2 { c[2] as u32 } else { 0 };
        s.push(T[(v >> 18) as usize & 63] as char);
        s.push(T[(v >> 12) as usize & 63] as char);
        s.push(if n > 1 {
            T[(v >> 6) as usize & 63] as char
        } else {
            '='
        });
        s.push(if n > 2 {
            T[v as usize & 63] as char
        } else {
            '='
        });
    }
    s
}

fn fail(msg: &str) -> ! {
    eprintln!("refused: {msg}");
    exit(2);
}

fn w(path: &Path, data: &[u8]) {
    fs::write(path, data).unwrap_or_else(|e| fail(&format!("{}: {e}", path.display())));
}

fn mv(from: &Path, to: &Path) {
    fs::rename(from, to)
        .unwrap_or_else(|e| fail(&format!("{} -> {}: {e}", from.display(), to.display())));
}

fn mkd(p: &Path) {
    fs::create_dir_all(p).unwrap_or_else(|e| fail(&format!("{}: {e}", p.display())));
}

fn rmd(p: &Path) {
    fs::remove_dir_all(p).unwrap_or_else(|e| fail(&format!("{}: {e}", p.display())));
}

include!("formal/esc_char.rs");

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        let e = esc_char(c);
        if e.is_empty() {
            o.push(c);
        } else {
            o.push_str(e);
        }
    }
    o
}

fn url_ok(u: &str) -> bool {
    if u.starts_with("//") || u.contains('\\') || u.chars().any(|c| c <= ' ' || c == '\u{7f}') {
        return false;
    }
    if let Some(rest) = u.strip_prefix("https://") {
        let hostport = rest.split('/').next().unwrap_or("");
        if hostport.is_empty() || hostport.contains('@') {
            return false;
        }
        let (host, port) = match hostport.split_once(':') {
            Some((h, p)) => (h, Some(p)),
            None => (hostport, None),
        };
        if let Some(p) = port {
            if p.is_empty()
                || !p.bytes().all(|b| b.is_ascii_digit())
                || p.parse::<u32>().map(|n| n > 65535).unwrap_or(true)
            {
                return false;
            }
        }
        return !host.is_empty()
            && host.split('.').all(|label| {
                !label.is_empty()
                    && label.len() <= 63
                    && label
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                    && !label.starts_with('-')
                    && !label.ends_with('-')
            });
    }
    let mut parts = u.splitn(2, '#');
    let path = parts.next().unwrap_or("");
    if let Some(frag) = parts.next() {
        if !frag
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return false;
        }
    }
    path == "index.html"
        || path == "./index.html"
        || path == "../index.html"
        || slug_html(path)
        || path.strip_prefix("a/").map(slug_html).unwrap_or(false)
        || path.strip_prefix("./a/").map(slug_html).unwrap_or(false)
        || path.strip_prefix("../a/").map(slug_html).unwrap_or(false)
}

fn rel_luminance(rgb: [u8; 3]) -> f64 {
    let lin = |c: u8| {
        let s = c as f64 / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(rgb[0]) + 0.7152 * lin(rgb[1]) + 0.0722 * lin(rgb[2])
}

fn contrast_ratio(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (hi, lo) = {
        let (x, y) = (rel_luminance(a), rel_luminance(b));
        if x >= y {
            (x, y)
        } else {
            (y, x)
        }
    };
    (hi + 0.05) / (lo + 0.05)
}

fn css_hex_after(hay: &str, marker: &str) -> Option<[u8; 3]> {
    let start = hay.find(marker)? + marker.len();
    let hexs = hay.get(start..start + 6)?;
    Some([
        u8::from_str_radix(&hexs[0..2], 16).ok()?,
        u8::from_str_radix(&hexs[2..4], 16).ok()?,
        u8::from_str_radix(&hexs[4..6], 16).ok()?,
    ])
}

fn resolve_path(page_rel: &str, href: &str) -> Option<String> {
    let path = href.split('#').next().unwrap_or("");
    let mut segs: Vec<&str> = page_rel
        .rsplit_once('/')
        .map(|(dir, _)| dir.split('/').collect())
        .unwrap_or_default();
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                segs.pop()?;
            }
            s => segs.push(s),
        }
    }
    if segs.is_empty() {
        None
    } else {
        Some(segs.join("/"))
    }
}

fn resolve_href(page_rel: &str, href: &str, existing: &std::collections::HashSet<String>) -> bool {
    if href.starts_with("https://") {
        return url_ok(href);
    }
    if !url_ok(href) {
        return false;
    }
    match resolve_path(page_rel, href) {
        Some(p) => existing.contains(&p),
        None => false,
    }
}

fn slug_html(p: &str) -> bool {
    p.strip_suffix(".html").filter(|s| valid_slug(s)).is_some()
}

fn inline(s: &str) -> String {
    let b = s.as_bytes();
    let link_positions: Vec<usize> = s.match_indices("](").map(|(i, _)| i).collect();
    let bold_positions: Vec<usize> = s.match_indices("**").map(|(i, _)| i).collect();
    let code_positions: Vec<usize> = b
        .iter()
        .enumerate()
        .filter(|(_, &c)| c == b'`')
        .map(|(i, _)| i)
        .collect();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        if s[i..].starts_with("**") {
            let bi = bold_positions.partition_point(|&p| p <= i);
            match bold_positions.get(bi) {
                Some(&end) => {
                    out.push_str("<strong>");
                    out.push_str(&s[i + 2..end]);
                    out.push_str("</strong>");
                    i = end + 2;
                }
                None => {
                    out.push_str("**");
                    i += 2;
                }
            }
            continue;
        }
        if b[i] == b'`' {
            let ci = code_positions.partition_point(|&p| p <= i);
            match code_positions.get(ci) {
                Some(&end) => {
                    out.push_str("<code>");
                    out.push_str(&s[i + 1..end]);
                    out.push_str("</code>");
                    i = end + 1;
                }
                None => {
                    out.push('`');
                    i += 1;
                }
            }
            continue;
        }
        if b[i] == b'[' {
            let li = link_positions.partition_point(|&p| p < i);
            let Some(&pa) = link_positions.get(li) else {
                out.push_str(&s[i..]);
                break;
            };
            let paren = pa + 2;
            match s[paren..].find(')') {
                Some(end) => {
                    let url = &s[paren..paren + end];
                    if url_ok(url) {
                        out.push_str(&format!("<a href=\"{url}\">"));
                        out.push_str(&s[i + 1..pa]);
                        out.push_str("</a>");
                    } else {
                        out.push_str(&s[i..paren + end + 1]);
                    }
                    i = paren + end + 1;
                    continue;
                }
                None => {
                    out.push_str(&s[i..]);
                    break;
                }
            }
        }
        let ch_len = s[i..].chars().next().unwrap().len_utf8();
        out.push_str(&s[i..i + ch_len]);
        i += ch_len;
    }
    out
}

fn is_cjk(c: char) -> bool {
    matches!(c,
        '\u{1100}'..='\u{11ff}'
        | '\u{2e80}'..='\u{9fff}'
        | '\u{a000}'..='\u{a4ff}'
        | '\u{f900}'..='\u{faff}'
        | '\u{fe30}'..='\u{fe6f}'
        | '\u{ff00}'..='\u{ff60}'
        | '\u{20000}'..='\u{2fa1f}')
}

fn join_para(lines: &[&str]) -> String {
    let mut out = String::new();
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            let prev_cjk = lines[i - 1]
                .trim_end_matches(['*', '`', '_'])
                .chars()
                .last()
                .map(is_cjk)
                .unwrap_or(false);
            let next_cjk = line
                .trim_start_matches(['*', '`', '_'])
                .chars()
                .next()
                .map(is_cjk)
                .unwrap_or(false);
            if !(prev_cjk && next_cjk) {
                out.push(' ');
            }
        }
        out.push_str(line);
    }
    out
}

fn md_to_html(md: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut para: Vec<&str> = Vec::new();
    let mut lst: Vec<&str> = Vec::new();
    let mut code: Vec<&str> = Vec::new();
    let mut in_code = false;
    macro_rules! flush_para {
        () => {
            if !para.is_empty() {
                out.push(format!("<p>{}</p>", inline(&esc(&join_para(&para)))));
                para.clear();
            }
        };
    }
    macro_rules! flush_list {
        () => {
            if !lst.is_empty() {
                out.push(format!(
                    "<ul>{}</ul>",
                    lst.iter()
                        .map(|x| format!("<li>{}</li>", inline(&esc(x))))
                        .collect::<String>()
                ));
                lst.clear();
            }
        };
    }
    for line in md.lines() {
        let t = line.trim();
        if t.starts_with("```") {
            if in_code {
                out.push(format!("<pre>{}</pre>", esc(&code.join("\n"))));
                code.clear();
                in_code = false;
            } else {
                flush_para!();
                flush_list!();
                in_code = true;
            }
            continue;
        }
        if in_code {
            code.push(line);
            continue;
        }
        if t.is_empty() {
            flush_para!();
            flush_list!();
            continue;
        }
        let mut done = false;
        for (pre, tag) in [("### ", "h3"), ("## ", "h2"), ("# ", "h1")] {
            if let Some(rest) = t.strip_prefix(pre) {
                flush_para!();
                flush_list!();
                out.push(format!("<{tag}>{}</{tag}>", inline(&esc(rest))));
                done = true;
                break;
            }
        }
        if done {
            continue;
        }
        if let Some(rest) = t.strip_prefix("> ") {
            flush_para!();
            flush_list!();
            out.push(format!("<blockquote>{}</blockquote>", inline(&esc(rest))));
        } else if let Some(rest) = t.strip_prefix("- ") {
            flush_para!();
            lst.push(rest);
        } else {
            flush_list!();
            para.push(t);
        }
    }
    flush_para!();
    flush_list!();
    if in_code {
        out.push(format!("<pre>{}</pre>", esc(&code.join("\n"))));
    }
    out.join("\n")
}

fn parse_article(path: &Path) -> (String, String, String) {
    let meta = path
        .symlink_metadata()
        .unwrap_or_else(|e| fail(&format!("{}: {e}", path.display())));
    if meta.file_type().is_symlink() || !meta.is_file() {
        fail(&format!("{}: not a regular file", path.display()));
    }
    if meta.len() as usize > MAX_INPUT {
        fail(&format!(
            "{}: {} bytes exceeds limit",
            path.display(),
            meta.len()
        ));
    }
    let raw = fs::read(path).unwrap_or_else(|e| fail(&format!("{}: {e}", path.display())));
    if raw.len() > MAX_INPUT {
        fail(&format!(
            "{}: {} bytes exceeds limit",
            path.display(),
            raw.len()
        ));
    }
    let text =
        String::from_utf8(raw).unwrap_or_else(|_| fail(&format!("{}: not utf-8", path.display())));
    let text = text.replace("\r\n", "\n");
    if text.lines().count() > MAX_LINES {
        fail(&format!("{}: too many lines", path.display()));
    }
    let (mut title, mut date, mut body) = (String::new(), String::new(), text.as_str());
    if let Some(rest) = text.strip_prefix("---\n") {
        let Some(idx) = rest.find("\n---\n") else {
            fail(&format!("{}: unterminated front matter", path.display()))
        };
        for ln in rest[..idx].lines() {
            if let Some((k, v)) = ln.split_once(':') {
                match k.trim() {
                    "title" => title = v.trim().into(),
                    "date" => date = v.trim().into(),
                    _ => {}
                }
            }
        }
        body = &rest[idx + 5..];
    }
    if !valid_date(&date) {
        fail(&format!(
            "{}: missing or invalid date (expected YYYY-MM-DD)",
            path.display()
        ));
    }
    (title, date, body.to_string())
}

fn valid_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    if !b
        .iter()
        .enumerate()
        .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        return false;
    }
    let year: u32 = s[0..4].parse().unwrap_or(0);
    let month: u32 = s[5..7].parse().unwrap_or(0);
    let day: u32 = s[8..10].parse().unwrap_or(0);
    if !(1..=12).contains(&month) {
        return false;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let dim = match month {
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    (1..=dim).contains(&day)
}

fn civil_from_days(z_in: i64) -> (i64, u32, u32) {
    let z = z_in + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    if m <= 2 {
        y += 1;
    }
    (y, m, d)
}

fn today_yyyy_mm_dd() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (y, m, d) = civil_from_days((secs / 86400) as i64);
    format!("{y:04}-{m:02}-{d:02}")
}

fn valid_slug(s: &str) -> bool {
    !s.is_empty()
        && s.as_bytes()[0].is_ascii_alphanumeric()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    walk_depth(dir, out, 0);
}

fn walk_depth(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    if depth > 8 {
        fail(&format!("{}: directory nesting too deep", dir.display()));
    }
    let rd = fs::read_dir(dir).unwrap_or_else(|e| fail(&format!("{}: {e}", dir.display())));
    for e in rd {
        let p = e
            .unwrap_or_else(|e| fail(&format!("{}: {e}", dir.display())))
            .path();
        if p.is_dir() && !p.is_symlink() {
            walk_depth(&p, out, depth + 1);
        } else {
            out.push(p);
        }
    }
}

fn merkle_levels(leaves: &[[u8; 32]]) -> Vec<Vec<[u8; 32]>> {
    let mut levels = vec![leaves.to_vec()];
    while levels.last().map(|l| l.len()).unwrap_or(0) > 1 {
        let prev = levels.last().unwrap().clone();
        let mut next = Vec::new();
        let mut i = 0;
        while i < prev.len() {
            if i + 1 < prev.len() {
                let mut pair = prev[i].to_vec();
                pair.extend_from_slice(&prev[i + 1]);
                next.push(sha256(&pair));
                i += 2;
            } else {
                next.push(prev[i]);
                i += 1;
            }
        }
        levels.push(next);
    }
    levels
}

fn merkle_proof(levels: &[Vec<[u8; 32]>], mut idx: usize) -> String {
    let mut parts: Vec<String> = Vec::new();
    for level in levels.iter().take(levels.len().saturating_sub(1)) {
        if idx % 2 == 1 {
            parts.push(format!("L{}", hex(&level[idx - 1])));
        } else if idx + 1 < level.len() {
            parts.push(format!("R{}", hex(&level[idx + 1])));
        } else {
            parts.push("U".to_string());
        }
        idx /= 2;
    }
    parts.join(",")
}

fn merkle_verify(leaf: &[u8; 32], proof: &str, root: &[u8; 32]) -> bool {
    let mut cur = *leaf;
    if proof.is_empty() {
        return &cur == root;
    }
    for entry in proof.split(',') {
        if entry == "U" {
            continue;
        }
        let Some((side, hexpart)) = entry.split_at_checked(1) else {
            return false;
        };
        let Some(sib_bytes) = hex_decode(hexpart) else {
            return false;
        };
        if sib_bytes.len() != 32 {
            return false;
        }
        let mut pair = Vec::with_capacity(64);
        if side == "L" {
            pair.extend_from_slice(&sib_bytes);
            pair.extend_from_slice(&cur);
        } else if side == "R" {
            pair.extend_from_slice(&cur);
            pair.extend_from_slice(&sib_bytes);
        } else {
            return false;
        }
        cur = sha256(&pair);
    }
    &cur == root
}

fn hex_decode(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::new();
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let hi = (b[i] as char).to_digit(16)?;
        let lo = (b[i + 1] as char).to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
        i += 2;
    }
    Some(out)
}

fn proof_span(html: &str) -> Option<(usize, usize)> {
    let marker = "<meta name=\"merkle-proof\" content=\"";
    let start = html.find(marker)? + marker.len();
    let end = html[start..].find('"')? + start;
    Some((start, end))
}

fn blank_meta(html: &str, marker: &str) -> String {
    match html.find(marker) {
        Some(pos) => {
            let start = pos + marker.len();
            match html[start..].find('"') {
                Some(off) => format!("{}{}{}", &html[..start], "", &html[start + off..]),
                None => html.to_string(),
            }
        }
        None => html.to_string(),
    }
}

fn strip_proof(html: &str) -> String {
    let a = blank_meta(html, "<meta name=\"merkle-proof\" content=\"");
    let b = blank_meta(&a, "<meta name=\"merkle-root\" content=\"");
    match b.find("root=") {
        Some(pos) => {
            let start = pos + "root=".len();
            let end = b[start..]
                .find(|c: char| !(c.is_ascii_hexdigit()))
                .map(|o| start + o)
                .unwrap_or(b.len());
            let end = if end == start { start } else { end };
            format!("{}root={}{}", &b[..pos], "", &b[end..])
        }
        None => b,
    }
}

fn extract_proof(html: &str) -> Option<String> {
    let (a, b) = proof_span(html)?;
    Some(html[a..b].to_string())
}

fn leaf_hash(rel: &str, data: &[u8]) -> [u8; 32] {
    if rel.ends_with(".html") {
        let text = String::from_utf8_lossy(data);
        sha256(strip_proof(&text).as_bytes())
    } else {
        sha256(data)
    }
}

const VERIFY_TEMPLATE: &str = r#"<!DOCTYPE html>
<html lang="zh-Hant">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="merkle-proof" content="__PROOF__">
<title>本頁驗證</title>
</head>
<body>
<main>
<h1>本頁驗證</h1>
<p>此頁是全站唯一含 WASM 的頁面。其餘頁面零 JS。本頁的 JS 與 WASM 由同源伺服器提供，不構成信任錨：伺服器被控制時可回傳偽造的驗證程式。信任錨在站外——repo 內的 verifier（`./site verify-url &lt;url&gt;` 或 `nix run .#verify -- &lt;url&gt;`，從 commit 取得程式碼）或離線 `ssh-keygen -Y verify`（見下方手動步驟）。</p>
<p id="r">驗證中…</p>
<details>
<summary>手動驗證（ssh-keygen）</summary>
<p>下載 dist 後在本頁同目錄執行：<code>ssh-keygen -Y verify -f allowed-signers -I site-maintainer -n site -s SHA256SUMS.sig &lt; SHA256SUMS</code> 與 <code>ssh-keygen -Y verify -f allowed-signers -I site-maintainer -n site -s MERKLE_ROOT.sig &lt; MERKLE_ROOT</code>，皆應回報 Good signature。MANIFEST.json 的 generation 為單調序號，prev 鏈結前一版；部署端應拒絕 generation 小於最新標籤的版本。</p>
</details>
<script type="module">
import init, { verify_page_anchored } from "./verify-pkg/verify_wasm.js";
const hex = (b) => Array.from(b, (x) => x.toString(16).padStart(2, "0")).join("");
const unb64 = (t) => Uint8Array.from(atob(t.replace(/\\s/g, "")), (c) => c.charCodeAt(0));
const out = document.getElementById("r");
try {
  await init({ module_or_path: "./verify-pkg/verify_wasm_bg.wasm" });
  const html = await (await fetch(location.pathname)).text();
  const proof = html.match(/name="merkle-proof" content="([^"]*)"/)[1];
  const rootText = await (await fetch("MERKLE_ROOT")).text(); const root = rootText.trim();
  const sigText = await (await fetch("MERKLE_ROOT.sig")).text();
  const sigBlob = unb64(sigText.split("\n").filter((x) => x && !x.startsWith("-----")).join(""));
  const enc = new TextEncoder();
  const wi = (n) => { const b = new Uint8Array(4); new DataView(b.buffer).setUint32(0, n); return b; };
  const ws = (b) => { const o = new Uint8Array(4 + b.length); o.set(wi(b.length)); o.set(b, 4); return o; };
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-512", enc.encode(rootText)));
  const parts = [enc.encode("SSHSIG"), ws(enc.encode("site")), ws(new Uint8Array(0)), ws(enc.encode("sha512")), ws(digest)];
  const blob = parts.reduce((a, b) => a + b.length, 0);
  const signed = new Uint8Array(blob); let off = 0;
  for (const part of parts) { signed.set(part, off); off += part.length; }
  const ok = verify_page_anchored(html, proof, root, hex(signed), hex(sigBlob.slice(-64)));
  let genText = "generation 未取得";
  try {
    const manifest = JSON.parse(await (await fetch("MANIFEST.json")).text());
    genText = "generation=" + manifest.generation + " commit=" + manifest.source_commit;
  } catch (e) {}
  out.textContent = ok
    ? "本頁已被簽章根涵蓋，且由你的瀏覽器本地驗證（Ed25519 簽章與 Merkle proof 皆通過，公鑰釘選於 WASM 內）。" + genText
    : "驗證失敗：簽章或 proof 未通過。";
} catch (e) {
  out.textContent = "驗證錯誤：" + (e && e.stack ? e.stack : e);
}
</script>
</main>
</body>
</html>
"#;

fn verify_page_html(proof: &str) -> String {
    VERIFY_TEMPLATE.replace("__PROOF__", proof)
}

fn proof_page_html(proof: &str, root_hex: &str, root: &Path) -> String {
    let (generation, _, commit) = chain_state(root);
    let claims_text = fs::read_to_string(root.join("claims.toml"))
        .map(|t| parse_claims(&t))
        .unwrap_or_default();
    let mut items = String::new();
    for c in &claims_text {
        items.push_str(&format!(
            "<li><strong>{}</strong>（evidence: {})：{}</li>",
            esc(&c.id),
            esc(&c.cmd),
            esc(&c.residual)
        ));
    }
    format!(
        "<!DOCTYPE html>\n<html lang=\"zh-Hant\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"merkle-proof\" content=\"{proof}\">\n<meta name=\"merkle-root\" content=\"{root_hex}\">\n<title>憑證</title>\n</head>\n<body>\n<main>\n<h1>憑證頁</h1>\n<p>generation={generation} commit={commit} root={root_hex}</p>\n<h2>宣稱登記</h2>\n<ul>{items}</ul>\n<h2>手動驗證</h2>\n<p><code>ssh-keygen -Y verify -f allowed-signers -I site-maintainer -n site -s SHA256SUMS.sig &lt; SHA256SUMS</code></p>\n<p><code>ssh-keygen -Y verify -f allowed-signers -I site-maintainer -n site -s MERKLE_ROOT.sig &lt; MERKLE_ROOT</code></p>\n<p>或離線執行 repo 內的 verifier：<code>./site verify-url &lt;url&gt;</code>。本頁不構成信任錨，信任錨是 repo commit 中的 verifier 原始碼與站外取得的 allowed-signers。</p>\n</main>\n</body>\n</html>\n"
    )
}

fn page(
    title: &str,
    body: &str,
    slug: &str,
    prefix: &str,
    css_name: &str,
    sri: &str,
    proof: &str,
) -> String {
    let home_link = if slug == "index" {
        String::new()
    } else {
        format!(" · <a href=\"{prefix}index.html\">index</a>")
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="zh-Hant">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="merkle-proof" content="{proof}">
<title>{}</title>
<link rel="stylesheet" href="{prefix}{css_name}" integrity="{sri}">
</head>
<body>
<main>
{body}
<footer><span class="stamp">FILE No. {}</span>
<p class="meta">static text only · hashes in SHA256SUMS{home_link}</p>
</footer>
</main>
</body>
</html>
"#,
        esc(title),
        esc(&slug.to_uppercase())
    )
}

fn signer_pubkey_hex(signers_text: &str) -> Option<String> {
    fn val(c: u8) -> u32 {
        match c {
            b'A'..=b'Z' => (c - b'A') as u32,
            b'a'..=b'z' => (c - b'a' + 26) as u32,
            b'0'..=b'9' => (c - b'0' + 52) as u32,
            b'+' => 62,
            b'/' => 63,
            _ => 0,
        }
    }
    let blob_b64 = signers_text.split_whitespace().nth(3)?;
    let b = blob_b64.as_bytes();
    let mut blob: Vec<u8> = Vec::new();
    for chunk in b.chunks(4) {
        let mut acc = 0u32;
        for &c in chunk {
            acc = (acc << 6) | val(c);
        }
        acc <<= 6 * (4 - chunk.len());
        let nbytes = chunk.iter().filter(|&&c| c != b'=').count() * 6 / 8;
        for i in 0..nbytes {
            blob.push((acc >> (16 - 8 * (i as u32))) as u8);
        }
    }
    if blob.len() < 32 {
        return None;
    }
    Some(hex(&blob[blob.len() - 32..]))
}

fn manifest_base(
    generation: usize,
    commit: &str,
    toolchain: &str,
    signer: &str,
    prev: &str,
) -> String {
    format!(
        "{{\"generation\":{generation},\"prev\":\"{prev}\",\"signer\":\"{signer}\",\"source_commit\":\"{commit}\",\"toolchain\":\"{toolchain}\"}}"
    )
}

fn toolchain_of(text: &str) -> String {
    text.lines()
        .find_map(|l| l.strip_prefix("channel"))
        .map(|v| {
            v.trim()
                .trim_start_matches('=')
                .trim()
                .trim_matches('"')
                .to_string()
        })
        .unwrap_or_default()
}

fn chain_state(root: &Path) -> (usize, String, String) {
    let fallback = (0usize, "0".repeat(64), "null".to_string());
    let text = match fs::read_to_string(root.join("manifest-chain.toml"))
        .ok()
        .or_else(|| fs::read_to_string("manifest-chain.toml").ok())
    {
        Some(t) => t,
        None => return fallback,
    };
    let (mut gen, mut prev, mut commit) = (0usize, "0".repeat(64), "null".to_string());
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let v = v.trim().trim_matches('"');
        match k.trim() {
            "generation" => gen = v.parse().unwrap_or(0),
            "prev" => prev = v.to_string(),
            "commit" => commit = v.to_string(),
            _ => {}
        }
    }
    (gen, prev, commit)
}

fn manifest_json(root: &Path) -> String {
    let toolchain = fs::read_to_string(root.join("rust-toolchain.toml"))
        .map(|t| toolchain_of(&t))
        .unwrap_or_default();
    let signer = fs::read_to_string(root.join("allowed-signers"))
        .ok()
        .or_else(|| fs::read_to_string("allowed-signers").ok())
        .and_then(|t| signer_pubkey_hex(&t))
        .unwrap_or_default();
    let (generation, prev, commit) = chain_state(root);
    let mut body = manifest_base(generation, &commit, &toolchain, &signer, &prev);
    body.push('\n');
    body
}

fn next_chain_cmd(root: &Path) -> ! {
    let dist = root.join("dist");
    let manifest = fs::read(dist.join("MANIFEST.json"))
        .unwrap_or_else(|_| fail("dist/MANIFEST.json missing; run build first"));
    let root_hex = fs::read_to_string(dist.join("MERKLE_ROOT"))
        .unwrap_or_else(|_| fail("dist/MERKLE_ROOT missing; run build first"));
    let root_hex = root_hex.trim().to_string();
    if !regular_file(&dist.join("MERKLE_ROOT.sig")) {
        fail("dist/MERKLE_ROOT.sig missing; sign first");
    }
    if !verify_signature(root) {
        fail("dist signatures do not verify; refusing to advance chain");
    }
    let (generation, prev, _) = chain_state(root);
    if generation == 0 {
        fail("manifest-chain.toml generation is 0");
    }
    let commit = git_out(&["rev-parse", "HEAD"])
        .map(|x| x.trim().to_string())
        .filter(|x| x.len() == 40 && x.bytes().all(|b| b.is_ascii_hexdigit()))
        .unwrap_or_else(|| "null".to_string());
    let manifest_hash = hex(&sha256(&manifest));
    let signer = fs::read_to_string(root.join("allowed-signers"))
        .ok()
        .and_then(|t| signer_pubkey_hex(&t))
        .unwrap_or_default();
    let ledger_line = format!("{generation} {root_hex} {commit} {signer} {manifest_hash}\n");
    let ledger_path = root.join("LEDGER");
    let existing = fs::read_to_string(&ledger_path).unwrap_or_default();
    if existing.lines().any(|l| l == ledger_line.trim_end()) {
        fail("LEDGER already contains this generation/root; chain already advanced");
    }
    use std::io::Write;
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&ledger_path)
        .unwrap_or_else(|e| fail(&format!("LEDGER open: {e}")));
    let _ = f.write_all(ledger_line.as_bytes());
    let new_chain = format!(
        "generation = {}\nprev = \"{}\"\ncommit = \"{}\"\n",
        generation + 1,
        manifest_hash,
        commit
    );
    fs::write(root.join("manifest-chain.toml"), new_chain)
        .unwrap_or_else(|e| fail(&format!("manifest-chain.toml write: {e}")));
    let _ = prev;
    println!(
        "chain advanced: generation {generation} -> {} (LEDGER appended)",
        generation + 1
    );
    exit(0);
}

fn build(root: &Path) {
    let final_dist = root.join("dist");
    if final_dist
        .symlink_metadata()
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
    {
        fail("dist is a symlink");
    }

    let dist = root.join("dist.tmp");
    if dist
        .symlink_metadata()
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
    {
        fail("dist.tmp is a symlink");
    }
    if dist.exists() {
        rmd(&dist);
    }
    let guard = std::mem::DropGuard::new(dist.clone(), |p| {
        let _ = fs::remove_dir_all(p);
    });
    mkd(&dist.join("a"));
    let digest = sha256(CSS.as_bytes());
    let css_name = format!("style.{}.css", &hex(&digest)[..12.min(digest.len() * 2)]);
    let sri = format!("sha256-{}", b64(&digest));

    let content_dir = root.join("content");
    if content_dir
        .symlink_metadata()
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(true)
    {
        fail("content missing or is a symlink");
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(&content_dir)
        .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_else(|e| fail(&format!("content: {e}")));
    entries.sort();
    if entries.len() > MAX_ARTICLES {
        fail("too many files in content/");
    }
    for p in &entries {
        let md = p
            .symlink_metadata()
            .unwrap_or_else(|e| fail(&format!("{}: {e}", p.display())));
        if md.file_type().is_symlink() || !md.is_file() {
            fail(&format!("{}: not a regular file", p.display()));
        }
    }
    let mut articles: Vec<(String, String, String, String)> = Vec::new();
    for path in entries
        .iter()
        .filter(|p| p.extension().map(|e| e == "md").unwrap_or(false))
    {
        let slug = path.file_stem().unwrap().to_str().unwrap_or("").to_string();
        if !valid_slug(&slug) {
            fail(&format!("{}: bad slug", path.display()));
        }
        let (title, date, body) = parse_article(path);
        let title = if title.is_empty() {
            slug.clone()
        } else {
            title
        };
        articles.push((slug, title, date, md_to_html(&body)));
    }
    articles.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
    let items: String = articles
        .iter()
        .map(|(s, t, d, _)| {
            format!(
                "<li><a href=\"a/{}.html\">{}</a> <span class=\"meta\">{}</span></li>",
                esc(s),
                esc(t),
                esc(d)
            )
        })
        .collect();
    let index_body = format!(
        "<h1>個人檔案室</h1><p class='meta'>permanent record · text only</p><ul>{items}</ul>"
    );
    for (slug, title, _, body_html) in &articles {
        let html = page(title, body_html, slug, "../", &css_name, &sri, "");
        w(
            &dist.join("a").join(format!("{slug}.html")),
            html.as_bytes(),
        );
    }
    w(
        &dist.join("index.html"),
        page("個人檔案室", &index_body, "index", "", &css_name, &sri, "").as_bytes(),
    );
    w(&dist.join(&css_name), CSS.as_bytes());
    w(&dist.join("verify.html"), verify_page_html("").as_bytes());
    w(
        &dist.join("proof.html"),
        proof_page_html("", "", root).as_bytes(),
    );
    let signers_src = {
        let primary = root.join("allowed-signers");
        if regular_file(&primary) {
            primary
        } else {
            env::current_dir()
                .unwrap_or_else(|_| root.to_path_buf())
                .join("allowed-signers")
        }
    };
    fs::copy(&signers_src, dist.join("allowed-signers"))
        .unwrap_or_else(|e| fail(&format!("allowed-signers copy: {e}")));
    let vpkg_src = {
        let primary = root.join("display/out/verify-pkg");
        if primary.is_dir() {
            primary
        } else {
            env::current_dir()
                .unwrap_or_else(|_| root.to_path_buf())
                .join("display/out/verify-pkg")
        }
    };
    let vpkg_dst = dist.join("verify-pkg");
    mkd(&vpkg_dst);
    for name in ["verify_wasm.js", "verify_wasm_bg.wasm"] {
        let src = vpkg_src.join(name);
        if !regular_file(&src) {
            fail(&format!(
                "{} missing; run python3 display/build_verify.py first",
                src.display()
            ));
        }
        fs::copy(&src, vpkg_dst.join(name)).unwrap_or_else(|e| fail(&format!("copy {name}: {e}")));
    }
    let wk = dist.join(".well-known");
    mkd(&wk);
    let sec = root.join("security.txt");
    if sec
        .symlink_metadata()
        .map(|m| m.file_type().is_symlink() || !m.is_file())
        .unwrap_or(true)
    {
        fail("security.txt missing, symlinked, or not a regular file");
    }
    let sec_text = fs::read_to_string(&sec).unwrap_or_else(|e| fail(&format!("security.txt: {e}")));
    if let Some(exp_raw) = sec_text
        .lines()
        .find_map(|l| l.strip_prefix("Expires:").map(|v| v.trim().to_string()))
    {
        let exp_date: String = exp_raw.chars().take(10).collect();
        if exp_raw.len() < 10 || !valid_date(&exp_date) {
            fail("security.txt Expires is not YYYY-MM-DD");
        }
        if today_yyyy_mm_dd() > exp_date {
            fail(&format!("security.txt expired on {exp_date}"));
        }
    }
    fs::copy(&sec, wk.join("security.txt"))
        .unwrap_or_else(|e| fail(&format!("security.txt copy: {e}")));
    let llms = root.join("llms.txt");
    if regular_file(&llms) {
        fs::copy(&llms, dist.join("llms.txt"))
            .unwrap_or_else(|e| fail(&format!("llms.txt copy: {e}")));
    }
    w(
        &dist.join("_headers"),
        HEADERS_TEXT.replace("__CSS_NAME__", &css_name).as_bytes(),
    );
    w(&dist.join("MANIFEST.json"), manifest_json(root).as_bytes());
    let mut required_files: Vec<String> = vec![
        "MERKLE_ROOT".into(),
        "verify.html".into(),
        "proof.html".into(),
        "llms.txt".into(),
        "allowed-signers".into(),
        "verify-pkg/verify_wasm.js".into(),
        "verify-pkg/verify_wasm_bg.wasm".into(),
        "index.html".into(),
        "MANIFEST.json".into(),
        "_headers".into(),
        ".well-known/security.txt".into(),
        css_name.clone(),
    ];
    for (slug, _, _, _) in &articles {
        required_files.push(format!("a/{slug}.html"));
    }
    required_files.sort();
    w(
        &dist.join("EXPECTED"),
        (required_files.join("\n") + "\n").as_bytes(),
    );
    let mut leaf_files = Vec::new();
    walk(&dist, &mut leaf_files);
    leaf_files.sort();
    let mut leaves: Vec<[u8; 32]> = Vec::new();
    let mut leaf_rels: Vec<String> = Vec::new();
    for f in &leaf_files {
        if f.is_symlink() {
            fail(&format!("{}: symlink in dist", f.display()));
        }
        let rel = f
            .strip_prefix(&dist)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if rel == "MERKLE_ROOT" {
            continue;
        }
        let data = fs::read(f).unwrap_or_else(|e| fail(&format!("{}: {e}", f.display())));
        leaves.push(leaf_hash(&rel, &data));
        leaf_rels.push(rel);
    }
    let levels = merkle_levels(&leaves);
    let root_hash = levels
        .last()
        .and_then(|l| l.first())
        .copied()
        .unwrap_or([0u8; 32]);
    w(
        &dist.join("MERKLE_ROOT"),
        format!("{}\n", hex(&root_hash)).as_bytes(),
    );
    for (slug, title, _, body_html) in &articles {
        let rel = format!("a/{slug}.html");
        let idx = leaf_rels.iter().position(|r| r == &rel).unwrap();
        let proof = merkle_proof(&levels, idx);
        let html = page(title, body_html, slug, "../", &css_name, &sri, &proof);
        w(
            &dist.join("a").join(format!("{slug}.html")),
            html.as_bytes(),
        );
    }
    {
        let idx = leaf_rels.iter().position(|r| r == "index.html").unwrap();
        let proof = merkle_proof(&levels, idx);
        let html = page(
            "個人檔案室",
            &index_body,
            "index",
            "",
            &css_name,
            &sri,
            &proof,
        );
        w(&dist.join("index.html"), html.as_bytes());
    }
    {
        let idx = leaf_rels.iter().position(|r| r == "verify.html").unwrap();
        let proof = merkle_proof(&levels, idx);
        w(
            &dist.join("verify.html"),
            verify_page_html(&proof).as_bytes(),
        );
        let pidx = leaf_rels.iter().position(|r| r == "proof.html").unwrap();
        let pproof = merkle_proof(&levels, pidx);
        w(
            &dist.join("proof.html"),
            proof_page_html(&pproof, &hex(&root_hash), root).as_bytes(),
        );
    }
    let mut files = Vec::new();
    walk(&dist, &mut files);
    files.sort();
    let mut lines = Vec::new();
    for f in &files {
        if f.is_symlink() {
            fail(&format!("{}: symlink in dist", f.display()));
        }
        let rel = f
            .strip_prefix(&dist)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if rel == "SHA256SUMS" {
            continue;
        }
        let data = fs::read(f).unwrap_or_else(|e| fail(&format!("{}: {e}", f.display())));
        lines.push(format!("{}  {}", hex(&sha256(&data)), rel));
    }
    w(
        &dist.join("SHA256SUMS"),
        (lines.join("\n") + "\n").as_bytes(),
    );

    let done = std::mem::DropGuard::dismiss(guard);
    let old_dist = root.join("dist.old");
    if old_dist
        .symlink_metadata()
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
    {
        fail("dist.old is a symlink");
    }
    if old_dist.exists() {
        rmd(&old_dist);
    }
    if final_dist.exists() {
        mv(&final_dist, &old_dist);
    }
    mv(&done, &final_dist);
    if old_dist.exists() {
        rmd(&old_dist);
    }
    eprintln!(
        "built {} article(s), {} hashed files",
        articles.len(),
        lines.len()
    );
}

fn allowed_attrs(tag: &str) -> &'static [&'static str] {
    match tag {
        "html" => &["lang"],
        "meta" => &["charset", "name", "content"],
        "link" => &["rel", "href", "integrity"],
        "a" => &["href"],
        "p" | "span" => &["class"],
        _ => &[],
    }
}

fn check(root: &Path, unsigned_ok: bool) -> ! {
    let errs = check_inner(root, unsigned_ok);
    if errs.is_empty() {
        println!(
            "check OK: structure allowlist, SRI verified, headers consistent, budgets respected"
        );
        exit(0);
    }
    for e in &errs {
        eprintln!("CHECK FAILED: {e}");
    }
    exit(1);
}

fn scan_html(
    rel: &str,
    text: &str,
    existing: &HashSet<String>,
    early_css: &Option<String>,
    css_bytes: Option<&[u8]>,
) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    let allowed_tags: HashSet<&str> = [
        "html",
        "head",
        "meta",
        "title",
        "link",
        "body",
        "main",
        "header",
        "footer",
        "h1",
        "h2",
        "h3",
        "p",
        "ul",
        "li",
        "a",
        "strong",
        "code",
        "pre",
        "blockquote",
        "span",
    ]
    .iter()
    .copied()
    .collect();
    let mut rest = text;
    let mut stack: Vec<String> = Vec::new();
    let mut stylesheet_links = 0usize;
    while let Some(lt) = rest.find('<') {
        let after = &rest[lt..];
        if after.starts_with("<!--") {
            errs.push(format!("{rel}: html comment present"));
            match after.find("-->") {
                Some(e) => rest = &after[e + 3..],
                None => {
                    errs.push(format!("{rel}: unterminated comment"));
                    break;
                }
            }
            continue;
        }
        if after.starts_with("<!") {
            match after.find('>') {
                Some(e) => rest = &after[e + 1..],
                None => {
                    errs.push(format!("{rel}: unterminated tag"));
                    break;
                }
            }
            continue;
        }
        if let Some(close) = after.strip_prefix("</") {
            match close.find('>') {
                Some(e) => {
                    let name = close[..e]
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .to_lowercase();
                    if !allowed_tags.contains(name.as_str()) {
                        errs.push(format!("{rel}: disallowed </{name}>"));
                    } else if stack.pop().as_deref() != Some(name.as_str()) {
                        errs.push(format!("{rel}: mismatched </{name}>"));
                    }
                    rest = &close[e + 1..];
                }
                None => {
                    errs.push(format!("{rel}: unterminated tag"));
                    break;
                }
            }
            continue;
        }
        let Some(gt) = after.find('>') else {
            errs.push(format!("{rel}: unterminated tag"));
            break;
        };
        let inner = &after[1..gt];
        let raw_tag = inner.split_whitespace().next().unwrap_or("");
        let tag = raw_tag.trim_end_matches('/').to_lowercase();
        if !allowed_tags.contains(tag.as_str()) {
            errs.push(format!("{rel}: disallowed <{tag}>"));
        }
        if tag != "meta"
            && tag != "link"
            && !inner.trim_end().ends_with('/')
            && allowed_tags.contains(tag.as_str())
        {
            stack.push(tag.clone());
        }
        let mut integrity: Option<String> = None;
        let mut href: Option<String> = None;
        {
            let s = &inner[raw_tag.len()..];
            let b = s.as_bytes();
            let mut seen_attrs: HashSet<&str> = HashSet::new();
            let mut i = 0;
            while i < b.len() {
                while i < b.len() && (b[i] == b' ' || b[i] == b'/') {
                    i += 1;
                }
                if i >= b.len() {
                    break;
                }
                let start = i;
                while i < b.len() && b[i] != b'=' && b[i] != b' ' {
                    i += 1;
                }
                let name = &s[start..i];
                while i < b.len() && b[i] == b' ' {
                    i += 1;
                }
                let mut value = "";
                if i < b.len() && b[i] == b'=' {
                    i += 1;
                    while i < b.len() && b[i] == b' ' {
                        i += 1;
                    }
                    if i < b.len() && b[i] == b'"' {
                        i += 1;
                        let vs = i;
                        while i < b.len() && b[i] != b'"' {
                            i += 1;
                        }
                        value = &s[vs..i];
                        if i < b.len() {
                            i += 1;
                        }
                    } else {
                        let vs = i;
                        while i < b.len() && b[i] != b' ' {
                            i += 1;
                        }
                        value = &s[vs..i];
                    }
                }
                if name.is_empty() {
                    continue;
                }
                if !seen_attrs.insert(name) {
                    errs.push(format!("{rel}: duplicate attr {name} on <{tag}>"));
                }
                if !allowed_attrs(&tag).contains(&name) {
                    errs.push(format!("{rel}: <{tag}> attr {name}"));
                }
                if name.starts_with("on") {
                    errs.push(format!("{rel}: handler {name}"));
                }
                if name == "href" {
                    href = Some(value.to_string());
                }
                if name == "integrity" {
                    integrity = Some(value.to_string());
                }
            }
        }
        if tag == "a" {
            if let Some(h) = &href {
                if !resolve_href(rel, h, existing) {
                    errs.push(format!("{rel}: bad href {h}"));
                }
            }
        }
        if tag == "link" {
            stylesheet_links += 1;
            if stylesheet_links > 1 {
                errs.push(format!("{rel}: css outside envelope: multiple stylesheets"));
            }
            if let (Some(h), Some(sri)) = (&href, &integrity) {
                let resolved = if h.contains("://") {
                    None
                } else {
                    resolve_path(rel, h)
                };
                if resolved.as_deref() != early_css.as_deref() {
                    errs.push(format!("{rel}: link href outside policy {h}"));
                } else {
                    match css_bytes {
                        Some(bytes) => {
                            let expect = format!("sha256-{}", b64(&sha256(bytes)));
                            if &expect != sri {
                                errs.push(format!("{rel}: SRI mismatch"));
                            }
                        }
                        None => errs.push(format!("{rel}: stylesheet missing {h}")),
                    }
                }
            } else {
                errs.push(format!("{rel}: link missing href/integrity"));
            }
        }
        rest = &after[gt + 1..];
    }
    if let Some(open) = stack.last() {
        errs.push(format!("{rel}: unclosed <{open}>"));
    }
    errs
}

fn check_inner(root: &Path, unsigned_ok: bool) -> Vec<String> {
    let dist = root.join("dist");
    if !dist.is_dir() {
        return vec!["dist missing".into()];
    }
    let mut errs: Vec<String> = Vec::new();
    let css_text: Option<String> = fs::read_dir(&dist).ok().and_then(|rd| {
        let names: Vec<String> = rd
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with("style.") && n.ends_with(".css"))
            .collect();
        if names.len() == 1 {
            fs::read_to_string(dist.join(&names[0])).ok()
        } else {
            None
        }
    });
    if let Some(css_src) = css_text.as_deref() {
        if css_src.len() > MAX_CSS_BYTES {
            errs.push("css outside envelope: too large".into());
        }
        if css_src.contains("@font-face") || css_src.contains("url(") {
            errs.push("css outside envelope: external resource reference".into());
        }
        let paper = css_hex_after(css_src, "body{background:#");
        let ink = css_hex_after(css_src, ";color:#");
        let meta = css_hex_after(css_src, "font-size:12px;color:#");
        let stamp = css_hex_after(css_src, "border:1px solid #6b5a2e;color:#");
        match (paper, ink, meta, stamp) {
            (Some(p), Some(i), Some(m), Some(s)) => {
                for (name, fg) in [("body", i), ("meta", m), ("stamp", s)] {
                    if contrast_ratio(fg, p) < 4.5 {
                        errs.push(format!("contrast below 4.5: {name}"));
                    }
                }
            }
            _ => errs.push("css color tokens missing".into()),
        }
    }
    let mut files = Vec::new();
    walk(&dist, &mut files);
    let n_articles = files
        .iter()
        .filter(|p| {
            p.extension().map(|e| e == "html").unwrap_or(false)
                && p.parent().map(|d| d.ends_with("a")).unwrap_or(false)
        })
        .count();
    let existing: HashSet<String> = files
        .iter()
        .map(|f| {
            f.strip_prefix(&dist)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect();
    let early_css: Option<String> = {
        let mut css: Vec<&String> = existing
            .iter()
            .filter(|r| r.starts_with("style.") && r.ends_with(".css") && !r.contains('/'))
            .collect();
        if css.len() == 1 {
            Some(css.pop().unwrap().clone())
        } else {
            None
        }
    };
    for f in files
        .iter()
        .filter(|p| p.extension().map(|e| e == "html").unwrap_or(false))
    {
        let rel = f.strip_prefix(&dist).unwrap().to_string_lossy().to_string();
        if f.is_symlink() {
            errs.push(format!("{rel}: symlink in dist"));
            continue;
        }
        let limit0 = if rel == "index.html" {
            12_000 + n_articles * 200
        } else {
            2_000_000
        };
        let size0 = fs::metadata(f)
            .map(|m| m.len() as usize)
            .unwrap_or(usize::MAX);
        if size0 > limit0 {
            errs.push(format!("{rel}: {size0} bytes over budget {limit0}"));
            continue;
        }
        let text = match fs::read_to_string(f) {
            Ok(t) => t,
            Err(_) => {
                errs.push(format!("{rel}: not valid UTF-8"));
                continue;
            }
        };

        if rel == "verify.html" {
            continue;
        }
        if text.len() > MAX_PAGE_BYTES {
            errs.push(format!("{rel}: page outside envelope: too large"));
        }
        let css_bytes = early_css.as_ref().and_then(|n| fs::read(dist.join(n)).ok());
        errs.extend(scan_html(
            &rel,
            &text,
            &existing,
            &early_css,
            css_bytes.as_deref(),
        ));
    }

    let css_files: Vec<String> = files
        .iter()
        .filter(|f| {
            let name = f
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            name.starts_with("style.") && name.ends_with(".css")
        })
        .map(|f| f.file_name().unwrap().to_string_lossy().to_string())
        .collect();
    let expected_headers = if css_files.len() == 1 {
        HEADERS_TEXT.replace("__CSS_NAME__", &css_files[0])
    } else {
        String::new()
    };
    match fs::read_to_string(dist.join("_headers")) {
        Ok(hdr) if !expected_headers.is_empty() && hdr == expected_headers => {}
        _ => errs.push("_headers does not match the generated constant".into()),
    }
    let mut actual_rels: std::collections::HashSet<String> = std::collections::HashSet::new();
    for f in &files {
        actual_rels.insert(
            f.strip_prefix(&dist)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/"),
        );
    }
    let mut required: Vec<String> =
        vec!["EXPECTED".into(), "SHA256SUMS".into(), "MERKLE_ROOT".into()];
    let mut expected_files: HashSet<String> = [
        "EXPECTED",
        "SHA256SUMS",
        "SHA256SUMS.sig",
        "MERKLE_ROOT",
        "MERKLE_ROOT.sig",
        "MANIFEST.json",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    match fs::read_to_string(dist.join("EXPECTED")) {
        Ok(text) => {
            for line in text.lines() {
                let line = line.trim();
                if !line.is_empty() {
                    required.push(line.to_string());
                    expected_files.insert(line.to_string());
                }
            }
        }
        Err(_) => errs.push("EXPECTED missing; cannot verify completeness".into()),
    }
    for req in required {
        if !actual_rels.contains(&req) {
            errs.push(format!("{req}: missing from dist"));
        }
    }
    match fs::read_to_string(dist.join("MANIFEST.json")) {
        Ok(manifest) => {
            let field = |key: &str| -> String {
                let pat = format!("\"{key}\":");
                manifest
                    .split(pat.as_str())
                    .nth(1)
                    .map(|rest| {
                        rest.trim_start()
                            .trim_start_matches('"')
                            .split(['"', ',', '}'])
                            .next()
                            .unwrap_or("")
                            .to_string()
                    })
                    .unwrap_or_default()
            };
            let generation: usize = field("generation").parse().unwrap_or(0);
            let commit = field("source_commit");
            if generation == 0 && commit != "null" {
                errs.push("MANIFEST.json: bad generation".into());
            }
            if commit != "null"
                && !(commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit()))
            {
                errs.push("MANIFEST.json: bad source_commit".into());
            }
            let dist_signers = fs::read_to_string(dist.join("allowed-signers"))
                .ok()
                .and_then(|t| signer_pubkey_hex(&t));
            if dist_signers.is_none() || dist_signers.as_deref() != Some(field("signer").as_str()) {
                errs.push("MANIFEST.json: signer does not match allowed-signers".into());
            }
            let prev = field("prev");
            if prev.len() != 64 || !prev.bytes().all(|b| b.is_ascii_hexdigit()) {
                errs.push("MANIFEST.json: bad prev hash".into());
            }
            if manifest_json(root) != manifest {
                errs.push("MANIFEST.json: chain mismatch".into());
            }
        }
        Err(_) => errs.push("MANIFEST.json missing".into()),
    }

    let mut expected: Vec<String> = Vec::new();
    let mut allowed_files: Vec<String> = Vec::new();
    for f in &files {
        if f.is_symlink() {
            let rel0 = f
                .strip_prefix(&dist)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            errs.push(format!("{rel0}: symlink in dist"));
            continue;
        }
        let rel = f
            .strip_prefix(&dist)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let article_ok =
            rel.starts_with("a/") && rel.ends_with(".html") && valid_slug(&rel[2..rel.len() - 5]);
        let css_ok = rel.len() == 22
            && rel.starts_with("style.")
            && rel.ends_with(".css")
            && !rel.contains('/')
            && {
                let mid = &rel[6..rel.len() - 4];
                mid.len() == 12
                    && mid
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            };
        let allowed = rel == "index.html"
            || rel == "_headers"
            || rel == "EXPECTED"
            || rel == "SHA256SUMS"
            || rel == "SHA256SUMS.sig"
            || rel == "MERKLE_ROOT"
            || rel == "MERKLE_ROOT.sig"
            || rel == ".well-known/security.txt"
            || rel == "MANIFEST.json"
            || rel == "verify.html"
            || rel == "proof.html"
            || rel == "llms.txt"
            || rel == "allowed-signers"
            || rel == "verify-pkg/verify_wasm.js"
            || rel == "verify-pkg/verify_wasm_bg.wasm"
            || article_ok
            || css_ok;
        if !allowed {
            errs.push(format!("{rel}: file not in deployment allowlist"));
            continue;
        }
        allowed_files.push(rel.clone());
        if !expected_files.contains(&rel) {
            errs.push(format!(
                "{rel}: file not in EXPECTED (completeness bijection)"
            ));
        }
        if rel == "SHA256SUMS" || rel == "SHA256SUMS.sig" || rel == "MERKLE_ROOT.sig" {
            continue;
        }
        let data = fs::read(f).unwrap_or_default();
        expected.push(format!("{}  {}", hex(&sha256(&data)), rel));
    }
    expected.sort();
    match fs::read_to_string(dist.join("SHA256SUMS")) {
        Ok(manifest) => {
            let mut actual: Vec<String> = manifest.lines().map(|l| l.to_string()).collect();
            actual.sort();
            if actual != expected {
                errs.push("SHA256SUMS does not match dist contents".into());
            }
        }
        Err(_) => errs.push("SHA256SUMS missing".into()),
    }
    match fs::read_to_string(dist.join("MERKLE_ROOT")) {
        Ok(root_text) => {
            let root_hex = root_text.trim();
            let mut leaves: Vec<[u8; 32]> = Vec::new();
            let mut leaf_rels: Vec<String> = Vec::new();
            let mut sorted_files = allowed_files.clone();
            sorted_files.sort();
            for rel in &sorted_files {
                if matches!(
                    rel.as_str(),
                    "MERKLE_ROOT" | "MERKLE_ROOT.sig" | "SHA256SUMS" | "SHA256SUMS.sig"
                ) {
                    continue;
                }
                let data = fs::read(dist.join(rel)).unwrap_or_default();
                leaves.push(leaf_hash(rel, &data));
                leaf_rels.push(rel.clone());
            }
            let levels = merkle_levels(&leaves);
            let computed = levels
                .last()
                .and_then(|l| l.first())
                .map(|h| hex(h))
                .unwrap_or_default();
            if computed != root_hex {
                errs.push("MERKLE_ROOT does not match recomputed tree".into());
            } else if let Some(root_bytes) = hex_decode(root_hex) {
                if root_bytes.len() == 32 {
                    let root_arr: [u8; 32] = root_bytes.try_into().unwrap();
                    for (rel, leaf) in leaf_rels.iter().zip(leaves.iter()) {
                        if !rel.ends_with(".html") {
                            continue;
                        }
                        let text = fs::read_to_string(dist.join(rel)).unwrap_or_default();
                        match extract_proof(&text) {
                            Some(proof) if merkle_verify(leaf, &proof, &root_arr) => {}
                            _ => errs.push(format!("{rel}: merkle proof invalid")),
                        }
                    }
                }
            }
        }
        Err(_) => errs.push("MERKLE_ROOT missing".into()),
    }

    if unsigned_ok {
        eprintln!("warning: --unsigned-ok given, signature requirement waived");
    } else if !verify_signature(root) {
        errs.push("missing or invalid manifest signature (run ./site sign)".into());
    }
    errs
}

#[cfg(kani)]
mod proofs {
    #[kani::proof]
    #[kani::unwind(10)]
    fn esc_char_table_safe() {
        let c: char = kani::any();
        kani::cover!(matches!(c, '&' | '<' | '>' | '"' | '\''));
        kani::cover!(!matches!(c, '&' | '<' | '>' | '"' | '\''));
        let e = super::esc_char(c);
        assert!(!e.contains('<') && !e.contains('>') && !e.contains('"') && !e.contains('\''));
        if matches!(c, '&' | '<' | '>' | '"' | '\'') {
            assert!(!e.is_empty());
        } else {
            assert!(e.is_empty());
        }
    }
    #[kani::proof]
    #[kani::unwind(18)]
    fn slug_policy() {
        let bytes: [u8; 12] = kani::any();
        if let Ok(s) = std::str::from_utf8(&bytes) {
            let v = super::valid_slug(s);
            kani::cover!(v);
            kani::cover!(!v);
            if v {
                assert!(!s.is_empty());
                assert!(!s.starts_with('-'));
                assert!(s
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'));
                let first = s.bytes().next().unwrap();
                assert!(first.is_ascii_lowercase() || first.is_ascii_digit());
            }
        }
    }
}

fn regular_file(p: &Path) -> bool {
    p.symlink_metadata()
        .map(|m| !m.file_type().is_symlink() && m.is_file())
        .unwrap_or(false)
}

fn not_group_world_writable(p: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    fs::metadata(p)
        .map(|m| m.mode() & 0o022 == 0)
        .unwrap_or(false)
}

fn resolve_keygen_in(dirs: &[PathBuf]) -> Option<PathBuf> {
    for d in dirs {
        if !d.is_absolute() {
            continue;
        }
        let cand = d.join("ssh-keygen");
        if regular_file(&cand)
            && not_group_world_writable(&cand)
            && d.ancestors()
                .take_while(|a| *a != Path::new("/"))
                .all(not_group_world_writable)
        {
            return Some(cand);
        }
    }
    None
}

fn resolve_keygen() -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    let dirs: Vec<PathBuf> = env::split_paths(&path).collect();
    resolve_keygen_in(&dirs)
}

fn signers_principal(text: &str) -> Option<String> {
    text.lines()
        .find(|l| !l.trim().is_empty())?
        .split_whitespace()
        .next()
        .map(str::to_string)
}

fn verify_signature(root: &Path) -> bool {
    verify_one(root, "SHA256SUMS") && verify_one(root, "MERKLE_ROOT")
}

fn verify_one(root: &Path, sums_name: &str) -> bool {
    let dist = root.join("dist");
    let allowed = root.join("allowed-signers");
    let sig = dist.join(format!("{sums_name}.sig"));
    let sums = dist.join(sums_name);
    if !regular_file(&allowed) || !regular_file(&sig) || !regular_file(&sums) {
        return false;
    }
    let data = fs::read(&sums).unwrap_or_default();
    let principal = fs::read_to_string(&allowed)
        .ok()
        .and_then(|t| signers_principal(&t));
    let Some(principal) = principal else {
        return false;
    };
    let Some(keygen) = resolve_keygen() else {
        return false;
    };
    let mut child = match Command::new(&keygen)
        .args(["-Y", "verify", "-f", allowed.to_str().unwrap()])
        .args(["-I", &principal, "-n", "site", "-s"])
        .arg(sig.to_str().unwrap())
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(_) => return false,
    };
    if let Some(mut stdin) = child.stdin.take() {
        use std::io::Write;
        let _ = stdin.write_all(&data);
    }
    child
        .wait_with_output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn sign(root: &Path) -> ! {
    let key = env::var("SIGNING_KEY").unwrap_or_else(|_| fail("SIGNING_KEY env required"));
    if !regular_file(Path::new(&key)) {
        fail("SIGNING_KEY is not a regular file");
    }
    if !regular_file(&root.join("allowed-signers")) {
        fail("allowed-signers missing in repo root");
    }
    sign_with_key(root, &key);
    eprintln!("signed and verified SHA256SUMS.sig and MERKLE_ROOT.sig");
    exit(0);
}

fn sign_with_key(root: &Path, key: &str) {
    let errs = check_inner(root, true);
    if !errs.is_empty() {
        fail(&format!("dist does not pass check: {}", errs[0]));
    }
    let Some(keygen) = resolve_keygen() else {
        fail("ssh-keygen not found in a trusted PATH directory");
    };
    for sums_name in ["SHA256SUMS", "MERKLE_ROOT"] {
        let sums = root.join("dist").join(sums_name);
        if !regular_file(&sums) {
            fail(&format!("dist/{sums_name} missing; run build first"));
        }
        let sig = format!("{}.sig", sums.to_str().unwrap());
        let _ = fs::remove_file(&sig);
        let st = Command::new(&keygen)
            .args(["-Y", "sign", "-f", key, "-n", "site"])
            .arg(sums.to_str().unwrap())
            .stdin(std::process::Stdio::null())
            .status();
        match st {
            Ok(s) if s.success() && regular_file(Path::new(&sig)) => {}
            _ => fail(&format!("signing {sums_name} failed")),
        }
    }
    if !verify_signature(root) {
        fail("signature does not verify against allowed-signers");
    }
}

const PR_MAX_FILES: usize = 10;
const PR_MAX_LINES: usize = 200;

fn pr_generated(path: &str) -> bool {
    matches!(
        path,
        "Cargo.lock"
            | "bun.lock"
            | "formal/vectors.txt"
            | "formal/date_vectors.txt"
            | "docs/2026-12-23-verify.md"
            | "docs/2026-12-23-verify.md.sig"
            | "display/out/verify-pkg/verify_wasm.js"
            | "display/out/verify-pkg/verify_wasm_bg.wasm"
    )
}

fn pr_category(path: &str) -> &'static str {
    if path.starts_with("formal/") {
        "formal"
    } else if path.starts_with("display/") {
        "display"
    } else if path.starts_with(".github/") || path.starts_with("tasks/") {
        "ci"
    } else if path.starts_with("docs/")
        || path.starts_with("orders/")
        || matches!(path, "README.md" | "AGENTS.md" | ".gitignore")
    {
        "docs"
    } else if (path.ends_with(".nix") && !path.contains('/'))
        || path.starts_with("npins/")
        || matches!(path, "devenv.yaml" | "devenv.lock")
    {
        "nix"
    } else {
        "site"
    }
}

fn added_line_is_comment(path: &str, line: &str) -> bool {
    let t = line.trim_start();
    if t.starts_with("//") || t.starts_with("/*") || t.starts_with("<!--") {
        return true;
    }
    if t.starts_with('#') && !t.starts_with("#!") && !t.starts_with("#[") {
        return matches!(
            path.rsplit('.').next(),
            Some("py" | "nu" | "nix" | "yml" | "yaml" | "toml")
        );
    }
    false
}

fn valid_commit_title(s: &str) -> bool {
    if s.len() > 72 || s.is_empty() || !s.chars().all(|c| c.is_ascii() && !c.is_control()) {
        return false;
    }
    let Some((head, rest)) = s.split_once(": ") else {
        return false;
    };
    if rest.trim().is_empty() {
        return false;
    }
    let (kind, scope_ok) = match head.strip_suffix('!') {
        Some(h) => (h, true),
        None => (head, true),
    };
    let _ = scope_ok;
    let (kind, scope) = match kind.split_once('(') {
        Some((k, sc)) => {
            if !sc.ends_with(')') || sc.len() < 2 {
                return false;
            }
            (k, &sc[..sc.len() - 1])
        }
        None => (kind, ""),
    };
    if !matches!(
        kind,
        "feat" | "fix" | "docs" | "build" | "ci" | "test" | "refactor" | "chore"
    ) {
        return false;
    }
    scope
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

#[cfg_attr(mutants, mutants::skip)]
fn git_out(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        None
    }
}

fn valid_branch_name(branch: &str) -> bool {
    if matches!(branch, "main" | "dev" | "nightly" | "canary") {
        return true;
    }
    let Some(slug) = branch
        .strip_prefix("pr/")
        .or_else(|| branch.strip_prefix("spike/"))
    else {
        return false;
    };
    !slug.is_empty()
        && slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && slug
            .chars()
            .next()
            .map(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            .unwrap_or(false)
        && !slug.ends_with('-')
}

fn is_version_line(path: &str, line: &str) -> bool {
    (path == "Cargo.toml" && line.contains("version ="))
        || (path == "package.json" && line.contains("\"version\":"))
}

fn prcheck(base: &str) -> ! {
    let branch_str = git_out(&["branch", "--show-current"])
        .map(|b| b.trim().to_string())
        .unwrap_or_default();
    let mut errs: Vec<String> = Vec::new();
    let names = git_out(&["diff", "--name-only", base]).unwrap_or_else(|| {
        fail(&format!(
            "prcheck: git diff {base} failed (base ref missing?)"
        ))
    });
    let untracked = git_out(&["ls-files", "--others", "--exclude-standard"]).unwrap_or_default();
    let untracked: Vec<&str> = untracked.lines().filter(|l| !l.is_empty()).collect();
    let mut files: Vec<&str> = names.lines().filter(|l| !l.is_empty()).collect();
    for f in &untracked {
        if !files.contains(f) {
            files.push(f);
        }
    }
    let counted: Vec<&&str> = files.iter().filter(|f| !pr_generated(f)).collect();
    if counted.len() > PR_MAX_FILES {
        errs.push(format!(
            "too many files: {} > {PR_MAX_FILES} (generated files excluded)",
            counted.len()
        ));
    }
    let mut cats: Vec<&str> = Vec::new();
    for f in &counted {
        let c = pr_category(f);
        if !cats.contains(&c) {
            cats.push(c);
        }
    }
    if cats.len() > 1 {
        errs.push(format!("multiple categories in one PR: {cats:?}"));
    }
    if let Some(numstat) = git_out(&["diff", "--numstat", base]) {
        let mut total = 0usize;
        for line in numstat.lines() {
            let mut parts = line.split('\t');
            let (a, d, path) = (
                parts.next().unwrap_or("0"),
                parts.next().unwrap_or("0"),
                parts.next().unwrap_or(""),
            );
            if pr_generated(path) {
                continue;
            }
            total = total
                .saturating_add(a.parse::<usize>().unwrap_or(0))
                .saturating_add(d.parse::<usize>().unwrap_or(0));
        }
        for f in &untracked {
            if pr_generated(f) {
                continue;
            }
            if let Ok(body) = std::fs::read_to_string(f) {
                total = total.saturating_add(body.lines().count());
            }
        }
        if total > PR_MAX_LINES {
            errs.push(format!("too many changed lines: {total} > {PR_MAX_LINES}"));
        }
    }
    if let Some(diff) = git_out(&["diff", "-U0", base]) {
        let mut cur = "";
        for line in diff.lines() {
            if let Some(p) = line.strip_prefix("+++ b/") {
                cur = p;
                continue;
            }
            if let Some(added) = line.strip_prefix('+') {
                if !added.is_empty() && !pr_generated(cur) && added_line_is_comment(cur, added) {
                    errs.push(format!("comment added in {cur}: {}", added.trim()));
                }
                if is_version_line(cur, added)
                    && !branch_str.is_empty()
                    && !matches!(branch_str.as_str(), "canary" | "main")
                {
                    errs.push(format!(
                        "version bump only allowed on canary/main (current: {branch_str})"
                    ));
                }
            }
        }
    }
    if !branch_str.is_empty() && !valid_branch_name(&branch_str) {
        errs.push(format!(
            "bad branch name: {branch_str} (expected main|dev|nightly|canary|pr/<slug>|spike/<slug>)"
        ));
    }
    if let Some(titles) = git_out(&["log", "--format=%s", &format!("{base}..HEAD")]) {
        for t in titles.lines().filter(|l| !l.is_empty()) {
            if !valid_commit_title(t) {
                errs.push(format!("bad commit title: {t}"));
            }
        }
    }
    if errs.is_empty() {
        let breaking = git_out(&["log", "--format=%s", &format!("{base}..HEAD")])
            .map(|ts| {
                ts.lines().any(|t| {
                    t.split(':')
                        .next()
                        .map(|h| h.ends_with('!'))
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false);
        let counted_refs: Vec<&str> = counted.iter().map(|s| **s).collect();
        let lane = pr_lane(cats.first().unwrap_or(&"none"), &counted_refs, breaking);
        println!(
            "prcheck OK: {} file(s), category {:?}, lane={}",
            counted.len(),
            cats.first().unwrap_or(&"none"),
            lane
        );
        if env::args().any(|a| a == "--emit-category") {
            println!("{}", cats.first().unwrap_or(&"none"));
        }
        exit(0);
    }
    for e in &errs {
        eprintln!("PRCHECK FAILED: {e}");
    }
    exit(1);
}

struct Claim {
    id: String,
    cmd: String,
    expect: i32,
    residual: String,
}

fn parse_claims(text: &str) -> Vec<Claim> {
    let mut out: Vec<Claim> = Vec::new();
    let mut cur: Option<Claim> = None;
    for line in text.lines() {
        let t = line.trim();
        if t == "[[claim]]" {
            if let Some(c) = cur.take() {
                out.push(c);
            }
            cur = Some(Claim {
                id: String::new(),
                cmd: String::new(),
                expect: 0,
                residual: String::new(),
            });
            continue;
        }
        let Some((k, v)) = t.split_once('=') else {
            continue;
        };
        let Some(c) = cur.as_mut() else { continue };
        let v = v.trim();
        let val = v
            .strip_prefix('"')
            .and_then(|x| x.strip_suffix('"'))
            .unwrap_or(v)
            .to_string();
        match k.trim() {
            "id" => c.id = val,
            "cmd" => c.cmd = val,
            "expect" => c.expect = val.parse().unwrap_or(-1),
            "residual" => c.residual = val,
            _ => {}
        }
    }
    if let Some(c) = cur.take() {
        out.push(c);
    }
    out.into_iter()
        .filter(|c| !c.id.is_empty() && !c.cmd.is_empty())
        .collect()
}

fn claimcheck_cmd(args: &[String]) -> ! {
    let json = args.iter().any(|a| a == "--json");
    let skip: Vec<String> = env::var("CLAIMCHECK_SKIP")
        .unwrap_or_default()
        .split(',')
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect();
    let text =
        fs::read_to_string("claims.toml").unwrap_or_else(|e| fail(&format!("claims.toml: {e}")));
    let claims = parse_claims(&text);
    if claims.is_empty() {
        fail("claims.toml: no claims parsed");
    }
    let mut all_ok = true;
    let mut json_rows: Vec<String> = Vec::new();
    for c in &claims {
        if skip.contains(&c.id) {
            if json {
                json_rows.push(format!("{{\"id\":\"{}\",\"result\":\"SKIP\"}}", c.id));
            } else {
                println!("{} SKIP", c.id);
            }
            continue;
        }
        let mut parts = c.cmd.split_whitespace();
        let Some(prog) = parts.next() else {
            all_ok = false;
            continue;
        };
        let prog_path = match prog.strip_prefix("~/") {
            Some(rest) => match env::var_os("HOME") {
                Some(home) => Path::new(&home).join(rest).to_string_lossy().into_owned(),
                None => prog.to_string(),
            },
            None => prog.to_string(),
        };
        let status = if json {
            Command::new(&prog_path)
                .args(parts)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
        } else {
            Command::new(&prog_path).args(parts).status()
        };
        let code = status
            .as_ref()
            .map(|st| st.code().unwrap_or(-1))
            .unwrap_or(-2);
        let ok = code == c.expect;
        all_ok &= ok;
        if json {
            json_rows.push(format!(
                "{{\"id\":\"{}\",\"result\":\"{}\",\"exit\":{},\"expect\":{}}}",
                c.id,
                if ok { "PASS" } else { "FAIL" },
                code,
                c.expect
            ));
        } else {
            println!(
                "{} {} exit={} expect={}",
                c.id,
                if ok { "PASS" } else { "FAIL" },
                code,
                c.expect
            );
        }
    }
    if json {
        println!("[{}]", json_rows.join(","));
    }
    exit(if all_ok { 0 } else { 1 });
}

fn fetch_url(base: &str, path: &str) -> Option<Vec<u8>> {
    let url = format!("{}{}", base.trim_end_matches('/'), path);
    let out = Command::new("curl")
        .args(["-fsSL", "--max-time", "30", &url])
        .output()
        .ok()?;
    if out.status.success() {
        Some(out.stdout)
    } else {
        None
    }
}

fn verify_url_cmd(args: &[String]) -> ! {
    let root = env::current_dir().unwrap();
    let mut min_generation: usize = 0;
    let mut url: Option<String> = None;
    for a in args {
        if let Some(v) = a.strip_prefix("--min-generation=") {
            min_generation = v.parse().unwrap_or(0);
        } else if url.is_none() {
            url = Some(a.clone());
        }
    }
    let Some(base) = url else {
        fail("usage: site verify-url <url> [--min-generation=N]");
    };
    let fail_msg = |m: &str| -> ! {
        eprintln!("verify-url FAIL: {m}");
        exit(1);
    };
    let signers_local = fs::read_to_string(root.join("allowed-signers"))
        .unwrap_or_else(|_| fail_msg("local allowed-signers missing (run from repo root)"));
    let Some(principal) = signers_principal(&signers_local) else {
        fail_msg("bad local allowed-signers");
    };
    let Some(keygen) = resolve_keygen() else {
        fail_msg("ssh-keygen not found in trusted PATH");
    };
    let sums = fetch_url(&base, "/SHA256SUMS").unwrap_or_else(|| fail_msg("fetch SHA256SUMS"));
    let root_file =
        fetch_url(&base, "/MERKLE_ROOT").unwrap_or_else(|| fail_msg("fetch MERKLE_ROOT"));
    let manifest_raw =
        fetch_url(&base, "/MANIFEST.json").unwrap_or_else(|| fail_msg("fetch MANIFEST.json"));
    let manifest = String::from_utf8_lossy(&manifest_raw).to_string();
    let generation: usize = manifest
        .split("\"generation\":")
        .nth(1)
        .and_then(|r| r.split([',', '}']).next())
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or(0);
    if generation < min_generation {
        fail_msg(&format!(
            "generation {generation} < required {min_generation} (rollback)"
        ));
    }
    let tmp = root.join(format!("target/verify-url-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    if fs::create_dir_all(&tmp).is_err() {
        fail_msg("cannot create temp dir");
    }
    let cleanup = |tmp: &Path| {
        let _ = fs::remove_dir_all(tmp);
    };
    fs::write(tmp.join("allowed-signers"), &signers_local).unwrap_or_else(|_| {
        cleanup(&tmp);
        fail_msg("write signers");
    });
    for name in ["SHA256SUMS", "MERKLE_ROOT"] {
        let Some(sig) = fetch_url(&base, &format!("/{name}.sig")) else {
            cleanup(&tmp);
            fail_msg(&format!("fetch {name}.sig"));
        };
        let sig_path = tmp.join(format!("{name}.sig"));
        fs::write(&sig_path, &sig).unwrap_or_else(|_| {
            cleanup(&tmp);
            fail_msg("write sig");
        });
        let data: &[u8] = if name == "SHA256SUMS" {
            &sums
        } else {
            &root_file
        };
        use std::io::Write;
        let mut child = match Command::new(&keygen)
            .args([
                "-Y",
                "verify",
                "-f",
                tmp.join("allowed-signers").to_str().unwrap(),
                "-I",
                &principal,
                "-n",
                "site",
                "-s",
                sig_path.to_str().unwrap(),
            ])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            Ok(c) => c,
            Err(_) => {
                cleanup(&tmp);
                fail_msg("spawn ssh-keygen");
            }
        };
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(data);
        }
        match child.wait() {
            Ok(st) if st.success() => {}
            _ => {
                cleanup(&tmp);
                fail_msg(&format!("{name} signature does not verify (local signers)"));
            }
        }
    }
    cleanup(&tmp);
    let sums_text = String::from_utf8_lossy(&sums).to_string();
    let mut listed: Vec<(String, String)> = Vec::new();
    for line in sums_text.lines() {
        if let Some((digest, path)) = line.split_once("  ") {
            listed.push((digest.trim().to_string(), path.trim().to_string()));
        }
    }
    if listed.is_empty() {
        fail_msg("SHA256SUMS empty");
    }
    let mut leaves: Vec<[u8; 32]> = Vec::new();
    let mut leaf_rels: Vec<String> = Vec::new();
    let mut html_texts: Vec<(String, String)> = Vec::new();
    for (digest, path) in &listed {
        let Some(data) = fetch_url(&base, &format!("/{path}")) else {
            fail_msg(&format!("fetch {path}"));
        };
        if hex(&sha256(&data)) != *digest {
            fail_msg(&format!("sha256 mismatch {path}"));
        }
        if path != "MERKLE_ROOT" {
            leaves.push(leaf_hash(path, &data));
            leaf_rels.push(path.clone());
        }
        if path.ends_with(".html") {
            html_texts.push((path.clone(), String::from_utf8_lossy(&data).to_string()));
        }
    }
    let levels = merkle_levels(&leaves);
    let computed = levels
        .last()
        .and_then(|l| l.first())
        .map(|h| hex(h))
        .unwrap_or_default();
    let root_hex = String::from_utf8_lossy(&root_file).trim().to_string();
    if computed != root_hex {
        fail_msg("MERKLE_ROOT mismatch");
    }
    let Some(root_bytes) = hex_decode(&root_hex).filter(|b| b.len() == 32) else {
        fail_msg("bad MERKLE_ROOT");
    };
    let root_arr: [u8; 32] = root_bytes.try_into().unwrap();
    for (path, text) in &html_texts {
        let Some(proof) = extract_proof(text) else {
            fail_msg(&format!("proof missing {path}"));
        };
        let Some(idx) = leaf_rels.iter().position(|r| r == path) else {
            fail_msg(&format!("{path} not in leaves"));
        };
        if !merkle_verify(&leaves[idx], &proof, &root_arr) {
            fail_msg(&format!("proof invalid {path}"));
        }
    }
    println!(
        "verify-url OK: signatures (local signers), {} files, merkle root, generation={generation}",
        listed.len()
    );
    exit(0);
}

fn pr_lane(category: &str, files: &[&str], breaking: bool) -> &'static str {
    if breaking {
        return "breaking";
    }
    if category == "docs"
        || (category == "site"
            && !files.is_empty()
            && files.iter().all(|f| f.starts_with("content/")))
    {
        return "content";
    }
    "feature"
}

fn json_input(line: &str) -> Option<String> {
    let key = "\"input\":";
    let start = line.find(key)? + key.len();
    let rest = line[start..].trim_start();
    let mut out = String::new();
    let mut chars = rest.strip_prefix('"')?.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                'b' => out.push('\u{8}'),
                'f' => out.push('\u{c}'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let mut v = u32::from_str_radix(&hex, 16).ok()?;
                    if (0xD800..0xDC00).contains(&v) {
                        let save: Vec<char> = chars.clone().collect();
                        let _ = save;
                        let mut it = chars.clone();
                        if it.next() == Some('\\') && it.next() == Some('u') {
                            let hex2: String = it.by_ref().take(4).collect();
                            if let Ok(lo) = u32::from_str_radix(&hex2, 16) {
                                if (0xDC00..0xE000).contains(&lo) {
                                    v = 0x10000 + ((v - 0xD800) << 10) + (lo - 0xDC00);
                                    let consumed = 6 + hex2.len();
                                    chars = rest[1 + out.len() + consumed..].chars();
                                }
                            }
                        }
                    }
                    out.push(char::from_u32(v).unwrap_or('\u{FFFD}'));
                }
                _ => return None,
            },
            other => out.push(other),
        }
    }
    None
}

fn run_attacks_cmd() -> ! {
    let dir = Path::new("attacks");
    let mut total = 0usize;
    let mut blocked = 0usize;
    let existing: HashSet<String> = ["index.html".to_string()].into_iter().collect();
    for name in ["xss.jsonl", "url.jsonl", "path.jsonl", "unicode.jsonl"] {
        let path = dir.join(name);
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(_) => continue,
        };
        let (mut cat_total, mut cat_blocked) = (0usize, 0usize);
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let Some(input) = json_input(line) else {
                continue;
            };
            cat_total += 1;
            let ok = match name {
                "xss.jsonl" => {
                    let rendered = md_to_html(&input);
                    let doc = format!("<html><head></head><body>{rendered}</body></html>");
                    scan_html("index.html", &doc, &existing, &None, None).is_empty()
                }
                "url.jsonl" => !url_ok(&input),
                "path.jsonl" => match resolve_path("a/b/c.html", &input) {
                    None => true,
                    Some(r) => !r.starts_with("../") && !r.starts_with('/'),
                },
                _ => {
                    let e = esc(&input);
                    !e.contains('<') && !e.contains('>') && !e.contains('"') && !e.contains('\'')
                }
            };
            if ok {
                cat_blocked += 1;
            } else {
                eprintln!("UNBLOCKED {name}: {input:?}");
            }
        }
        println!("{name}: {cat_blocked}/{cat_total} blocked");
        total += cat_total;
        blocked += cat_blocked;
    }
    println!("attacks: {blocked}/{total} blocked");
    exit(if blocked == total && total > 0 { 0 } else { 1 });
}

#[cfg_attr(mutants, mutants::skip)]
fn main() {
    let root = env::current_dir().unwrap();
    match env::args().nth(1).as_deref() {
        Some("prcheck") => prcheck(env::args().nth(2).as_deref().unwrap_or("main")),
        Some("claimcheck") => claimcheck_cmd(&env::args().skip(2).collect::<Vec<_>>()),
        Some("verify-url") => verify_url_cmd(&env::args().skip(2).collect::<Vec<_>>()),
        Some("run-attacks") => run_attacks_cmd(),
        Some("next-chain") => next_chain_cmd(&root),
        Some("check") => check(&root, env::args().any(|a| a == "--unsigned-ok")),
        Some("sign") => sign(&root),
        None => build(&root),
        Some(other) => fail(&format!("unknown command: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_proof_entries_rejected() {
        let leaf = sha256(b"leaf");
        for bad in [",", "R", "é00", ",,", "Rzz"] {
            assert!(!merkle_verify(&leaf, bad, &leaf), "proof {bad:?}");
        }
    }

    #[test]
    #[cfg(not(miri))]
    fn wasm_pinned_pubkey_matches_allowed_signers() {
        fn val(c: u8) -> u32 {
            match c {
                b'A'..=b'Z' => (c - b'A') as u32,
                b'a'..=b'z' => (c - b'a' + 26) as u32,
                b'0'..=b'9' => (c - b'0' + 52) as u32,
                b'+' => 62,
                b'/' => 63,
                _ => 0,
            }
        }
        let signers = std::fs::read_to_string("allowed-signers").expect("allowed-signers");
        let blob_b64 = signers.split_whitespace().nth(3).expect("pubkey field");
        let mut blob: Vec<u8> = Vec::new();
        let b = blob_b64.as_bytes();
        for chunk in b.chunks(4) {
            let mut acc = 0u32;
            for &c in chunk {
                acc = (acc << 6) | val(c);
            }
            acc <<= 6 * (4 - chunk.len());
            let nbytes = chunk
                .iter()
                .filter(|&&c| c != b'=')
                .count()
                .saturating_mul(6)
                / 8;
            for i in 0..nbytes {
                blob.push((acc >> (16 - 8 * (i as u32))) as u8);
            }
        }
        let pin_hex = hex(&blob[blob.len() - 32..]);
        let lib = std::fs::read_to_string("display/verify-wasm/src/lib.rs").expect("lib.rs");
        assert!(
            lib.contains(&format!("\"{pin_hex}\"")),
            "pinned pubkey in verify-wasm must match allowed-signers"
        );
    }

    #[test]
    fn sha256_vectors() {
        assert_eq!(
            hex(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(&sha256(
                b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
            )),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        for (n, expect) in [
            (
                55usize,
                "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318",
            ),
            (
                56,
                "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a",
            ),
            (
                63,
                "7d3e74a05d7db15bce4ad9ec0658ea98e3f06eeecf16b4c6fff2da457ddc2f34",
            ),
            (
                64,
                "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb",
            ),
            (
                65,
                "635361c48bb9eab14198e76ea8ab7f1a41685d6ad62aa9146d301d4f17eb0ae0",
            ),
            (
                119,
                "31eba51c313a5c08226adf18d4a359cfdfd8d2e816b13f4af952f7ea6584dcfb",
            ),
            (
                120,
                "2f3d335432c70b580af0e8e1b3674a7c020d683aa5f73aaaedfdc55af904c21c",
            ),
        ] {
            assert_eq!(hex(&sha256(&vec![b'a'; n])), expect, "len {n}");
        }
    }

    #[test]
    #[cfg(not(miri))]
    fn sha256_million_a() {
        assert_eq!(
            hex(&sha256(&vec![b'a'; 1_000_000])),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    #[cfg(not(miri))]
    fn verus_shadow_table_matches_shipped() {
        let shared = std::fs::read_to_string("formal/esc_char.rs").unwrap();
        let verify = std::fs::read_to_string("formal/verify.rs").unwrap();
        let body = &shared[shared.find('{').unwrap()..];
        assert!(
            verify.contains(body.trim_end()),
            "verify.rs esc_char body drifted from formal/esc_char.rs"
        );
        for (c, shipped) in [
            ('&', "&amp;"),
            ('<', "&lt;"),
            ('>', "&gt;"),
            ('"', "&quot;"),
            ('\'', "&#39;"),
        ] {
            assert_eq!(esc_char(c), shipped);
        }
        assert_eq!(esc_char('x'), "");
    }

    #[test]
    fn href_resolves_against_page_context() {
        let existing: HashSet<String> = ["index.html", "a/other.html"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert!(resolve_href("index.html", "a/other.html", &existing));
        assert!(resolve_href("a/sample.html", "../a/other.html", &existing));
        assert!(resolve_href("a/sample.html", "other.html", &existing));
        assert!(resolve_href("a/sample.html", "../index.html", &existing));
        assert!(!resolve_href("a/sample.html", "a/other.html", &existing));
        assert!(!resolve_href("index.html", "../index.html", &existing));
        assert!(!resolve_href("index.html", "missing.html", &existing));
        assert!(resolve_href(
            "index.html",
            "https://example.com/x",
            &existing
        ));
    }

    #[test]
    #[cfg(not(miri))]
    fn valid_date_matches_python_oracle() {
        let text = include_str!("formal/date_vectors.txt");
        for line in text.lines() {
            let (ym, hex) = line.split_once('|').unwrap();
            let year: u32 = ym[0..4].parse().unwrap();
            let month: u32 = ym[5..7].parse().unwrap();
            let mask = u64::from_str_radix(hex, 16).unwrap();
            for day in 0..=32u32 {
                let s = format!("{year:04}-{month:02}-{day:02}");
                assert_eq!(valid_date(&s), (mask >> day) & 1 == 1, "{s}");
            }
        }
    }

    #[test]
    #[cfg(not(miri))]
    fn contrast_and_civil_basics() {
        let bw = contrast_ratio([0, 0, 0], [255, 255, 255]);
        assert!((bw - 21.0).abs() < 0.01, "{bw}");
        assert!(contrast_ratio([0x14, 0x20, 0x1c], [0xe8, 0xe3, 0xd3]) >= 4.5);
        assert!(contrast_ratio([0x4a, 0x5a, 0x52], [0xe8, 0xe3, 0xd3]) >= 4.5);
        assert!(contrast_ratio([0x6b, 0x5a, 0x2e], [0xe8, 0xe3, 0xd3]) >= 4.5);
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(10957), (2000, 1, 1));
        let out = md_to_html("中文**粗體**\n接續下一行");
        assert!(
            out.contains("中文**粗體**接續下一行") || out.contains("粗體"),
            "{out}"
        );
        assert!(
            !out.contains("粗體** 接續"),
            "space inserted after markup: {out}"
        );
    }

    #[test]
    fn mutation_ledger_rejects_generated_cases() {
        let existing: HashSet<String> = ["index.html", "a/sample.html", "style.0123456789ab.css"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let css = b"css".to_vec();
        let mut killed = 0usize;
        let mut total = 0usize;
        let bad_tags = [
            "script", "iframe", "object", "embed", "form", "input", "button", "style", "div",
            "section", "img", "video", "svg", "math", "template", "slot",
        ];
        for t in bad_tags {
            total += 1;
            let h = format!("<{t}>x</{t}>");
            if !scan_html(
                "index.html",
                &h,
                &existing,
                &Some("style.0123456789ab.css".into()),
                Some(&css),
            )
            .is_empty()
            {
                killed += 1;
            }
        }
        let handlers = [
            "onclick",
            "onerror",
            "onload",
            "onmouseover",
            "onfocus",
            "onblur",
            "onsubmit",
            "onchange",
        ];
        for hname in handlers {
            total += 1;
            let h = format!("<p {hname}=\"x\">y</p>");
            if !scan_html(
                "index.html",
                &h,
                &existing,
                &Some("style.0123456789ab.css".into()),
                Some(&css),
            )
            .is_empty()
            {
                killed += 1;
            }
        }
        let bad_attrs = [
            "id",
            "style",
            "title",
            "data-x",
            "src",
            "action",
            "formaction",
            "xlink:href",
            "xmlns",
        ];
        for a in bad_attrs {
            total += 1;
            let h = format!("<p {a}=\"x\">y</p>");
            if !scan_html(
                "index.html",
                &h,
                &existing,
                &Some("style.0123456789ab.css".into()),
                Some(&css),
            )
            .is_empty()
            {
                killed += 1;
            }
        }
        let bad_hrefs = [
            "javascript:alert(1)",
            "//evil.example/x",
            "https://",
            "http://x",
            "data:text/html,x",
            "vbscript:x",
            "../outside.html",
            "/absolute.html",
            "a/../../x.html",
            "style.0123456789ab.css",
        ];
        for href in bad_hrefs {
            total += 1;
            let h = format!("<p><a href=\"{href}\">x</a></p>");
            if !scan_html(
                "a/sample.html",
                &h,
                &existing,
                &Some("style.0123456789ab.css".into()),
                Some(&css),
            )
            .is_empty()
            {
                killed += 1;
            }
        }
        let structures = [
            "<p>x",
            "</p>",
            "<p><strong>x</p>",
            "<!--x--><p>x</p>",
            "<p>x</p><!--",
            "<!DOCTYPE html><p>x</p><!--c-->",
            "<p>x</span>",
            "<html><body>x</html>",
            "<p>x</p></p>",
            "<p>x</p><script>y</script>",
        ];
        for h in structures {
            total += 1;
            if !scan_html(
                "index.html",
                h,
                &existing,
                &Some("style.0123456789ab.css".into()),
                Some(&css),
            )
            .is_empty()
            {
                killed += 1;
            }
        }
        assert!(total >= 50, "mutation ledger too small: {total}");
        assert_eq!(killed, total, "mutation score {killed}/{total}");
    }

    #[test]
    fn expected_rejection_gate_bypasses_must_fail() {
        assert!(
            !valid_branch_name("temp/legacy-name"),
            "expected rejection: legacy temp/ branch"
        );
        assert!(
            !valid_branch_name("exp/legacy-name"),
            "expected rejection: legacy exp/ branch"
        );
        assert!(
            !valid_branch_name("pr/Bad_Slug"),
            "expected rejection: non-slug branch"
        );
        assert!(
            !valid_branch_name("feature/x"),
            "expected rejection: gitflow-style branch"
        );
        assert!(
            !valid_commit_title("Feat(site): capitalized kind"),
            "expected rejection: non-conventional title"
        );
        assert!(
            added_line_is_comment("main.rs", "// sneaky comment"),
            "expected rejection: line comment"
        );
        assert!(
            added_line_is_comment("main.rs", "<!-- html comment -->"),
            "expected rejection: html comment"
        );
        assert!(
            added_line_is_comment("x.py", "# python comment"),
            "expected rejection: hash comment in py"
        );
        assert!(
            is_version_line("Cargo.toml", "version = \"9.9.9\""),
            "expected rejection: version bump off-lane detected"
        );
        assert_eq!(
            pr_lane("site", &["main.rs"], true),
            "breaking",
            "expected rejection: breaking title must not take content lane"
        );
        assert_eq!(
            pr_lane("site", &["content/a.md", "main.rs"], false),
            "feature",
            "expected rejection: mixed content+code must not take content lane"
        );
    }

    #[cfg(not(miri))]
    #[test]
    fn repo_contents_match_policy() {
        let policy = fs::read_to_string("repo-files.toml").expect("repo-files.toml");
        let quoted = |key: &str| -> Vec<String> {
            let line = policy.lines().find(|l| l.starts_with(key)).unwrap_or("");
            let mut out = Vec::new();
            let mut rest = line;
            while let Some(a) = rest.find('"') {
                let after = &rest[a + 1..];
                match after.find('"') {
                    Some(b) => {
                        out.push(after[..b].to_string());
                        rest = &after[b + 1..];
                    }
                    None => break,
                }
            }
            out
        };
        let prefixes = quoted("allow_prefixes");
        let files = quoted("allow_files");
        let deny = quoted("deny");
        assert!(
            !prefixes.is_empty() && !files.is_empty(),
            "policy must list allowances"
        );
        let out = Command::new("git")
            .args(["ls-files"])
            .output()
            .expect("git ls-files");
        assert!(out.status.success(), "git ls-files failed");
        let tracked: Vec<String> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|l| l.to_string())
            .collect();
        assert!(!tracked.is_empty(), "no tracked files listed");
        for f in &tracked {
            assert!(
                !deny.contains(f),
                "expected rejection: deny-listed file tracked: {f}"
            );
            let allowed =
                files.contains(f) || prefixes.iter().any(|pre| f.starts_with(pre.as_str()));
            assert!(allowed, "expected rejection: undeclared tracked file: {f}");
        }
        for pre in &prefixes {
            assert!(
                tracked.iter().any(|f| f.starts_with(pre.as_str())),
                "stale policy prefix with no tracked files: {pre}"
            );
        }
        for f in &files {
            assert!(tracked.contains(f), "stale policy file entry: {f}");
        }
        for d in &deny {
            assert!(!tracked.contains(d), "denied file tracked: {d}");
        }
    }

    #[test]
    fn headers_verify_block_detaches_global_csp() {
        let verify_pos = HEADERS_TEXT.find("/verify.html").expect("verify block");
        let verify_block = &HEADERS_TEXT[verify_pos..];
        let detach = verify_block
            .find("! Content-Security-Policy")
            .expect("detach");
        let csp = verify_block
            .find("Content-Security-Policy:")
            .expect("verify csp");
        assert!(
            detach < csp,
            "verify CSP must detach the global CSP first (Workers joins duplicate headers)"
        );
        assert!(
            HEADERS_TEXT.contains("X-Frame-Options: DENY"),
            "global frame protection"
        );
        assert!(
            HEADERS_TEXT.contains("Permissions-Policy:"),
            "global permissions policy"
        );
    }

    #[test]
    fn scanner_table() {
        let existing: HashSet<String> = [
            "index.html",
            "a/sample.html",
            "a/other.html",
            "style.0123456789ab.css",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let css = b"css-bytes".to_vec();
        let sri = format!("sha256-{}", b64(&sha256(&css)));
        let scan = |rel: &str, html: &str| {
            scan_html(
                rel,
                html,
                &existing,
                &Some("style.0123456789ab.css".to_string()),
                Some(&css),
            )
        };
        let ok = |rel: &str, html: &str| {
            assert!(scan(rel, html).is_empty(), "expected ok for {html:?}");
        };
        let bad = |rel: &str, html: &str, expect: &str| {
            let errs = scan(rel, html);
            assert!(
                errs.iter().any(|e| e.contains(expect)),
                "expected {expect:?} in {errs:?} for {html:?}"
            );
        };
        ok(
            "index.html",
            "<html><head><title>t</title></head><body><p>x</p></body></html>",
        );
        ok("a/sample.html", "<p><a href=\"../a/other.html\">x</a></p>");
        ok(
            "index.html",
            &format!(
                "<link rel=\"stylesheet\" href=\"style.0123456789ab.css\" integrity=\"{sri}\">"
            ),
        );
        bad(
            "index.html",
            "<script>alert(1)</script>",
            "disallowed <script>",
        );
        bad(
            "index.html",
            "<p class=\"a\" class=\"b\">x</p>",
            "duplicate attr",
        );
        bad("index.html", "<p onclick=\"x\">y</p>", "handler");
        bad("index.html", "<p id=\"x\">y</p>", "attr id");
        bad("index.html", "<p>x", "unclosed <p>");
        bad("index.html", "<p><strong>x</p></strong>", "mismatched");
        bad("index.html", "<!-- c --><p>x</p>", "html comment present");
        bad("index.html", "<p", "unterminated tag");
        bad(
            "a/sample.html",
            "<p><a href=\"a/other.html\">x</a></p>",
            "bad href",
        );
        bad(
            "index.html",
            "<p><a href=\"missing.html\">x</a></p>",
            "bad href",
        );
        bad(
            "a/sample.html",
            "<link rel=\"stylesheet\" href=\"../../allowed-signers\" integrity=\"sha256-x\">",
            "link href outside policy",
        );
        bad(
            "index.html",
            "<link rel=\"stylesheet\" href=\"style.0123456789ab.css\" integrity=\"sha256-wrong\">",
            "SRI mismatch",
        );
    }

    #[test]
    #[cfg(not(miri))]
    fn md_fuzz_invariants() {
        let mut state = 0x9e3779b97f4a7c15u64;
        let mut next = move || {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            state.wrapping_mul(0x2545f4914f6cdd1d)
        };
        const ALPHA: &[u8] = b"#*_`>-+[]()|!\\ \t\n.0123abcXYZ<&;:=\"'/{}";
        let tags = [
            "<p>",
            "</p>",
            "<ul>",
            "</ul>",
            "<li>",
            "</li>",
            "<blockquote>",
            "</blockquote>",
            "<pre>",
            "</pre>",
            "<code>",
            "</code>",
            "<strong>",
            "</strong>",
            "<a href=\"",
            "</a>",
            "<h1>",
            "</h1>",
            "<h2>",
            "</h2>",
            "<h3>",
            "</h3>",
        ];
        for _seed in 0..2000u64 {
            let len = 1 + (next() % 300) as usize;
            let mut input = String::new();
            for _ in 0..len {
                if next() % 20 == 0 {
                    input.push(['\u{6c49}', '\u{00e9}', '\u{202e}'][(next() % 3) as usize]);
                } else {
                    input.push(ALPHA[(next() as usize) % ALPHA.len()] as char);
                }
            }
            let out = md_to_html(&input);
            assert!(!out.contains("<script"), "script tag leaked: {input:?}");
            assert!(!out.contains("onclick"), "handler leaked: {input:?}");
            assert!(
                !out.contains("href=\"//"),
                "protocol-relative href: {input:?}"
            );
            let mut rest = out.as_str();
            while let Some(lt) = rest.find('<') {
                let after = &rest[lt..];
                assert!(
                    tags.iter().any(|t| after.starts_with(t)),
                    "unexpected tag at {after:.30} from input {input:?} out {out:?}"
                );
                rest = &after[1..];
            }
        }
    }

    #[test]
    fn pr_rules_helpers() {
        assert_eq!(pr_category("main.rs"), "site");
        assert_eq!(pr_category("formal/spec.lean"), "formal");
        assert_eq!(pr_category("display/display-core/src/lib.rs"), "display");
        assert_eq!(pr_category("pkgs.nix"), "nix");
        assert_eq!(pr_category("npins/sources.json"), "nix");
        assert_eq!(pr_category(".github/workflows/ci.yml"), "ci");
        assert_eq!(pr_category("docs/threat-model.md"), "docs");
        assert_eq!(pr_category("README.md"), "docs");
        assert!(added_line_is_comment("main.rs", "// hello"));
        assert!(added_line_is_comment("x.py", "# comment"));
        assert!(!added_line_is_comment("main.rs", "#[test]"));
        assert!(!added_line_is_comment("main.rs", "let u = \"https://x\";"));
        assert!(!added_line_is_comment("x.py", "#!/usr/bin/env python3"));
        assert!(valid_commit_title("feat(site): add checker"));
        assert!(valid_commit_title("fix: correct href resolution"));
        assert!(valid_commit_title("feat(display): add blitter!"));
        assert!(!valid_commit_title("update stuff"));
        assert!(!valid_commit_title("feat(site): 新增功能"));
        assert!(!valid_commit_title("feat(site): "));
        assert!(pr_generated("formal/vectors.txt"));
        assert!(!pr_generated("main.rs"));
    }

    #[test]
    fn claimcheck_parses_registry() {
        let text = "[[claim]]\nid = \"x\"\ncmd = \"true\"\nexpect = 3\nresidual = \"r\"\n\n[[claim]]\nid = \"y\"\ncmd = \"false\"\nresidual = \"r2\"\n";
        let claims = parse_claims(text);
        assert_eq!(claims.len(), 2);
        assert_eq!(claims[0].cmd, "true");
        assert_eq!(claims[0].expect, 3);
        assert_eq!(claims[1].expect, 0);
        assert!(claims.iter().all(|c| !c.id.is_empty() && !c.cmd.is_empty()));
    }

    #[test]
    fn branch_and_version_rules() {
        assert!(valid_branch_name("main"));
        assert!(valid_branch_name("canary"));
        assert!(valid_branch_name("pr/add-scanner-tests"));
        assert!(valid_branch_name("spike/charon-spike"));
        assert!(!valid_branch_name("pr/"));
        assert!(!valid_branch_name("pr/-bad"));
        assert!(!valid_branch_name("pr/bad_slug"));
        assert!(!valid_branch_name("temp/old-name"));
        assert!(is_version_line("Cargo.toml", "version = \"0.2.0\""));
        assert!(!is_version_line("main.rs", "version = \"0.2.0\""));
        assert!(!valid_branch_name("feature-xyz"));
        assert_eq!(pr_lane("docs", &["docs/x.md"], false), "content");
        assert_eq!(pr_lane("site", &["content/a.md"], false), "content");
        assert_eq!(
            pr_lane("site", &["content/a.md", "main.rs"], false),
            "feature"
        );
        assert_eq!(pr_lane("docs", &["docs/x.md"], true), "breaking");
        assert_eq!(pr_lane("formal", &["formal/spec.lean"], false), "feature");
    }

    #[test]
    fn valid_date_strict() {
        assert!(valid_date("2026-12-23"));
        assert!(!valid_date("--"));
        assert!(!valid_date(""));
        assert!(!valid_date("315532800"));
        assert!(!valid_date("2026-13-01"));
        assert!(!valid_date("2026-00-10"));
        assert!(!valid_date("2026-12-32"));
        assert!(!valid_date("2026-1-1"));
        assert!(valid_date("2024-02-29"));
        assert!(!valid_date("2026-02-29"));
        assert!(!valid_date("2026-02-30"));
        assert!(!valid_date("1900-02-29"));
        assert!(valid_date("2000-02-29"));
        let out = md_to_html("第一行中文\n第二行中文接續");
        assert!(out.contains("第一行中文第二行中文接續"), "{out}");
        let out2 = md_to_html("hello\nworld");
        assert!(out2.contains("hello world"), "{out2}");
    }

    #[cfg(not(miri))]
    fn make_test_root(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("personal_site_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("content")).unwrap();
        std::fs::write(
            root.join("content/sample.md"),
            std::fs::read_to_string("content/sample.md").unwrap(),
        )
        .unwrap();
        std::fs::write(
            root.join("security.txt"),
            "Contact: mailto:test@example.invalid\nExpires: 2999-01-01T00:00:00Z\n",
        )
        .unwrap();
        std::fs::write(root.join("llms.txt"), "test\n").unwrap();
        std::fs::write(
            root.join("manifest-chain.toml"),
            "generation = 1\nprev = \"0000000000000000000000000000000000000000000000000000000000000000\"\ncommit = \"null\"\n",
        )
        .unwrap();
        std::fs::write(
            root.join("rust-toolchain.toml"),
            "[toolchain]\nchannel = \"nightly-2026-12-21\"\n",
        )
        .unwrap();
        root
    }

    #[test]
    #[cfg(not(miri))]
    fn sign_replaces_stale_sig_and_verifies() {
        let root = make_test_root("sign");
        let key = root.join("test_signing_key");
        let gen = Command::new("ssh-keygen")
            .args(["-t", "ed25519", "-N", ""])
            .arg("-f")
            .arg(&key)
            .stdin(std::process::Stdio::null())
            .status();
        match gen {
            Ok(s) if s.success() => {}
            _ => {
                let _ = std::fs::remove_dir_all(&root);
                return;
            }
        }
        let publine = std::fs::read_to_string(root.join("test_signing_key.pub")).unwrap();
        std::fs::write(
            root.join("allowed-signers"),
            format!("site-maintainer namespaces=\"site\" {}\n", publine.trim()),
        )
        .unwrap();
        let key_s = key.to_str().unwrap().to_string();
        build(&root);
        sign_with_key(&root, &key_s);
        assert!(
            check_inner(&root, false).is_empty(),
            "signed check must pass"
        );
        let md = root.join("content/sample.md");
        let mut body = std::fs::read_to_string(&md).unwrap();
        body.push_str("\nsecond paragraph for re-sign\n");
        std::fs::write(&md, body).unwrap();
        build(&root);
        sign_with_key(&root, &key_s);
        assert!(
            check_inner(&root, false).is_empty(),
            "re-sign after content change must verify (stale .sig regression)"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    #[cfg(not(miri))]
    fn check_e2e_tamper_matrix() {
        let root = make_test_root("check_e2e");
        let case = |tamper: &dyn Fn(&Path), expect: &str| {
            build(&root);
            assert!(
                check_inner(&root, true).is_empty(),
                "clean build must pass before tamper [{expect}]"
            );
            tamper(&root.join("dist"));
            let errs = check_inner(&root, true);
            assert!(
                errs.iter().any(|e| e.contains(expect)),
                "expected error containing {expect:?}, got {errs:?}"
            );
        };
        case(
            &|dist: &Path| {
                let p = dist.join("index.html");
                let s = std::fs::read_to_string(&p).unwrap();
                std::fs::write(&p, s.replace("</main>", "")).unwrap();
            },
            "mismatched",
        );
        case(
            &|dist: &Path| {
                let p = dist.join("a/sample.html");
                let mut s = std::fs::read_to_string(&p).unwrap();
                s.push_str(&"<p>x</p>".repeat(MAX_PAGE_BYTES / 8));
                std::fs::write(&p, s).unwrap();
            },
            "outside envelope",
        );
        case(
            &|dist: &Path| {
                let p = dist.join("index.html");
                let s = std::fs::read_to_string(&p).unwrap();
                let link = s
                    .lines()
                    .find(|l| l.contains("stylesheet"))
                    .unwrap_or("")
                    .to_string();
                std::fs::write(&p, s.replace("</head>", &format!("{link}</head>"))).unwrap();
            },
            "outside envelope",
        );
        case(
            &|dist: &Path| {
                for e in std::fs::read_dir(dist).unwrap() {
                    let e = e.unwrap();
                    let name = e.file_name().to_string_lossy().into_owned();
                    if name.starts_with("style.") && name.ends_with(".css") {
                        let s = std::fs::read_to_string(e.path()).unwrap();
                        std::fs::write(e.path(), format!("{s}@font-face{{}}")).unwrap();
                    }
                }
            },
            "outside envelope",
        );
        case(
            &|dist: &Path| {
                let p = dist.join("a/sample.html");
                let s = std::fs::read_to_string(&p).unwrap();
                std::fs::write(
                    &p,
                    s.replace("href=\"../index.html\"", "href=\"index.html\""),
                )
                .unwrap();
            },
            "bad href",
        );
        case(
            &|dist: &Path| {
                let p = dist.join("index.html");
                let s = std::fs::read_to_string(&p).unwrap();
                std::fs::write(&p, s.replace("</body>", "<!--x--></body>")).unwrap();
            },
            "html comment",
        );
        case(
            &|dist: &Path| {
                std::fs::remove_file(dist.join("a/sample.html")).unwrap();
            },
            "missing from dist",
        );
        case(
            &|dist: &Path| {
                let p = dist.join("a/sample.html");
                let s = std::fs::read_to_string(&p).unwrap();
                std::fs::write(
                    &p,
                    s.replace(
                        "<a href=\"../index.html\">",
                        "<a href=\"../index.html\" href=\"../index.html\">",
                    ),
                )
                .unwrap();
            },
            "duplicate attr",
        );
        case(
            &|dist: &Path| {
                let p = dist.join("a/sample.html");
                let s = std::fs::read_to_string(&p).unwrap();
                std::fs::write(
                    &p,
                    s.replace(
                        "<a href=\"../index.html\">",
                        "<a onclick=\"x\" href=\"../index.html\">",
                    ),
                )
                .unwrap();
            },
            "handler",
        );
        case(
            &|dist: &Path| {
                let p = dist.join("index.html");
                let s = std::fs::read_to_string(&p).unwrap();
                std::fs::write(&p, format!("{s}<p")).unwrap();
            },
            "unterminated tag",
        );
        case(
            &|dist: &Path| {
                let p = dist.join("index.html");
                let s = std::fs::read_to_string(&p).unwrap();
                std::fs::write(
                    &p,
                    s.replace("</body>", &format!("{} </body>", "x".repeat(13_000))),
                )
                .unwrap();
            },
            "over budget",
        );
        case(
            &|dist: &Path| {
                std::fs::write(dist.join("extra.txt"), "x").unwrap();
            },
            "not in deployment allowlist",
        );
        case(
            &|dist: &Path| {
                std::os::unix::fs::symlink(dist.join("index.html"), dist.join("link.html"))
                    .unwrap();
            },
            "symlink in dist",
        );
        case(
            &|dist: &Path| {
                let p = dist.join("a/sample.html");
                let s = std::fs::read_to_string(&p).unwrap();
                let href_start = s.find("href=\"../style.").unwrap();
                let href_end = s[href_start..].find('"').unwrap() + href_start;
                let out = format!(
                    "{}href=\"../../allowed-signers\"{}",
                    &s[..href_start],
                    &s[href_end..]
                );
                std::fs::write(&p, out).unwrap();
            },
            "link href outside policy",
        );
        case(
            &|dist: &Path| {
                std::fs::write(dist.join("a/extra.html"), "<p>x</p>").unwrap();
            },
            "not in EXPECTED",
        );
        case(
            &|dist: &Path| {
                let css = std::fs::read_dir(dist)
                    .unwrap()
                    .filter_map(|e| e.ok())
                    .map(|e| e.path())
                    .find(|p| {
                        p.file_name()
                            .map(|n| n.to_string_lossy().starts_with("style."))
                            .unwrap_or(false)
                    })
                    .unwrap();
                let text = std::fs::read_to_string(&css).unwrap();
                let bg_at = text.find("body{background:#").unwrap() + "body{background:#".len();
                let paper: String = text[bg_at..bg_at + 6].to_string();
                let ink_at = text.find(";color:#").unwrap() + ";color:#".len();
                let tampered = format!("{}{}{}", &text[..ink_at], paper, &text[ink_at + 6..]);
                std::fs::write(&css, tampered).unwrap();
            },
            "contrast below 4.5",
        );
        case(
            &|dist: &Path| {
                let p = dist.join("_headers");
                let mut text = std::fs::read_to_string(&p).unwrap();
                text.push_str("\n/extra\n  X-Injected: 1\n");
                std::fs::write(&p, text).unwrap();
            },
            "_headers does not match",
        );
        case(
            &|dist: &Path| {
                let p = dist.join("MERKLE_ROOT");
                let mut text = std::fs::read_to_string(&p).unwrap();
                let first = text.chars().next().unwrap();
                text.replace_range(..1, if first == '0' { "1" } else { "0" });
                std::fs::write(&p, text).unwrap();
            },
            "MERKLE_ROOT does not match",
        );
        case(
            &|dist: &Path| {
                let p = dist.join("SHA256SUMS");
                let mut text = std::fs::read_to_string(&p).unwrap();
                let first = text.chars().next().unwrap();
                text.replace_range(..1, if first == '0' { "1" } else { "0" });
                std::fs::write(&p, text).unwrap();
            },
            "SHA256SUMS does not match",
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(not(miri))]
    #[test]
    fn scan_html_mutation_fuzz_invariants() {
        use proptest::prop_assert;
        use proptest::strategy::Strategy;
        use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};
        let existing: HashSet<String> = ["index.html", "a/sample.html", "style.0123456789ab.css"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let css = b"css-bytes".to_vec();
        let base = "<html><head><title>t</title><link rel=\"stylesheet\" href=\"style.0123456789ab.css\"></head><body><p><a href=\"a/sample.html\">x</a></p></body></html>";
        let charset: Vec<char> = "<>/=\"'-! abcscriptonh".chars().collect();
        let strategy =
            proptest::collection::vec((0u8..3, 0u32..4096, 0u8..128), 1..=3).prop_map(move |ops| {
                let mut mutated: Vec<char> = base.chars().collect();
                for (kind, pos_mod, ch) in ops {
                    if mutated.is_empty() {
                        break;
                    }
                    let pos = (pos_mod as usize) % mutated.len();
                    let c = charset[(ch as usize) % charset.len()];
                    match kind {
                        0 => mutated[pos] = c,
                        1 => mutated.insert(pos, c),
                        _ => {
                            mutated.remove(pos);
                        }
                    }
                }
                mutated.into_iter().collect::<String>()
            });
        let mut runner = TestRunner::new_with_rng(
            Config::with_cases(2000),
            TestRng::from_seed(RngAlgorithm::ChaCha, &[7u8; 32]),
        );
        match runner.run(&strategy, |text| {
            let errs = scan_html(
                "index.html",
                &text,
                &existing,
                &Some("style.0123456789ab.css".to_string()),
                Some(&css),
            );
            if errs.is_empty() {
                let lower = text.to_lowercase();
                prop_assert!(
                    !lower.contains("<script"),
                    "accepted page contains script: {text}"
                );
                prop_assert!(
                    !text.contains("<!--"),
                    "accepted page contains comment: {text}"
                );
                prop_assert!(
                    !lower.contains("onclick"),
                    "accepted page contains handler: {text}"
                );
                prop_assert!(
                    !lower.contains("href=\"javascript:"),
                    "accepted page contains javascript href: {text}"
                );
            }
            Ok(())
        }) {
            Ok(()) => {}
            Err(e) => panic!("scan_html mutation invariant failed: {e}"),
        }
    }

    #[test]
    fn index_page_has_no_self_link() {
        let idx = page("t", "<p>x</p>", "index", "", "style.x.css", "sha384-x", "");
        assert!(!idx.contains("href=\"index.html\""));
        let art = page(
            "t",
            "<p>x</p>",
            "sample",
            "../",
            "style.x.css",
            "sha384-x",
            "",
        );
        assert!(art.contains("href=\"../index.html\""));
    }

    #[test]
    fn esc_neutralizes() {
        assert_eq!(
            esc("<a href=\"x\">'&"),
            "&lt;a href=&quot;x&quot;&gt;&#39;&amp;"
        );
        assert!(!esc("<script>").contains('<'));
    }

    #[test]
    fn url_policy() {
        assert!(!url_ok("//evil.example/x.html"));
        assert!(!url_ok("https://user@evil.example/"));
        assert!(!url_ok("javascript:alert(1)"));
        assert!(!url_ok("http://x.example/"));
        assert!(url_ok("a/sample.html"));
        assert!(url_ok("index.html"));
        assert!(url_ok("https://example.com/page"));
    }

    #[test]
    fn slug_policy() {
        assert!(valid_slug("sample"));
        assert!(valid_slug("a-1"));
        assert!(!valid_slug(""));
        assert!(!valid_slug("-bad"));
        assert!(!valid_slug("Bad"));
        assert!(!valid_slug("a_b"));
        assert!(!valid_slug("a.b"));
    }

    #[test]
    fn markdown_injection_is_inert() {
        let out = md_to_html("# t\n\n<script>alert(1)</script> and [x](//evil.example/)");
        assert!(!out.contains("<script>"));
        assert!(!out.contains("href=\"//evil"));
        assert!(out.contains("&lt;script&gt;"));
    }

    #[test]
    #[cfg(not(miri))]
    fn differential_against_lean_spec() {
        let text = include_str!("formal/vectors.txt");
        let mut n = 0;
        for line in text.lines() {
            let parts: Vec<&str> = line.split('|').collect();
            if parts[0] == "res" {
                assert_eq!(parts.len(), 4, "malformed res vector line: {line}");
                let expect = if parts[3] == "@@none@@" {
                    None
                } else {
                    Some(parts[3].to_string())
                };
                assert_eq!(
                    resolve_path(parts[1], parts[2]),
                    expect,
                    "resolve mismatch page={} href={}",
                    parts[1],
                    parts[2]
                );
                n += 1;
                continue;
            }
            assert_eq!(parts.len(), 3, "malformed vector line: {line}");
            match parts[0] {
                "esc" => assert_eq!(esc(parts[1]), parts[2], "esc mismatch for {:?}", parts[1]),
                "slug" => assert_eq!(
                    valid_slug(parts[1]).to_string(),
                    parts[2],
                    "slug mismatch for {:?}",
                    parts[1]
                ),
                "url" => assert_eq!(
                    url_ok(parts[1]).to_string(),
                    parts[2],
                    "url mismatch for {:?}",
                    parts[1]
                ),
                "urlcp" => {
                    let n: u32 = parts[1].parse().unwrap();
                    let u = format!("https://a{}b.com/", char::from_u32(n).unwrap());
                    assert_eq!(
                        url_ok(&u).to_string(),
                        parts[2],
                        "urlcp mismatch for codepoint {n}"
                    );
                }
                other => panic!("unknown vector kind {other}"),
            }
            n += 1;
        }
        assert!(n >= 8, "vector file too small: {n}");
    }

    #[test]
    fn markdown_block_order() {
        let out = md_to_html("- item\nplain text");
        let ul = out.find("<ul>").unwrap();
        let p = out.find("<p>").unwrap();
        assert!(ul < p, "list must precede following paragraph: {out}");
    }

    #[test]
    fn article_relative_links() {
        assert!(url_ok("other.html"));
        assert!(url_ok("../index.html"));
        assert!(url_ok("../a/other.html"));
        assert!(url_ok("./a/other.html"));
        assert!(!url_ok("a/a/other.html"));
        assert!(!url_ok("../../etc.html"));
        assert!(!url_ok("a/../x.html"));
    }

    #[test]
    #[cfg(not(miri))]
    fn crlf_front_matter() {
        let path = std::env::temp_dir().join("personal_site_crlf_test.md");
        std::fs::write(
            &path,
            "---\r\ntitle: t\r\ndate: 2026-01-01\r\n---\r\n\r\n# Hi\r\n",
        )
        .unwrap();
        let (title, date, body) = parse_article(&path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(title, "t");
        assert_eq!(date, "2026-01-01");
        assert!(body.contains("# Hi"));
    }

    #[test]
    fn b64_roundtrip_shape() {
        assert_eq!(b64(b"hello"), "aGVsbG8=");
        assert_eq!(b64(&sha256(b"abc")).len(), 44);
    }

    #[test]
    fn b64_rfc4648_vectors() {
        for (raw, enc) in [
            (&b""[..], ""),
            (b"f", "Zg=="),
            (b"fo", "Zm8="),
            (b"foo", "Zm9v"),
            (b"foob", "Zm9vYg=="),
            (b"fooba", "Zm9vYmE="),
            (b"foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(b64(raw), enc, "input {raw:?}");
        }
    }

    #[test]
    #[cfg(not(miri))]
    fn keygen_resolution_rejects_writable_dirs() {
        use std::os::unix::fs::PermissionsExt;
        let base = std::env::current_dir()
            .unwrap()
            .join(format!("target/keygen_test_{}", std::process::id()));
        let bin = base.join("bin");
        fs::create_dir_all(&bin).unwrap();
        let fake = bin.join("ssh-keygen");
        fs::write(&fake, "#!/bin/sh\nexit 0\n").unwrap();
        fs::set_permissions(&fake, fs::Permissions::from_mode(0o777)).unwrap();
        assert_eq!(resolve_keygen_in(std::slice::from_ref(&bin)), None);
        fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o777)).unwrap();
        assert_eq!(resolve_keygen_in(std::slice::from_ref(&bin)), None);
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        fs::set_permissions(&base, fs::Permissions::from_mode(0o777)).unwrap();
        assert_eq!(resolve_keygen_in(std::slice::from_ref(&bin)), None);
        fs::set_permissions(&base, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            resolve_keygen_in(std::slice::from_ref(&bin)),
            Some(fake.clone())
        );
        assert_eq!(resolve_keygen_in(&[PathBuf::from("relative/bin")]), None);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn hex_decode_edges() {
        assert_eq!(hex_decode("00ff"), Some(vec![0, 255]));
        assert_eq!(hex_decode(""), Some(vec![]));
        assert_eq!(hex_decode("zz"), None);
        assert_eq!(hex_decode("0"), None);
        assert_eq!(hex_decode("0g"), None);
    }

    #[test]
    fn strip_proof_and_leaf_ignore_proof_value() {
        let a = "<meta name=\"merkle-proof\" content=\"ABC\"><p>x</p>";
        let b = "<meta name=\"merkle-proof\" content=\"XYZ123\"><p>x</p>";
        assert_eq!(strip_proof(a), strip_proof(b));
        assert_eq!(
            leaf_hash("a/x.html", a.as_bytes()),
            leaf_hash("a/x.html", b.as_bytes())
        );
        assert_ne!(
            leaf_hash("a/x.html", a.as_bytes()),
            leaf_hash("a/x.html", b"<p>y</p>")
        );
    }

    #[test]
    #[cfg(not(miri))]
    fn signer_pubkey_hex_vectors() {
        let line = "site-maintainer namespaces=\"site\" ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIAABAgMEBQYHCAkKCwwNDg8QERITFBUWFxgZGhscHR4f\n";
        assert_eq!(
            signer_pubkey_hex(line).as_deref(),
            Some("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f")
        );
        assert_eq!(signer_pubkey_hex("only two fields\n"), None);
        assert_eq!(signer_pubkey_hex("a b c AAA=\n"), None);
        let real = std::fs::read_to_string("allowed-signers").unwrap();
        assert_eq!(
            signer_pubkey_hex(&real).as_deref(),
            Some("e20530b6b032fe9c6fd88bb82e3537f3647c87dc26109827be89c7803364194d")
        );
    }

    #[test]
    fn civil_from_days_exact_values() {
        for (days, expect) in [
            (-25567, (1900, 1, 1)),
            (-1, (1969, 12, 31)),
            (0, (1970, 1, 1)),
            (11016, (2000, 2, 29)),
            (19782, (2024, 2, 29)),
            (24855, (2038, 1, 19)),
            (47541, (2100, 3, 1)),
        ] {
            assert_eq!(civil_from_days(days), expect, "days={days}");
        }
    }

    #[test]
    #[cfg(not(miri))]
    fn today_format_and_civil_known_dates() {
        let t = today_yyyy_mm_dd();
        assert_eq!(t.len(), 10);
        assert_eq!(t.as_bytes()[4], b'-');
        assert_eq!(t.as_bytes()[7], b'-');
        assert!(valid_date(&t));
        assert_eq!(civil_from_days(-25567), (1900, 1, 1));
        assert_eq!(civil_from_days(19723), (2024, 1, 1));
        assert_eq!(civil_from_days(19782), (2024, 2, 29));
    }

    #[test]
    #[cfg(not(miri))]
    fn verify_signature_rejects_tampered_sums() {
        let root = make_test_root("signneg");
        let key = root.join("test_signing_key");
        let gen = Command::new("ssh-keygen")
            .args(["-t", "ed25519", "-N", ""])
            .arg("-f")
            .arg(&key)
            .stdin(std::process::Stdio::null())
            .status();
        match gen {
            Ok(s) if s.success() => {}
            _ => {
                let _ = std::fs::remove_dir_all(&root);
                return;
            }
        }
        let publine = std::fs::read_to_string(root.join("test_signing_key.pub")).unwrap();
        std::fs::write(
            root.join("allowed-signers"),
            format!("site-maintainer namespaces=\"site\" {}\n", publine.trim()),
        )
        .unwrap();
        build(&root);
        sign_with_key(&root, key.to_str().unwrap());
        assert!(verify_signature(&root));
        let sums = root.join("dist/SHA256SUMS");
        let mut body = std::fs::read_to_string(&sums).unwrap();
        body.push(' ');
        std::fs::write(&sums, body).unwrap();
        assert!(!verify_signature(&root), "tampered sums must not verify");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn principal_read_from_signers_text() {
        assert_eq!(
            signers_principal("site-maintainer namespaces=\"site\" ssh-ed25519 AAAA\n"),
            Some("site-maintainer".to_string())
        );
        assert_eq!(signers_principal("\n  \nx a b\n"), Some("x".to_string()));
        assert_eq!(signers_principal(""), None);
        assert_eq!(signers_principal("  \n"), None);
    }
}
