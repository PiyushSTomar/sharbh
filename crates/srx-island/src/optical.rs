//! Zero-dependency RFC 9285 Base45 optical frame codec, strict `SyncFrontierWaterline`
//! TOML serializer/parser, and FIPS 180-4 SHA-256 commitment verifier.
//!
//! Mirrors `crates/srx-sys/src/depot.rs` wire format and header caps verbatim.

use crate::qr::{self, QrSvgResult};

/// Header prefix for optical Base45 QR `SyncFrontier` frames.
pub const FRONTIER_QR_PREFIX: &str = "SRX-FRONTIER-V1:";
/// Maximum RFC 9285 Base45 alphanumeric characters per QR frame (ISO/IEC 18004 V40-L).
pub const FRONTIER_QR_MAX_BASE45_CHARS: usize = 4_296;
/// Byte length of the `SRX-FRONTIER-V1:<idx>/<total>:` optical frame header.
pub const FRONTIER_QR_HEADER_BYTES: usize = FRONTIER_QR_PREFIX.len() + 4;
/// Maximum Base45 payload characters per frame after subtracting the optical header.
pub const FRONTIER_QR_MAX_PAYLOAD_BASE45_CHARS: usize =
    FRONTIER_QR_MAX_BASE45_CHARS - FRONTIER_QR_HEADER_BYTES;

const BASE45_ALPHABET: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

fn base45_digit(byte: u8) -> Option<u32> {
    BASE45_ALPHABET
        .iter()
        .position(|&c| c == byte)
        .map(|i| i as u32)
}

/// Encodes `input` into canonical RFC 9285 Base45 ASCII text.
#[must_use]
pub fn encode_base45(input: &[u8]) -> String {
    let mut out = String::with_capacity((input.len() * 3).div_ceil(2) + 1);
    let (pairs, rem) = input.as_chunks::<2>();
    for pair in pairs {
        let mut val = u32::from(pair[0]) * 256 + u32::from(pair[1]);
        let c = val % 45;
        val /= 45;
        let d = val % 45;
        let e = val / 45;
        out.push(BASE45_ALPHABET[c as usize] as char);
        out.push(BASE45_ALPHABET[d as usize] as char);
        out.push(BASE45_ALPHABET[e as usize] as char);
    }
    if let [b] = rem {
        let val = u32::from(*b);
        let c = val % 45;
        let d = val / 45;
        out.push(BASE45_ALPHABET[c as usize] as char);
        out.push(BASE45_ALPHABET[d as usize] as char);
    }
    out
}

/// Decodes canonical RFC 9285 Base45 text, rejecting non-canonical encodings.
pub fn decode_base45(encoded: &str) -> Result<Vec<u8>, &'static str> {
    let bytes = encoded.as_bytes();
    if bytes.is_empty()
        || bytes.len() > FRONTIER_QR_MAX_PAYLOAD_BASE45_CHARS
        || bytes.len() % 3 == 1
    {
        return Err("invalid Base45 input length");
    }
    let mut out = Vec::with_capacity((bytes.len() * 2) / 3 + 1);
    let (triplets, rem) = bytes.as_chunks::<3>();
    for chunk in triplets {
        let c = base45_digit(chunk[0]).ok_or("invalid Base45 character")?;
        let d = base45_digit(chunk[1]).ok_or("invalid Base45 character")?;
        let e = base45_digit(chunk[2]).ok_or("invalid Base45 character")?;
        let val = c + d * 45 + e * 45 * 45;
        if val > 65_535 {
            return Err("non-canonical Base45 triplet");
        }
        out.push((val / 256) as u8);
        out.push((val % 256) as u8);
    }
    if rem.len() == 2 {
        let c = base45_digit(rem[0]).ok_or("invalid Base45 character")?;
        let d = base45_digit(rem[1]).ok_or("invalid Base45 character")?;
        let val = c + d * 45;
        if val > 255 {
            return Err("non-canonical Base45 pair");
        }
        out.push(val as u8);
    }
    Ok(out)
}

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn sha256_compress(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut w = [0u32; 64];
    for (i, slot) in w[..16].iter_mut().enumerate() {
        *slot = u32::from_be_bytes([
            block[i * 4],
            block[i * 4 + 1],
            block[i * 4 + 2],
            block[i * 4 + 3],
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
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for i in 0..64 {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ ((!e) & g);
        let t1 = h
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(SHA256_K[i])
            .wrapping_add(w[i]);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let t2 = s0.wrapping_add(maj);
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(t1);
        d = c;
        c = b;
        b = a;
        a = t1.wrapping_add(t2);
    }
    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
    state[4] = state[4].wrapping_add(e);
    state[5] = state[5].wrapping_add(f);
    state[6] = state[6].wrapping_add(g);
    state[7] = state[7].wrapping_add(h);
}

/// Computes lowercase hex FIPS 180-4 SHA-256 digest of `data`.
#[must_use]
pub fn sha256_hex(data: &[u8]) -> String {
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for block in padded.as_chunks::<64>().0 {
        sha256_compress(&mut state, block);
    }
    let mut out = String::with_capacity(64);
    for word in state {
        for b in word.to_be_bytes() {
            use core::fmt::Write;
            let _ = write!(out, "{b:02x}");
        }
    }
    out
}

/// Unsigned compact `SyncFrontierWaterline` mirroring `crates/srx-sys/src/depot.rs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrontierWaterline {
    pub version: u8,
    pub workspace_id: String,
    pub repo_head_oid_hex: String,
    pub crdt_frontier_blake3_hex: String,
    pub created_unix_secs: u64,
}

impl FrontierWaterline {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.version != 1 {
            return Err("unsupported SyncFrontier version");
        }
        if self.workspace_id.is_empty()
            || self.workspace_id.len() > 128
            || !self
                .workspace_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        {
            return Err("invalid SyncFrontier workspace_id");
        }
        if (self.repo_head_oid_hex.len() != 40 && self.repo_head_oid_hex.len() != 64)
            || !self
                .repo_head_oid_hex
                .bytes()
                .all(|b| b.is_ascii_hexdigit())
        {
            return Err("invalid SyncFrontier repo_head_oid_hex");
        }
        if self.crdt_frontier_blake3_hex.len() != 64
            || !self
                .crdt_frontier_blake3_hex
                .bytes()
                .all(|b| b.is_ascii_hexdigit())
        {
            return Err("invalid SyncFrontier crdt_frontier_blake3_hex");
        }
        Ok(())
    }

    pub fn canonical_unsigned_bytes(&self) -> Result<Vec<u8>, &'static str> {
        self.validate()?;
        Ok(format!(
            "v={}\nws={}\nhead={}\ncrdt={}\nts={}\n",
            self.version,
            self.workspace_id,
            self.repo_head_oid_hex.to_ascii_lowercase(),
            self.crdt_frontier_blake3_hex.to_ascii_lowercase(),
            self.created_unix_secs
        )
        .into_bytes())
    }

    pub fn commitment_sha256(&self) -> Result<String, &'static str> {
        Ok(sha256_hex(&self.canonical_unsigned_bytes()?))
    }

    pub fn to_toml(&self) -> Result<String, &'static str> {
        self.validate()?;
        Ok(format!(
            "version = {}\nworkspace_id = \"{}\"\nrepo_head_oid_hex = \"{}\"\ncrdt_frontier_blake3_hex = \"{}\"\ncreated_unix_secs = {}\n",
            self.version,
            self.workspace_id,
            self.repo_head_oid_hex,
            self.crdt_frontier_blake3_hex,
            self.created_unix_secs
        ))
    }

    pub fn from_toml(raw: &str) -> Result<Self, &'static str> {
        let mut version: Option<u8> = None;
        let mut workspace_id: Option<String> = None;
        let mut repo_head_oid_hex: Option<String> = None;
        let mut crdt_frontier_blake3_hex: Option<String> = None;
        let mut created_unix_secs: Option<u64> = None;

        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let (k, v) = trimmed.split_once('=').ok_or("malformed TOML assignment")?;
            let key = k.trim();
            let val = v.trim();
            match key {
                "version" => {
                    if version.is_some() {
                        return Err("duplicate version field");
                    }
                    version = Some(val.parse::<u8>().map_err(|_| "invalid version integer")?);
                }
                "workspace_id" => {
                    if workspace_id.is_some() {
                        return Err("duplicate workspace_id field");
                    }
                    workspace_id = Some(parse_toml_string(val)?);
                }
                "repo_head_oid_hex" => {
                    if repo_head_oid_hex.is_some() {
                        return Err("duplicate repo_head_oid_hex field");
                    }
                    repo_head_oid_hex = Some(parse_toml_string(val)?);
                }
                "crdt_frontier_blake3_hex" => {
                    if crdt_frontier_blake3_hex.is_some() {
                        return Err("duplicate crdt_frontier_blake3_hex field");
                    }
                    crdt_frontier_blake3_hex = Some(parse_toml_string(val)?);
                }
                "created_unix_secs" => {
                    if created_unix_secs.is_some() {
                        return Err("duplicate created_unix_secs field");
                    }
                    created_unix_secs = Some(
                        val.parse::<u64>()
                            .map_err(|_| "invalid created_unix_secs integer")?,
                    );
                }
                _ => return Err("unknown SyncFrontier TOML field"),
            }
        }

        let wl = Self {
            version: version.ok_or("missing version field")?,
            workspace_id: workspace_id.ok_or("missing workspace_id field")?,
            repo_head_oid_hex: repo_head_oid_hex.ok_or("missing repo_head_oid_hex field")?,
            crdt_frontier_blake3_hex: crdt_frontier_blake3_hex
                .ok_or("missing crdt_frontier_blake3_hex field")?,
            created_unix_secs: created_unix_secs.ok_or("missing created_unix_secs field")?,
        };
        wl.validate()?;
        Ok(wl)
    }
}

fn parse_toml_string(val: &str) -> Result<String, &'static str> {
    let inner = val
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .ok_or("expected quoted TOML string")?;
    if inner.contains('"') || inner.contains('\\') || inner.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return Err("unsupported TOML string escape or control char");
    }
    Ok(inner.to_owned())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalEncodeResult {
    pub frame: String,
    pub commitment_sha256: String,
    pub qr: QrSvgResult,
}

pub fn encode_optical_sample(
    workspace_id: &str,
    repo_head_oid_hex: &str,
    crdt_frontier_blake3_hex: &str,
    created_unix_secs: u64,
) -> Result<OpticalEncodeResult, &'static str> {
    let wl = FrontierWaterline {
        version: 1,
        workspace_id: workspace_id.trim().to_owned(),
        repo_head_oid_hex: repo_head_oid_hex.trim().to_owned(),
        crdt_frontier_blake3_hex: crdt_frontier_blake3_hex.trim().to_owned(),
        created_unix_secs,
    };
    let toml_text = wl.to_toml()?;
    let b45 = encode_base45(toml_text.as_bytes());
    if b45.len() > FRONTIER_QR_MAX_PAYLOAD_BASE45_CHARS {
        return Err("Base45 payload exceeds QR V40-L limit");
    }
    let frame = format!("{FRONTIER_QR_PREFIX}1/1:{b45}");
    let commitment_sha256 = wl.commitment_sha256()?;
    let qr = qr::encode_alphanumeric_svg_path(&frame)?;
    Ok(OpticalEncodeResult {
        frame,
        commitment_sha256,
        qr,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalDecodeResult {
    pub verified: bool,
    pub verdict: &'static str,
    pub commitment_sha256: String,
    pub expected_sha256: String,
    pub commitment_match: bool,
    pub waterline: Option<FrontierWaterline>,
    pub reason: &'static str,
}

pub fn decode_optical_frame(expected_sha256: &str, raw_frame: &str) -> OpticalDecodeResult {
    let expected = expected_sha256.trim().to_ascii_lowercase();
    let frame = raw_frame.trim();
    if frame.is_empty() || frame.len() > FRONTIER_QR_MAX_BASE45_CHARS {
        return OpticalDecodeResult {
            verified: false,
            verdict: "DECODE FAILED",
            commitment_sha256: String::new(),
            expected_sha256: expected,
            commitment_match: false,
            waterline: None,
            reason: "frame length outside 1..=4296",
        };
    }
    let Some(rest) = frame.strip_prefix(FRONTIER_QR_PREFIX) else {
        return OpticalDecodeResult {
            verified: false,
            verdict: "DECODE FAILED",
            commitment_sha256: String::new(),
            expected_sha256: expected,
            commitment_match: false,
            waterline: None,
            reason: "missing SRX-FRONTIER-V1: prefix",
        };
    };
    let Some((header, b45)) = rest.split_once(':') else {
        return OpticalDecodeResult {
            verified: false,
            verdict: "DECODE FAILED",
            commitment_sha256: String::new(),
            expected_sha256: expected,
            commitment_match: false,
            waterline: None,
            reason: "missing frame header separator",
        };
    };
    if header != "1/1" {
        return OpticalDecodeResult {
            verified: false,
            verdict: "DECODE FAILED",
            commitment_sha256: String::new(),
            expected_sha256: expected,
            commitment_match: false,
            waterline: None,
            reason: "browser lab accepts single-frame 1/1 unsigned waterlines",
        };
    }
    let bytes = match decode_base45(b45) {
        Ok(b) => b,
        Err(reason) => {
            return OpticalDecodeResult {
                verified: false,
                verdict: "DECODE FAILED",
                commitment_sha256: String::new(),
                expected_sha256: expected,
                commitment_match: false,
                waterline: None,
                reason,
            };
        }
    };
    let Ok(toml_text) = core::str::from_utf8(&bytes) else {
        return OpticalDecodeResult {
            verified: false,
            verdict: "DECODE FAILED",
            commitment_sha256: String::new(),
            expected_sha256: expected,
            commitment_match: false,
            waterline: None,
            reason: "decoded Base45 payload is not valid UTF-8",
        };
    };
    let wl = match FrontierWaterline::from_toml(toml_text) {
        Ok(w) => w,
        Err(reason) => {
            return OpticalDecodeResult {
                verified: false,
                verdict: "DECODE FAILED",
                commitment_sha256: String::new(),
                expected_sha256: expected,
                commitment_match: false,
                waterline: None,
                reason,
            };
        }
    };
    let actual = wl.commitment_sha256().unwrap_or_default();
    if expected.is_empty() {
        return OpticalDecodeResult {
            verified: true,
            verdict: "DECODED (UNPINNED)",
            commitment_sha256: actual,
            expected_sha256: expected,
            commitment_match: false,
            waterline: Some(wl),
            reason: "decoded valid frame; supply expected SHA-256 to check tamper integrity",
        };
    }
    let matched = actual == expected;
    OpticalDecodeResult {
        verified: matched,
        verdict: if matched {
            "VERIFIED (SAMPLE)"
        } else {
            "TAMPER DETECTED"
        },
        commitment_sha256: actual,
        expected_sha256: expected,
        commitment_match: matched,
        waterline: Some(wl),
        reason: if matched {
            "Base45, TOML, and SHA-256 commitment match"
        } else {
            "SHA-256 commitment mismatch — payload modified after encode"
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base45_rfc9285_and_sha256_nist_vectors() {
        for &(plain, expected) in &[
            (b"AB".as_slice(), "BB8"),
            (b"Hello!!".as_slice(), "%69 VD92EX0"),
            (b"base-45".as_slice(), "UJCLQE7W581"),
            (b"ietf!".as_slice(), "QED8WEX0"),
        ] {
            assert_eq!(encode_base45(plain), expected);
            assert_eq!(decode_base45(expected).ok().as_deref(), Some(plain));
        }
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn optical_roundtrip_and_one_char_tamper_rejected() {
        let head = "ab".repeat(20);
        let crdt = "cd".repeat(32);
        let enc = encode_optical_sample("sharbh-airgap-ws.1", &head, &crdt, 1_735_000_000)
            .unwrap_or_else(|e| panic!("encode failed: {e}"));
        assert!(enc.frame.starts_with("SRX-FRONTIER-V1:1/1:"));
        assert!(enc.frame.len() <= FRONTIER_QR_MAX_BASE45_CHARS);
        assert!(enc.qr.version <= 12);

        let ok = decode_optical_frame(&enc.commitment_sha256, &enc.frame);
        assert!(ok.verified);
        assert!(ok.commitment_match);
        assert_eq!(ok.verdict, "VERIFIED (SAMPLE)");

        // Tamper 1 hex digit inside the waterline itself -> valid Base45+TOML, fails SHA-256!
        let bad_head = format!("{}ac", &head[..head.len() - 2]);
        let enc2 = encode_optical_sample("sharbh-airgap-ws.1", &bad_head, &crdt, 1_735_000_000)
            .unwrap_or_else(|e| panic!("encode2 failed: {e}"));
        let tampered = decode_optical_frame(&enc.commitment_sha256, &enc2.frame);
        assert!(!tampered.verified);
        assert!(!tampered.commitment_match);
        assert_eq!(tampered.verdict, "TAMPER DETECTED");
    }
}
