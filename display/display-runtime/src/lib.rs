use wasm_bindgen::prelude::*;

const MAX_PIXELS: usize = 16_777_216;

#[wasm_bindgen]
pub struct Runtime {
    vw: usize,
    vh: usize,
    page_w: usize,
    page_h: usize,
    page: Vec<u8>,
    palette: Vec<u8>,
    fb: Vec<u8>,
    ops: u64,
    expanded_rows_this_frame: u32,
}

#[wasm_bindgen]
impl Runtime {
    #[wasm_bindgen(constructor)]
    pub fn new(vw: usize, vh: usize) -> Runtime {
        let valid = vw.checked_mul(vh).map(|n| n <= MAX_PIXELS).unwrap_or(false);
        let (vw, vh) = if valid { (vw, vh) } else { (0, 0) };
        Runtime {
            vw,
            vh,
            page_w: 0,
            page_h: 0,
            page: Vec::new(),
            palette: vec![0; 768],
            fb: vec![0; vw * vh * 4],
            ops: 0,
            expanded_rows_this_frame: 0,
        }
    }

    pub fn load_page_rle(&mut self, rle: &[u8], page_w: usize, page_h: usize) -> u32 {
        let Some(total) = page_w.checked_mul(page_h) else {
            return 0;
        };
        if total > MAX_PIXELS {
            return 0;
        }
        self.page_w = page_w;
        self.page_h = page_h;
        self.page = vec![0u8; total];
        let n = display_core::rle_decode_into(rle, &mut self.page);
        self.ops += n as u64;
        n as u32
    }

    pub fn set_palette(&mut self, bytes: &[u8]) {
        let n = bytes.len().min(self.palette.len());
        self.palette[..n].copy_from_slice(&bytes[..n]);
    }

    pub fn expand_rows(&mut self, scroll_y: i32, y0: usize, rows: usize) -> u32 {
        let y0 = y0.min(self.vh);
        let rows = rows.min(self.vh - y0);
        for row in y0..y0 + rows {
            let src_y = scroll_y + row as i32;
            for col in 0..self.vw {
                let o = (row * self.vw + col) * 4;
                if src_y < 0 || src_y as usize >= self.page_h || col >= self.page_w {
                    self.fb[o] = 20;
                    self.fb[o + 1] = 32;
                    self.fb[o + 2] = 28;
                    self.fb[o + 3] = 255;
                } else {
                    let idx = self.page[src_y as usize * self.page_w + col] as usize * 3;
                    self.fb[o] = self.palette[idx];
                    self.fb[o + 1] = self.palette[idx + 1];
                    self.fb[o + 2] = self.palette[idx + 2];
                    self.fb[o + 3] = 255;
                }
                self.ops += 1;
            }
        }
        self.expanded_rows_this_frame = rows as u32;
        (rows * self.vw) as u32
    }

    pub fn expand_viewport(&mut self, scroll_y: i32) -> u32 {
        self.expand_rows(scroll_y, 0, self.vh)
    }

    pub fn rotate_palette(&mut self) {
        display_core::rotate_palette(&mut self.palette, 8, 8);
    }

    pub fn ops(&self) -> u64 {
        self.ops
    }

    pub fn pixels_expanded(&self) -> u32 {
        self.expanded_rows_this_frame * self.vw as u32
    }

    pub fn fb_rows(&self, y0: usize, rows: usize) -> Vec<u8> {
        let y0 = y0.min(self.vh);
        let rows = rows.min(self.vh - y0);
        let start = y0 * self.vw * 4;
        let end = (y0 + rows) * self.vw * 4;
        self.fb[start..end].to_vec()
    }
}

#[wasm_bindgen(start)]
pub fn start() {}
