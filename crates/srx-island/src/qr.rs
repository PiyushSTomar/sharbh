//! Zero-dependency pure-Rust ISO/IEC 18004 Alphanumeric QR encoder (Versions 1-12, ECC L).
//!
//! Emits merged horizontal SVG `<path d>` runs with a 4-module quiet zone for
//! pre-mounted `<svg><path id="qr-path"/></svg>` rendering (zero `innerHTML`,
//! zero `blob:`, zero `data:` URLs).

const ALNUM_ALPHABET: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
const QUIET_ZONE: usize = 4;

struct QrVersionSpec {
    version: u8,
    size: usize,
    ec_cw: usize,
    g1_blocks: usize,
    g1_data_cw: usize,
    g2_blocks: usize,
    g2_data_cw: usize,
    align: &'static [usize],
    cc_bits: usize,
    max_alnum: usize,
}

const VERSIONS_L: &[QrVersionSpec] = &[
    QrVersionSpec {
        version: 1,
        size: 21,
        ec_cw: 7,
        g1_blocks: 1,
        g1_data_cw: 19,
        g2_blocks: 0,
        g2_data_cw: 0,
        align: &[],
        cc_bits: 9,
        max_alnum: 25,
    },
    QrVersionSpec {
        version: 2,
        size: 25,
        ec_cw: 10,
        g1_blocks: 1,
        g1_data_cw: 34,
        g2_blocks: 0,
        g2_data_cw: 0,
        align: &[6, 18],
        cc_bits: 9,
        max_alnum: 47,
    },
    QrVersionSpec {
        version: 3,
        size: 29,
        ec_cw: 15,
        g1_blocks: 1,
        g1_data_cw: 55,
        g2_blocks: 0,
        g2_data_cw: 0,
        align: &[6, 22],
        cc_bits: 9,
        max_alnum: 77,
    },
    QrVersionSpec {
        version: 4,
        size: 33,
        ec_cw: 20,
        g1_blocks: 1,
        g1_data_cw: 80,
        g2_blocks: 0,
        g2_data_cw: 0,
        align: &[6, 26],
        cc_bits: 9,
        max_alnum: 114,
    },
    QrVersionSpec {
        version: 5,
        size: 37,
        ec_cw: 26,
        g1_blocks: 1,
        g1_data_cw: 108,
        g2_blocks: 0,
        g2_data_cw: 0,
        align: &[6, 30],
        cc_bits: 9,
        max_alnum: 154,
    },
    QrVersionSpec {
        version: 6,
        size: 41,
        ec_cw: 18,
        g1_blocks: 2,
        g1_data_cw: 68,
        g2_blocks: 0,
        g2_data_cw: 0,
        align: &[6, 34],
        cc_bits: 9,
        max_alnum: 195,
    },
    QrVersionSpec {
        version: 7,
        size: 45,
        ec_cw: 20,
        g1_blocks: 2,
        g1_data_cw: 78,
        g2_blocks: 0,
        g2_data_cw: 0,
        align: &[6, 22, 38],
        cc_bits: 9,
        max_alnum: 224,
    },
    QrVersionSpec {
        version: 8,
        size: 49,
        ec_cw: 24,
        g1_blocks: 2,
        g1_data_cw: 97,
        g2_blocks: 0,
        g2_data_cw: 0,
        align: &[6, 24, 42],
        cc_bits: 9,
        max_alnum: 279,
    },
    QrVersionSpec {
        version: 9,
        size: 53,
        ec_cw: 30,
        g1_blocks: 2,
        g1_data_cw: 116,
        g2_blocks: 0,
        g2_data_cw: 0,
        align: &[6, 26, 46],
        cc_bits: 9,
        max_alnum: 335,
    },
    QrVersionSpec {
        version: 10,
        size: 57,
        ec_cw: 18,
        g1_blocks: 2,
        g1_data_cw: 68,
        g2_blocks: 2,
        g2_data_cw: 69,
        align: &[6, 28, 50],
        cc_bits: 11,
        max_alnum: 395,
    },
    QrVersionSpec {
        version: 11,
        size: 61,
        ec_cw: 20,
        g1_blocks: 4,
        g1_data_cw: 81,
        g2_blocks: 0,
        g2_data_cw: 0,
        align: &[6, 30, 54],
        cc_bits: 11,
        max_alnum: 468,
    },
    QrVersionSpec {
        version: 12,
        size: 65,
        ec_cw: 24,
        g1_blocks: 2,
        g1_data_cw: 92,
        g2_blocks: 2,
        g2_data_cw: 93,
        align: &[6, 32, 58],
        cc_bits: 11,
        max_alnum: 535,
    },
];

/// Encoded QR matrix output formatted as merged horizontal SVG path commands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrSvgResult {
    pub version: u8,
    pub modules: usize,
    pub viewbox_size: usize,
    pub path_d: String,
}

fn alnum_value(byte: u8) -> Option<u32> {
    ALNUM_ALPHABET
        .iter()
        .position(|&c| c == byte)
        .map(|i| i as u32)
}

fn push_bits(bits: &mut Vec<bool>, val: u32, width: usize) {
    for i in (0..width).rev() {
        bits.push(((val >> i) & 1) != 0);
    }
}

fn encode_data_codewords(text: &[u8], spec: &QrVersionSpec) -> Result<Vec<u8>, &'static str> {
    let total_data_cw = spec.g1_blocks * spec.g1_data_cw + spec.g2_blocks * spec.g2_data_cw;
    let total_data_bits = total_data_cw * 8;
    let mut bits = Vec::with_capacity(total_data_bits);

    // Alphanumeric mode indicator: 0b0010.
    push_bits(&mut bits, 0b0010, 4);
    push_bits(&mut bits, text.len() as u32, spec.cc_bits);

    let (pairs, rem) = text.as_chunks::<2>();
    for pair in pairs {
        let a = alnum_value(pair[0]).ok_or("input contains non-alphanumeric QR character")?;
        let b = alnum_value(pair[1]).ok_or("input contains non-alphanumeric QR character")?;
        push_bits(&mut bits, a * 45 + b, 11);
    }
    if let [last] = rem {
        let a = alnum_value(*last).ok_or("input contains non-alphanumeric QR character")?;
        push_bits(&mut bits, a, 6);
    }

    let term = (total_data_bits.saturating_sub(bits.len())).min(4);
    bits.extend(core::iter::repeat_n(false, term));
    while !bits.len().is_multiple_of(8) {
        bits.push(false);
    }

    let mut codewords = Vec::with_capacity(total_data_cw);
    for byte_bits in bits.as_chunks::<8>().0 {
        let mut b = 0u8;
        for &bit in byte_bits {
            b = (b << 1) | u8::from(bit);
        }
        codewords.push(b);
    }
    let mut pad_idx = 0usize;
    while codewords.len() < total_data_cw {
        codewords.push(if pad_idx.is_multiple_of(2) {
            0xEC
        } else {
            0x11
        });
        pad_idx += 1;
    }
    Ok(codewords)
}

struct Gf256 {
    exp: [u8; 512],
    log: [u8; 256],
}

impl Gf256 {
    fn new() -> Self {
        let mut exp = [0u8; 512];
        let mut log = [0u8; 256];
        let mut val = 1u16;
        for i in 0..255usize {
            exp[i] = val as u8;
            exp[i + 255] = val as u8;
            log[val as usize] = i as u8;
            val <<= 1;
            if val >= 256 {
                val ^= 0x11D;
            }
        }
        Self { exp, log }
    }

    fn mul(&self, a: u8, b: u8) -> u8 {
        if a == 0 || b == 0 {
            0
        } else {
            self.exp[usize::from(self.log[usize::from(a)]) + usize::from(self.log[usize::from(b)])]
        }
    }

    fn generator_poly(&self, ec_len: usize) -> Vec<u8> {
        let mut poly = vec![1u8];
        for i in 0..ec_len {
            let root = self.exp[i];
            let mut next = vec![0u8; poly.len() + 1];
            for (j, &coef) in poly.iter().enumerate() {
                next[j] ^= coef;
                next[j + 1] ^= self.mul(coef, root);
            }
            poly = next;
        }
        poly
    }

    fn rs_remainder(&self, data: &[u8], ec_len: usize) -> Vec<u8> {
        let gpoly = self.generator_poly(ec_len);
        let mut rem = vec![0u8; ec_len];
        for &byte in data {
            let factor = byte ^ rem[0];
            rem.rotate_left(1);
            rem[ec_len - 1] = 0;
            for j in 0..ec_len {
                rem[j] ^= self.mul(gpoly[j + 1], factor);
            }
        }
        rem
    }
}

fn interleave_codewords(data: &[u8], spec: &QrVersionSpec) -> Vec<u8> {
    let gf = Gf256::new();
    let mut data_blocks = Vec::with_capacity(spec.g1_blocks + spec.g2_blocks);
    let mut ec_blocks = Vec::with_capacity(spec.g1_blocks + spec.g2_blocks);
    let mut offset = 0usize;

    for _ in 0..spec.g1_blocks {
        let slice = &data[offset..offset + spec.g1_data_cw];
        offset += spec.g1_data_cw;
        ec_blocks.push(gf.rs_remainder(slice, spec.ec_cw));
        data_blocks.push(slice);
    }
    for _ in 0..spec.g2_blocks {
        let slice = &data[offset..offset + spec.g2_data_cw];
        offset += spec.g2_data_cw;
        ec_blocks.push(gf.rs_remainder(slice, spec.ec_cw));
        data_blocks.push(slice);
    }

    let max_data = spec.g1_data_cw.max(spec.g2_data_cw);
    let mut out = Vec::with_capacity(data.len() + (spec.g1_blocks + spec.g2_blocks) * spec.ec_cw);
    for col in 0..max_data {
        for block in &data_blocks {
            if let Some(&b) = block.get(col) {
                out.push(b);
            }
        }
    }
    for col in 0..spec.ec_cw {
        for ec in &ec_blocks {
            out.push(ec[col]);
        }
    }
    out
}

struct Matrix {
    size: usize,
    dark: Vec<bool>,
    func: Vec<bool>,
}

impl Matrix {
    fn new(size: usize) -> Self {
        Self {
            size,
            dark: vec![false; size * size],
            func: vec![false; size * size],
        }
    }

    fn set_func(&mut self, r: usize, c: usize, val: bool) {
        let idx = r * self.size + c;
        self.dark[idx] = val;
        self.func[idx] = true;
    }

    fn get(&self, r: usize, c: usize) -> bool {
        self.dark[r * self.size + c]
    }

    fn place_finder(&mut self, top: usize, left: usize) {
        let n = self.size;
        for dr in -1isize..=7 {
            for dc in -1isize..=7 {
                let r = top as isize + dr;
                let c = left as isize + dc;
                if r < 0 || c < 0 || r >= n as isize || c >= n as isize {
                    continue;
                }
                let in_outer = (0..=6).contains(&dr) && (0..=6).contains(&dc);
                let val = if in_outer {
                    let ring_dist = (dr - 3).abs().max((dc - 3).abs());
                    ring_dist != 2
                } else {
                    false
                };
                self.set_func(r as usize, c as usize, val);
            }
        }
    }

    fn place_alignment(&mut self, cr: usize, cc: usize) {
        for dr in -2isize..=2 {
            for dc in -2isize..=2 {
                let r = (cr as isize + dr) as usize;
                let c = (cc as isize + dc) as usize;
                let ring_dist = dr.abs().max(dc.abs());
                self.set_func(r, c, ring_dist != 1);
            }
        }
    }

    fn reserve_format(&mut self) {
        let n = self.size;
        for i in 0..=8 {
            if i != 6 {
                self.set_func(8, i, false);
                self.set_func(i, 8, false);
            }
        }
        for c in (n - 8)..n {
            self.set_func(8, c, false);
        }
        for r in (n - 7)..n {
            self.set_func(r, 8, false);
        }
    }

    fn write_version_info(&mut self, version: u8) {
        if version < 7 {
            return;
        }
        let mut rem = u32::from(version);
        for _ in 0..12 {
            rem <<= 1;
        }
        let mut bits = rem;
        for i in (0..6).rev() {
            if ((bits >> (i + 12)) & 1) != 0 {
                bits ^= 0x1F25u32 << i;
            }
        }
        let encoded = rem | bits;
        let n = self.size;
        for k in 0..18usize {
            let val = ((encoded >> k) & 1) != 0;
            let a = n - 11 + (k % 3);
            let b = k / 3;
            self.set_func(a, b, val);
            self.set_func(b, a, val);
        }
    }

    fn write_format_info(&mut self, mask: u8) {
        // ECC Level L = 0b01.
        let data = (0b01u32 << 3) | u32::from(mask & 7);
        let mut rem = data << 10;
        for i in (0..5).rev() {
            if ((rem >> (i + 10)) & 1) != 0 {
                rem ^= 0x537u32 << i;
            }
        }
        let bits = ((data << 10) | rem) ^ 0x5412u32;
        let bit = |pos: usize| ((bits >> pos) & 1) != 0;
        let n = self.size;

        // Top-left strip (MSB at bit 14).
        for c in 0..6 {
            self.dark[8 * n + c] = bit(14 - c);
        }
        self.dark[8 * n + 7] = bit(8);
        self.dark[8 * n + 8] = bit(7);
        self.dark[7 * n + 8] = bit(6);
        for r in 0..6 {
            self.dark[(5 - r) * n + 8] = bit(5 - r);
        }

        // Mirror strip: bottom-left vertical + top-right horizontal.
        for i in 0..7 {
            self.dark[(n - 1 - i) * n + 8] = bit(14 - i);
        }
        for i in 0..8 {
            self.dark[8 * n + (n - 8 + i)] = bit(7 - i);
        }
    }

    fn place_codewords(&mut self, codewords: &[u8]) {
        let n = self.size;
        let total_bits = codewords.len() * 8;
        let mut bit_idx = 0usize;
        let mut upward = true;
        let mut col = n as isize - 1;
        while col > 0 {
            if col == 6 {
                col -= 1;
            }
            for step in 0..n {
                let r = if upward { n - 1 - step } else { step };
                for dc in 0..2 {
                    let c = (col - dc) as usize;
                    let idx = r * n + c;
                    if !self.func[idx] {
                        let val = if bit_idx < total_bits {
                            let byte = codewords[bit_idx / 8];
                            ((byte >> (7 - (bit_idx % 8))) & 1) != 0
                        } else {
                            false
                        };
                        self.dark[idx] = val;
                        bit_idx += 1;
                    }
                }
            }
            upward = !upward;
            col -= 2;
        }
    }
}

fn mask_condition(mask: u8, r: usize, c: usize) -> bool {
    match mask {
        0 => (r + c).is_multiple_of(2),
        1 => r.is_multiple_of(2),
        2 => c.is_multiple_of(3),
        3 => (r + c).is_multiple_of(3),
        4 => (r / 2 + c / 3).is_multiple_of(2),
        5 => ((r * c) % 2) + ((r * c) % 3) == 0,
        6 => (((r * c) % 2) + ((r * c) % 3)).is_multiple_of(2),
        _ => (((r + c) % 2) + ((r * c) % 3)).is_multiple_of(2),
    }
}

fn apply_mask(base: &Matrix, mask: u8) -> Matrix {
    let n = base.size;
    let mut out = Matrix {
        size: n,
        dark: base.dark.clone(),
        func: base.func.clone(),
    };
    for r in 0..n {
        for c in 0..n {
            let idx = r * n + c;
            if !out.func[idx] && mask_condition(mask, r, c) {
                out.dark[idx] = !out.dark[idx];
            }
        }
    }
    out.write_format_info(mask);
    out
}

fn penalty_finder_runs(line: &[bool]) -> usize {
    let mut score = 0usize;
    if line.len() < 11 {
        return 0;
    }
    let a = [
        true, false, true, true, true, false, true, false, false, false, false,
    ];
    let b = [
        false, false, false, false, true, false, true, true, true, false, true,
    ];
    for w in line.windows(11) {
        if w == a || w == b {
            score += 40;
        }
    }
    score
}

fn penalty_score(mat: &Matrix) -> usize {
    let n = mat.size;
    let mut score = 0usize;
    let mut line = Vec::with_capacity(n);

    // Rule 1 & Rule 3 across rows.
    for r in 0..n {
        line.clear();
        let mut run = 1usize;
        for c in 0..n {
            let v = mat.get(r, c);
            line.push(v);
            if c > 0 {
                if v == mat.get(r, c - 1) {
                    run += 1;
                } else {
                    if run >= 5 {
                        score += 3 + (run - 5);
                    }
                    run = 1;
                }
            }
        }
        if run >= 5 {
            score += 3 + (run - 5);
        }
        score += penalty_finder_runs(&line);
    }

    // Rule 1 & Rule 3 across columns.
    for c in 0..n {
        line.clear();
        let mut run = 1usize;
        for r in 0..n {
            let v = mat.get(r, c);
            line.push(v);
            if r > 0 {
                if v == mat.get(r - 1, c) {
                    run += 1;
                } else {
                    if run >= 5 {
                        score += 3 + (run - 5);
                    }
                    run = 1;
                }
            }
        }
        if run >= 5 {
            score += 3 + (run - 5);
        }
        score += penalty_finder_runs(&line);
    }

    // Rule 2: 2x2 blocks.
    for r in 0..(n - 1) {
        for c in 0..(n - 1) {
            let v = mat.get(r, c);
            if v == mat.get(r, c + 1) && v == mat.get(r + 1, c) && v == mat.get(r + 1, c + 1) {
                score += 3;
            }
        }
    }

    // Rule 4: dark ratio balance.
    let dark_count = mat.dark.iter().filter(|&&b| b).count();
    let total = n * n;
    let pct = (dark_count * 100) / total;
    let k = pct.abs_diff(50) / 5;
    score += k * 10;
    score
}

fn encode_matrix(text: &str) -> Result<(u8, Matrix), &'static str> {
    if text.is_empty() {
        return Err("QR input must not be empty");
    }
    let bytes = text.as_bytes();
    if bytes.iter().any(|&b| alnum_value(b).is_none()) {
        return Err("QR input contains non-alphanumeric character");
    }
    let spec = VERSIONS_L
        .iter()
        .find(|s| bytes.len() <= s.max_alnum)
        .ok_or("QR input exceeds Version 12 Alphanumeric cap (535 chars)")?;

    let data_cw = encode_data_codewords(bytes, spec)?;
    let stream = interleave_codewords(&data_cw, spec);
    let n = spec.size;
    let mut base = Matrix::new(n);

    base.place_finder(0, 0);
    base.place_finder(0, n - 7);
    base.place_finder(n - 7, 0);
    for i in 8..(n - 8) {
        let dark = i.is_multiple_of(2);
        base.set_func(6, i, dark);
        base.set_func(i, 6, dark);
    }
    for &r in spec.align {
        for &c in spec.align {
            if (r <= 8 && c <= 8) || (r <= 8 && c >= n - 8) || (r >= n - 8 && c <= 8) {
                continue;
            }
            base.place_alignment(r, c);
        }
    }
    base.set_func(4 * usize::from(spec.version) + 9, 8, true);
    base.reserve_format();
    base.write_version_info(spec.version);
    base.place_codewords(&stream);

    let mut best_mat = apply_mask(&base, 0);
    let mut best_score = penalty_score(&best_mat);
    for mask in 1..=7u8 {
        let candidate = apply_mask(&base, mask);
        let s = penalty_score(&candidate);
        if s < best_score {
            best_score = s;
            best_mat = candidate;
        }
    }
    Ok((spec.version, best_mat))
}

/// Encodes Alphanumeric ASCII text into an ISO/IEC 18004 QR SVG `<path d>` string.
pub fn encode_alphanumeric_svg_path(text: &str) -> Result<QrSvgResult, &'static str> {
    let (version, mat) = encode_matrix(text)?;
    let n = mat.size;
    let mut path_d = String::with_capacity(n * n * 2);
    for r in 0..n {
        let mut c = 0usize;
        while c < n {
            if !mat.get(r, c) {
                c += 1;
                continue;
            }
            let start = c;
            while c < n && mat.get(r, c) {
                c += 1;
            }
            let width = c - start;
            use core::fmt::Write;
            let _ = write!(
                path_d,
                "M{} {}h{width}v1h-{width}z",
                start + QUIET_ZONE,
                r + QUIET_ZONE
            );
        }
    }
    Ok(QrSvgResult {
        version,
        modules: n,
        viewbox_size: n + QUIET_ZONE * 2,
        path_d,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_v1_alphanumeric_with_valid_finders_timing_and_dark_module() {
        let (ver, mat) = encode_matrix("HELLO WORLD").unwrap_or_else(|e| panic!("qr failed: {e}"));
        assert_eq!(ver, 1);
        assert_eq!(mat.size, 21);
        // Finder centers and borders.
        assert!(mat.get(0, 0) && mat.get(3, 3) && !mat.get(1, 1));
        assert!(mat.get(0, 20) && mat.get(3, 17) && !mat.get(1, 19));
        assert!(mat.get(20, 0) && mat.get(17, 3) && !mat.get(19, 1));
        // Timing patterns.
        assert!(mat.get(6, 8) && !mat.get(6, 9) && mat.get(6, 10));
        assert!(mat.get(8, 6) && !mat.get(9, 6) && mat.get(10, 6));
        // Fixed dark module.
        assert!(mat.get(13, 8));
        let svg = encode_alphanumeric_svg_path("HELLO WORLD")
            .unwrap_or_else(|e| panic!("svg failed: {e}"));
        assert_eq!(svg.viewbox_size, 29);
        assert!(svg.path_d.starts_with('M'));
        assert!(svg.path_d.ends_with('z'));
    }

    #[test]
    fn encodes_v7_plus_with_version_info_and_rejects_invalid_input() {
        let payload = "A".repeat(360);
        let svg =
            encode_alphanumeric_svg_path(&payload).unwrap_or_else(|e| panic!("v10 qr failed: {e}"));
        assert_eq!(svg.version, 10);
        assert_eq!(svg.modules, 57);
        assert_eq!(svg.viewbox_size, 65);
        assert!(encode_alphanumeric_svg_path("").is_err());
        assert!(encode_alphanumeric_svg_path("lowercase").is_err());
        assert!(encode_alphanumeric_svg_path(&"A".repeat(536)).is_err());
    }
}
