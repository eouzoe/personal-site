#![no_std]
#![forbid(unsafe_code)]

#[cfg(test)]
extern crate alloc;

pub struct Pixmap<'a> {
    pub w: usize,
    pub h: usize,
    pub stride: usize,
    pub data: &'a mut [u8],
}

impl<'a> Pixmap<'a> {
    pub fn new(w: usize, h: usize, data: &'a mut [u8]) -> Self {
        assert!(data.len() >= w * h);
        Pixmap {
            w,
            h,
            stride: w,
            data,
        }
    }

    fn clip(&self, x: i32, y: i32, w: i32, h: i32) -> Option<(usize, usize, usize, usize)> {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.w as i32);
        let y1 = (y + h).min(self.h as i32);
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        Some((
            x0 as usize,
            y0 as usize,
            (x1 - x0) as usize,
            (y1 - y0) as usize,
        ))
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u8) {
        match self.clip(x, y, w, h) {
            None => {}
            Some((cx, cy, cw, ch)) => {
                for row in 0..ch {
                    let start = (cy + row) * self.stride + cx;
                    self.data[start..start + cw].fill(color);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn blit(
        &mut self,
        src: &[u8],
        sw: usize,
        sx: i32,
        sy: i32,
        dx: i32,
        dy: i32,
        w: i32,
        h: i32,
    ) {
        let (cx, cy, cw, ch) = match self.clip(dx, dy, w, h) {
            None => return,
            Some(v) => v,
        };
        for row in 0..ch {
            let srow = (sy as usize + (cy - dy.max(0) as usize) + row) * sw
                + (sx as usize + (cx - dx.max(0) as usize));
            let drow = (cy + row) * self.stride + cx;
            let n = cw.min(sw - (srow % sw)).min(src.len().saturating_sub(srow));
            if n == 0 {
                continue;
            }
            self.data[drow..drow + n].copy_from_slice(&src[srow..srow + n]);
        }
    }

    pub fn blit_masked(
        &mut self,
        mask: &[u8],
        mw: usize,
        dx: i32,
        dy: i32,
        ink: u8,
        threshold: u8,
    ) {
        let mh = mask.len().checked_div(mw).unwrap_or(0);
        for row in 0..mh {
            for col in 0..mw {
                if mask[row * mw + col] <= threshold {
                    continue;
                }
                let px = dx + col as i32;
                let py = dy + row as i32;
                if px < 0 || py < 0 || px as usize >= self.w || py as usize >= self.h {
                    continue;
                }
                self.data[py as usize * self.stride + px as usize] = ink;
            }
        }
    }
}

impl<'a> Pixmap<'a> {
    pub fn blit_masked_levels(
        &mut self,
        mask: &[u8],
        mw: usize,
        dx: i32,
        dy: i32,
        levels: &[u8; 8],
    ) {
        let mh = mask.len().checked_div(mw).unwrap_or(0);
        for row in 0..mh {
            for col in 0..mw {
                let cov = mask[row * mw + col];
                let ink = if cov > 224 {
                    levels[0]
                } else if cov > 192 {
                    levels[1]
                } else if cov > 160 {
                    levels[2]
                } else if cov > 128 {
                    levels[3]
                } else if cov > 96 {
                    levels[4]
                } else if cov > 64 {
                    levels[5]
                } else if cov > 32 {
                    levels[6]
                } else {
                    continue;
                };
                let px = dx + col as i32;
                let py = dy + row as i32;
                if px < 0 || py < 0 || px as usize >= self.w || py as usize >= self.h {
                    continue;
                }
                self.data[py as usize * self.stride + px as usize] = ink;
            }
        }
    }
}

pub fn rotate_palette(palette: &mut [u8], start_entry: usize, count: usize) {
    if count < 2 {
        return;
    }
    let base = start_entry * 3;
    let end = (start_entry + count) * 3;
    if end > palette.len() {
        return;
    }
    let mut tmp = [0u8; 3];
    tmp.copy_from_slice(&palette[base..base + 3]);
    palette.copy_within(base + 3..end, base);
    palette[end - 3..end].copy_from_slice(&tmp);
}

pub fn rle_decode_into(src: &[u8], dst: &mut [u8]) -> usize {
    let mut si = 0usize;
    let mut di = 0usize;
    while si < src.len() && di < dst.len() {
        let header = src[si];
        si += 1;
        if header == 0 {
            continue;
        }
        if header < 128 {
            let n = (header as usize).min(dst.len() - di).min(src.len() - si);
            dst[di..di + n].copy_from_slice(&src[si..si + n]);
            di += n;
            si += header as usize;
        } else {
            if si >= src.len() {
                break;
            }
            let v = src[si];
            si += 1;
            let n = ((header - 127) as usize).min(dst.len() - di);
            dst[di..di + n].fill(v);
            di += n;
        }
    }
    di
}

#[cfg(test)]
mod tests {
    use alloc::{vec, vec::Vec};

    use super::*;

    fn reference_fill(w: usize, h: usize, x: i32, y: i32, fw: i32, fh: i32, c: u8) -> Vec<u8> {
        let mut out = vec![0u8; w * h];
        for row in 0..h as i32 {
            for col in 0..w as i32 {
                if col >= x && col < x + fw && row >= y && row < y + fh {
                    out[row as usize * w + col as usize] = c;
                }
            }
        }
        out
    }

    #[test]
    fn fill_matches_reference() {
        let mut buf = vec![0u8; 8 * 4];
        let mut px = Pixmap::new(8, 4, &mut buf);
        px.fill_rect(2, 1, 4, 2, 7);
        assert_eq!(px.data, reference_fill(8, 4, 2, 1, 4, 2, 7).as_slice());
    }

    #[test]
    fn fill_clips_negative() {
        let mut buf = vec![0u8; 4 * 4];
        let mut px = Pixmap::new(4, 4, &mut buf);
        px.fill_rect(-2, -1, 4, 3, 9);
        assert_eq!(px.data[0], 9);
        assert_eq!(px.data[2], 0);
    }

    #[test]
    fn blit_copies_rows() {
        let mut buf = vec![0u8; 6 * 3];
        let src = [1u8, 2, 3, 4, 5, 6];
        let mut px = Pixmap::new(6, 3, &mut buf);
        px.blit(&src, 3, 0, 0, 2, 1, 3, 2);
        assert_eq!(&px.data[6..12], &[0, 0, 1, 2, 3, 0]);
        assert_eq!(&px.data[12..18], &[0, 0, 4, 5, 6, 0]);
    }

    #[test]
    fn masked_blit_thresholds() {
        let mut buf = vec![0u8; 4 * 2];
        let mask = [0u8, 200, 50, 255];
        let mut px = Pixmap::new(4, 2, &mut buf);
        px.blit_masked(&mask, 4, 0, 0, 9, 110);
        assert_eq!(&px.data[..4], &[0, 9, 0, 9]);
    }

    #[test]
    fn masked_levels_map_coverage() {
        let mut buf = vec![1u8; 4 * 2];
        let mask = [0u8, 30, 100, 160, 255, 0, 80, 210];
        let mut px = Pixmap::new(4, 2, &mut buf);
        px.blit_masked_levels(&mask, 4, 0, 0, &[10, 11, 12, 13, 14, 15, 16, 17]);
        assert_eq!(&px.data[..4], &[1, 1, 14, 13]);
        assert_eq!(&px.data[4..8], &[10, 1, 15, 11]);
    }

    #[test]
    fn palette_rotates() {
        let mut pal = [0u8, 0, 0, 1, 0, 0, 2, 0, 0, 3, 0, 0];
        rotate_palette(&mut pal, 0, 4);
        assert_eq!(&pal[0..3], &[1, 0, 0]);
        assert_eq!(&pal[9..12], &[0, 0, 0]);
    }

    fn encode_scheme(data: &[u8]) -> Vec<u8> {
        let mut enc: Vec<u8> = Vec::new();
        let mut i = 0;
        while i < data.len() {
            let end = (i + 127).min(data.len());
            let chunk = &data[i..end];
            if chunk.len() >= 3 && chunk.iter().all(|&v| v == chunk[0]) {
                enc.push((127 + chunk.len()) as u8);
                enc.push(chunk[0]);
            } else {
                enc.push(chunk.len() as u8);
                enc.extend_from_slice(chunk);
            }
            i = end;
        }
        enc
    }

    fn xorshift(state: &mut u64) -> u64 {
        let mut x = *state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        *state = x;
        x.wrapping_mul(0x2545f4914f6cdd1d)
    }

    #[test]
    fn rle_roundtrip_block_scheme() {
        let mut data: Vec<u8> = (0..200).map(|_| 7u8).collect();
        data.extend_from_slice(&[1, 2, 3]);
        data.extend((0..5).map(|_| 9u8));
        let enc = encode_scheme(&data);
        let mut dec = vec![0u8; data.len()];
        let n = rle_decode_into(&enc, &mut dec);
        assert_eq!(n, data.len());
        assert_eq!(dec, data);
    }

    #[test]
    fn rle_random_roundtrip_and_decode_never_panics() {
        let mut state = 0x123456789abcdefu64;
        for _ in 0..500 {
            let len = (xorshift(&mut state) % 300) as usize;
            let mut data: Vec<u8> = Vec::new();
            while data.len() < len {
                if xorshift(&mut state) % 3 == 0 {
                    let v = (xorshift(&mut state) & 0xff) as u8;
                    let run = 1 + (xorshift(&mut state) % 40) as usize;
                    for _ in 0..run {
                        if data.len() < len {
                            data.push(v);
                        }
                    }
                } else {
                    data.push((xorshift(&mut state) & 0xff) as u8);
                }
            }
            let enc = encode_scheme(&data);
            let mut dec = vec![0xAAu8; data.len()];
            let n = rle_decode_into(&enc, &mut dec);
            assert_eq!(n, data.len());
            assert_eq!(dec, data);
            let garbage: Vec<u8> = (0..((xorshift(&mut state) % 64) as usize))
                .map(|_| (xorshift(&mut state) & 0xff) as u8)
                .collect();
            let mut small = [0u8; 24];
            let m = rle_decode_into(&garbage, &mut small);
            assert!(m <= small.len());
        }
    }
}

#[cfg(kani)]
mod proofs {
    #[kani::proof]
    #[kani::unwind(40)]
    fn rle_decode_bounded() {
        let src: [u8; 12] = kani::any();
        let mut dst = [0u8; 12];
        let n = super::rle_decode_into(&src, &mut dst);
        assert!(n <= 12);
        kani::cover!(n > 0);
        kani::cover!(n == 12);
    }
}
