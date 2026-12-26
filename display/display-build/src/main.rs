#![forbid(unsafe_code)]

use display_core::Pixmap;
use fontdue::{Font, FontSettings, Metrics};
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::Path;

const W: usize = 1920;
const PAPER: u8 = 1;

fn rle_encode(data: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < data.len() {
        let end = (i + 127).min(data.len());
        let chunk = &data[i..end];
        if chunk.len() >= 3 && chunk.iter().all(|&v| v == chunk[0]) {
            out.push((127 + chunk.len()) as u8);
            out.push(chunk[0]);
        } else {
            out.push(chunk.len() as u8);
            out.extend_from_slice(chunk);
        }
        i = end;
    }
    out
}

struct GlyphCache<'a> {
    serif: &'a Font,
    mono: &'a Font,
    display: &'a Font,
    cache: HashMap<(u8, char), (Metrics, Vec<u8>)>,
    atlas_bytes: usize,
}

impl<'a> GlyphCache<'a> {
    fn get(&mut self, kind: u8, ch: char, px: f32) -> &(Metrics, Vec<u8>) {
        let key = (kind, ch);
        if !self.cache.contains_key(&key) {
            let font = match kind {
                1 => self.mono,
                2 => self.display,
                _ => self.serif,
            };
            let (mut m, bmp) = font.rasterize(ch, px * 2.0);
            let nw = m.width.div_ceil(2);
            let nh = m.height.div_ceil(2);
            let mut small = vec![0u8; nw * nh];
            for y in 0..nh {
                for x in 0..nw {
                    let mut sum = 0u32;
                    let mut cnt = 0u32;
                    for dy in 0..2 {
                        for dx in 0..2 {
                            let sx = x * 2 + dx;
                            let sy = y * 2 + dy;
                            if sx < m.width && sy < m.height {
                                sum += bmp[sy * m.width + sx] as u32;
                                cnt += 1;
                            }
                        }
                    }
                    small[y * nw + x] = (sum / cnt.max(1)) as u8;
                }
            }
            m.width = nw;
            m.height = nh;
            m.xmin /= 2;
            m.ymin /= 2;
            m.advance_width /= 2.0;
            self.atlas_bytes += small.len();
            self.cache.insert(key, (m, small));
        }
        self.cache.get(&key).unwrap()
    }

    fn advance(&mut self, kind: u8, ch: char, px: f32) -> f32 {
        self.get(kind, ch, px).0.advance_width
    }

    #[allow(clippy::too_many_arguments)]
    fn draw(
        &mut self,
        fb: &mut Pixmap,
        kind: u8,
        s: &str,
        mut x: i32,
        y: i32,
        px: f32,
        track: i32,
    ) -> i32 {
        for ch in s.chars() {
            let (m, bmp) = self.get(kind, ch, px).clone();
            let gx = x + m.xmin;
            let gy = y - m.ymin - m.height as i32;
            fb.blit_masked_levels(
                &bmp,
                m.width.max(1),
                gx,
                gy,
                &[0, 16, 17, 18, 19, 20, 21, 22],
            );
            if kind == 0 {
                fb.blit_masked_levels(
                    &bmp,
                    m.width.max(1),
                    gx + 1,
                    gy,
                    &[0, 16, 17, 18, 19, 20, 21, 22],
                );
            }
            x += m.advance_width.ceil() as i32 + track;
        }
        x
    }

    fn word_width(&mut self, kind: u8, word: &str, px: f32) -> i32 {
        let mut w = 0i32;
        for ch in word.chars() {
            w += self.advance(kind, ch, px).ceil() as i32 + 1;
        }
        w
    }
}

struct BreakAtom {
    text: String,
    width: i32,
    space_before: i32,
}

fn optimal_breaks(atoms: &[BreakAtom], max_w: i32) -> Vec<usize> {
    let n = atoms.len();
    if n == 0 {
        return Vec::new();
    }
    let inf = i64::MAX / 4;
    let mut dp = vec![inf; n + 1];
    let mut prev = vec![usize::MAX; n + 1];
    dp[n] = 0;
    for i in (0..n).rev() {
        let mut seg_w: i64 = 0;
        for j in (i + 1)..=n {
            let atom = &atoms[j - 1];
            seg_w += atom.width as i64
                + if j - 1 > i {
                    atom.space_before as i64
                } else {
                    0
                };
            if seg_w > max_w as i64 && j > i + 1 {
                break;
            }
            let slack = if j == n {
                0
            } else {
                (max_w as i64 - seg_w).max(0)
            };
            let overflow = if seg_w > max_w as i64 {
                (seg_w - max_w as i64) * (seg_w - max_w as i64) * 1024
            } else {
                0
            };
            let cost = slack * slack + overflow + if dp[j] >= inf { inf } else { dp[j] };
            if cost < dp[i] {
                dp[i] = cost;
                prev[i] = j;
            }
            if seg_w >= max_w as i64 {
                break;
            }
        }
    }
    let mut breaks = Vec::new();
    let mut cur = 0usize;
    while cur < n {
        let nxt = if prev[cur] == usize::MAX {
            n
        } else {
            prev[cur]
        };
        breaks.push(nxt);
        cur = nxt;
    }
    breaks
}

fn is_cjk(c: char) -> bool {
    let u = c as u32;
    (0x2e80..=0x9fff).contains(&u)
        || (0xf900..=0xfaff).contains(&u)
        || (0xff00..=0xff60).contains(&u)
}

#[allow(clippy::items_after_test_module)]
#[cfg(test)]
mod tests {
    fn atoms(pairs: &[(i32, i32)]) -> Vec<super::BreakAtom> {
        pairs
            .iter()
            .map(|(w, sp)| super::BreakAtom {
                text: String::new(),
                width: *w,
                space_before: *sp,
            })
            .collect()
    }

    #[test]
    fn optimal_breaks_beats_greedy_first_fit() {
        let atoms = atoms(&[
            (31, 0),
            (31, 10),
            (74, 10),
            (39, 10),
            (11, 10),
            (35, 10),
            (79, 10),
        ]);
        assert_eq!(super::optimal_breaks(&atoms, 100), vec![2, 3, 4, 6, 7]);
    }

    #[test]
    fn optimal_breaks_mixed_space_widths() {
        let atoms = atoms(&[(100, 0), (100, 50), (100, 0)]);
        assert_eq!(super::optimal_breaks(&atoms, 220), vec![1, 3]);
    }

    #[test]
    fn optimal_breaks_single_overflow_atom() {
        let atoms = atoms(&[(2000, 0), (100, 10)]);
        assert_eq!(super::optimal_breaks(&atoms, 1000), vec![1, 2]);
    }

    #[test]
    fn pack_maxrects_no_overlap_within_width() {
        let rects = vec![
            super::Rect { w: 44, h: 33 },
            super::Rect { w: 30, h: 34 },
            super::Rect { w: 12, h: 35 },
            super::Rect { w: 37, h: 21 },
            super::Rect { w: 20, h: 22 },
            super::Rect { w: 24, h: 35 },
        ];
        let (height, placed) = super::pack_maxrects(&rects, 128);
        assert_eq!(placed.len(), rects.len());
        for p in &placed {
            assert!(p.x + p.w <= 128);
            assert!(p.y + p.h <= height);
        }
        for a in 0..placed.len() {
            for b in (a + 1)..placed.len() {
                let (p, q) = (&placed[a], &placed[b]);
                let overlap =
                    p.x < q.x + q.w && q.x < p.x + p.w && p.y < q.y + q.h && q.y < p.y + p.h;
                assert!(!overlap, "rects {a} and {b} overlap");
            }
        }
    }

    #[test]
    fn pack_maxrects_permutation_invariant_height() {
        let rects = vec![
            super::Rect { w: 44, h: 33 },
            super::Rect { w: 30, h: 34 },
            super::Rect { w: 12, h: 35 },
            super::Rect { w: 37, h: 21 },
            super::Rect { w: 20, h: 22 },
            super::Rect { w: 24, h: 35 },
            super::Rect { w: 24, h: 35 },
        ];
        let forward = super::pack_maxrects(&rects, 128);
        let mut reversed = rects.clone();
        reversed.reverse();
        let backward = super::pack_maxrects(&reversed, 128);
        assert_eq!(forward.0, backward.0);
        assert_eq!(forward.1.len(), rects.len());
        assert_eq!(backward.1.len(), rects.len());
    }

    #[test]
    fn pack_maxrects_deterministic() {
        let rects = vec![
            super::Rect { w: 10, h: 10 },
            super::Rect { w: 20, h: 5 },
            super::Rect { w: 5, h: 20 },
        ];
        let a = super::pack_maxrects(&rects, 64);
        let b = super::pack_maxrects(&rects, 64);
        assert_eq!(a, b);
        assert_eq!(a.1.len(), 3);
    }

    #[test]
    fn optimal_breaks_empty() {
        assert!(super::optimal_breaks(&[], 1000).is_empty());
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rect {
    w: u32,
    h: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Placed {
    idx: usize,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

fn pack_maxrects(rects: &[Rect], width: u32) -> (u32, Vec<Placed>) {
    let total_h: u32 = rects.iter().map(|r| r.h).sum();
    let mut free: Vec<(u32, u32, u32, u32)> = vec![(0, 0, width, total_h.max(1))];
    let mut order: Vec<usize> = (0..rects.len()).collect();
    order.sort_by_key(|&i| {
        let r = rects[i];
        std::cmp::Reverse((r.w.max(r.h) * 1000 + r.w.min(r.h), r.w, r.h))
    });
    let mut placed: Vec<Placed> = Vec::new();
    for idx in order {
        let r = rects[idx];
        if r.w == 0 || r.h == 0 || r.w > width {
            continue;
        }
        let mut best: Option<(u32, usize)> = None;
        for (fi, &(_fx, _fy, fw, fh)) in free.iter().enumerate() {
            if r.w <= fw && r.h <= fh {
                let leftover = fw * fh - r.w * r.h;
                if best.is_none_or(|(b, _)| leftover < b) {
                    best = Some((leftover, fi));
                }
            }
        }
        let Some((_, fi)) = best else {
            continue;
        };
        let (fx, fy, _, _) = free[fi];
        placed.push(Placed {
            idx,
            x: fx,
            y: fy,
            w: r.w,
            h: r.h,
        });
        let used = (fx, fy, r.w, r.h);
        let mut next_free: Vec<(u32, u32, u32, u32)> = Vec::new();
        for &(x, y, w, h) in &free {
            if used.0 >= x + w || used.0 + used.2 <= x || used.1 >= y + h || used.1 + used.3 <= y {
                next_free.push((x, y, w, h));
                continue;
            }
            if used.0 > x {
                next_free.push((x, y, used.0 - x, h));
            }
            if used.0 + used.2 < x + w {
                next_free.push((used.0 + used.2, y, x + w - (used.0 + used.2), h));
            }
            if used.1 > y {
                next_free.push((x, y, w, used.1 - y));
            }
            if used.1 + used.3 < y + h {
                next_free.push((x, used.1 + used.3, w, y + h - (used.1 + used.3)));
            }
        }
        let mut pruned: Vec<(u32, u32, u32, u32)> = Vec::new();
        for (i, a) in next_free.iter().enumerate() {
            let contained = next_free.iter().enumerate().any(|(j, b)| {
                i != j
                    && a.0 >= b.0
                    && a.1 >= b.1
                    && a.0 + a.2 <= b.0 + b.2
                    && a.1 + a.3 <= b.1 + b.3
                    && (a != b || j < i)
            });
            if !contained && !pruned.contains(a) {
                pruned.push(*a);
            }
        }
        free = pruned;
    }
    let height = placed.iter().map(|p| p.y + p.h).max().unwrap_or(0);
    placed.sort_by_key(|p| p.idx);
    (height, placed)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let input = args.get(1).map(|s| s.as_str()).unwrap_or("content/fox.txt");
    let out_dir = args.get(2).map(|s| s.as_str()).unwrap_or("out");
    let text = match fs::read_to_string(input) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("refused: cannot read {input}: {e}");
            std::process::exit(2);
        }
    };
    if text.len() > 1_048_576 {
        eprintln!("refused: input {} bytes exceeds 1 MiB limit", text.len());
        std::process::exit(2);
    }
    let assets = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("assets");
    let resolve_font = |env_name: &str, candidates: &[&str]| -> String {
        if let Ok(v) = env::var(env_name) {
            return v;
        }
        for c in candidates {
            if assets.join(c).exists() {
                return assets.join(c).to_string_lossy().into_owned();
            }
            if Path::new(c).exists() {
                return (*c).to_string();
            }
        }
        eprintln!(
            "refused: no font for {env_name}; set {env_name} or provide one of: {}",
            candidates.join(", ")
        );
        std::process::exit(2);
    };
    let serif_path = resolve_font("FONT_SERIF", &["Newsreader.ttf", "EBGaramond.ttf"]);
    let mono_path = resolve_font("FONT_MONO", &["Newsreader.ttf"]);
    let display_path = resolve_font("FONT_DISPLAY", &["Cinzel.ttf", "Newsreader.ttf"]);
    let load_font = |path: &str| match fs::read(path)
        .ok()
        .and_then(|b| Font::from_bytes(b, FontSettings::default()).ok())
    {
        Some(f) => f,
        None => {
            eprintln!("refused: cannot load font {path}");
            std::process::exit(2);
        }
    };
    let serif = load_font(&serif_path);
    let mono = load_font(&mono_path);
    let display = load_font(&display_path);

    let mut unique: HashSet<char> = HashSet::new();
    for c in text.chars() {
        unique.insert(c);
    }

    let line_h = 72i32;
    let margin = 168i32;
    let max_w = W as i32 - margin - 336;

    let mut lines: Vec<String> = Vec::new();
    let mut cache = GlyphCache {
        serif: &serif,
        mono: &mono,
        display: &display,
        cache: HashMap::new(),
        atlas_bytes: 0,
    };
    for para in text.split("\n\n") {
        let para = para.trim();
        if para.is_empty() {
            continue;
        }
        let space_w = cache.advance(0, ' ', 48.0).ceil() as i32;
        let mut break_atoms: Vec<BreakAtom> = Vec::new();
        let mut cur_word = String::new();
        let mut pending_space = false;
        for ch in para.chars() {
            if ch.is_whitespace() {
                if !cur_word.is_empty() {
                    let text = std::mem::take(&mut cur_word);
                    let width = cache.word_width(0, &text, 48.0);
                    break_atoms.push(BreakAtom {
                        text,
                        width,
                        space_before: if pending_space { space_w } else { 0 },
                    });
                }
                pending_space = true;
            } else if is_cjk(ch) {
                if !cur_word.is_empty() {
                    let text = std::mem::take(&mut cur_word);
                    let width = cache.word_width(0, &text, 48.0);
                    break_atoms.push(BreakAtom {
                        text,
                        width,
                        space_before: if pending_space { space_w } else { 0 },
                    });
                    pending_space = false;
                }
                let text = ch.to_string();
                let width = cache.word_width(0, &text, 48.0);
                break_atoms.push(BreakAtom {
                    text,
                    width,
                    space_before: if pending_space { space_w } else { 0 },
                });
                pending_space = false;
            } else {
                cur_word.push(ch);
            }
        }
        if !cur_word.is_empty() {
            let text = std::mem::take(&mut cur_word);
            let width = cache.word_width(0, &text, 48.0);
            break_atoms.push(BreakAtom {
                text,
                width,
                space_before: if pending_space { space_w } else { 0 },
            });
        }
        if break_atoms.is_empty() {
            continue;
        }
        break_atoms[0].space_before = 0;
        let breaks = optimal_breaks(&break_atoms, max_w);
        let mut start = 0usize;
        for end in breaks {
            let mut line = String::new();
            for (k, atom) in break_atoms[start..end].iter().enumerate() {
                if k > 0 && atom.space_before > 0 {
                    line.push(' ');
                }
                line.push_str(&atom.text);
            }
            lines.push(line);
            start = end;
        }
        lines.push(String::new());
    }

    let h = 240 + lines.len() * line_h as usize + 120;
    if h > 20_000 {
        eprintln!("refused: page height {h} exceeds 20000px limit");
        std::process::exit(2);
    }
    let mut fb_data = vec![PAPER; W * h];
    {
        let mut fb = Pixmap::new(W, h, &mut fb_data);
        let mut y = 168i32;
        for line in &lines {
            if !line.is_empty() {
                cache.draw(&mut fb, 0, line, margin, y, 48.0, 1);
            }
            y += line_h;
        }
    }

    let palette: [(u8, u8, u8); 24] = [
        (232, 227, 211),
        (20, 32, 28),
        (35, 64, 52),
        (107, 90, 46),
        (139, 105, 63),
        (90, 70, 40),
        (60, 80, 70),
        (160, 140, 90),
        (30, 90, 70),
        (40, 110, 80),
        (60, 140, 95),
        (90, 170, 115),
        (130, 200, 140),
        (170, 220, 170),
        (200, 240, 200),
        (240, 250, 240),
        (202, 199, 185),
        (171, 171, 159),
        (141, 143, 133),
        (111, 115, 107),
        (81, 87, 81),
        (51, 59, 55),
        (38, 48, 42),
        (28, 38, 33),
    ];
    let mut pal = Vec::new();
    for (r, g, b) in palette {
        pal.extend_from_slice(&[r, g, b]);
    }

    let rle = rle_encode(&fb_data);
    let out = Path::new(out_dir);
    fs::create_dir_all(out).unwrap();
    fs::write(out.join("page.rle"), &rle).unwrap();
    fs::write(out.join("palette.bin"), &pal).unwrap();
    let atlas_rects: Vec<Rect> = cache
        .cache
        .values()
        .map(|(m, _)| Rect {
            w: u32::try_from(m.width).unwrap_or(0),
            h: u32::try_from(m.height).unwrap_or(0),
        })
        .filter(|r| r.w > 0 && r.h > 0)
        .collect();
    let (packed_h, packed) = pack_maxrects(&atlas_rects, 256);
    assert_eq!(
        packed.len(),
        atlas_rects.len(),
        "atlas rects did not all pack"
    );
    let stats = format!(
        "page {}x{} indexed={} rle={} unique_chars={} atlas_bytes={} packed_h={} lines={}\n",
        W,
        h,
        fb_data.len(),
        rle.len(),
        unique.len(),
        cache.atlas_bytes,
        packed_h,
        lines.len()
    );
    fs::write(out.join("stats.txt"), &stats).unwrap();
    print!("{stats}");
}
