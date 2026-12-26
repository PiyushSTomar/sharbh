//! Pure bounded `srx-ptc` standard library helpers, O(1) heap/fuel meters, and streaming JSON.

use crate::ptc::limits::{MAX_AST_DEPTH, PTC_MAX_LOG_BYTES};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use srx_policy::{LinearSecretMatcher, SecretMatcher};
use srx_proto::TrustRank;
use srx_proto::ptc::PtcOrigin;
use std::collections::BTreeMap;

/// O(1) incremental heap accounting meter enforcing `max_heap_bytes`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HeapMeter {
    pub used: u64,
    pub peak: u64,
    pub limit: u64,
}

impl HeapMeter {
    pub const fn new(limit: u64) -> Self {
        Self {
            used: 0,
            peak: 0,
            limit,
        }
    }

    pub fn alloc(&mut self, bytes: u64) -> Result<(), &'static str> {
        let next = self.used.saturating_add(bytes);
        if next > self.limit {
            return Err("heap_bytes");
        }
        self.used = next;
        if self.used > self.peak {
            self.peak = self.used;
        }
        Ok(())
    }

    pub fn free(&mut self, bytes: u64) {
        self.used = self.used.saturating_sub(bytes);
    }
}

/// Deterministic VM instruction and byte-fuel meter enforcing `max_vm_ops`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FuelMeter {
    pub used: u64,
    pub limit: u64,
}

impl FuelMeter {
    pub const fn new(limit: u64) -> Self {
        Self { used: 0, limit }
    }

    pub fn charge_op(&mut self, ops: u64) -> Result<(), &'static str> {
        let next = self.used.saturating_add(ops);
        if next > self.limit {
            return Err("vm_ops");
        }
        self.used = next;
        Ok(())
    }

    /// Charges `+1` op per `64 B` allocated, copied, or hashed (minimum `1` when `bytes > 0`).
    pub fn charge_bytes(&mut self, bytes: u64) -> Result<(), &'static str> {
        if bytes == 0 {
            return Ok(());
        }
        let fuel = bytes.saturating_add(63) / 64;
        self.charge_op(fuel)
    }
}

/// Built-in namespace singleton identifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuiltinNs {
    Object,
    Json,
    Math,
    Console,
}

/// Runtime value representation with strict value semantics.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum VmVal {
    Null,
    Undefined,
    Bool(bool),
    Number(f64),
    Str(String),
    Array(Vec<TaggedVal>),
    Object(BTreeMap<String, TaggedVal>),
    Closure(u32),
    Namespace(BuiltinNs),
}

/// Runtime value carrying fail-closed `Origin` and `TrustRank` taint metadata.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TaggedVal {
    pub val: VmVal,
    pub origin: PtcOrigin,
    pub trust: TrustRank,
}

impl TaggedVal {
    pub const fn clean(val: VmVal) -> Self {
        Self {
            val,
            origin: PtcOrigin::Clean,
            trust: TrustRank::OperatorSigned,
        }
    }

    pub const fn tagged(val: VmVal, origin: PtcOrigin, trust: TrustRank) -> Self {
        Self { val, origin, trust }
    }

    pub fn join_trust(a: TrustRank, b: TrustRank) -> TrustRank {
        if a <= b { a } else { b }
    }

    pub fn is_truthy(&self) -> bool {
        match &self.val {
            VmVal::Null | VmVal::Undefined => false,
            VmVal::Bool(b) => *b,
            VmVal::Number(n) => *n != 0.0 && !n.is_nan(),
            VmVal::Str(s) => !s.is_empty(),
            VmVal::Array(_) | VmVal::Object(_) | VmVal::Closure(_) | VmVal::Namespace(_) => true,
        }
    }

    pub const fn is_nullish(&self) -> bool {
        matches!(self.val, VmVal::Null | VmVal::Undefined)
    }

    pub fn as_f64(&self) -> f64 {
        match &self.val {
            VmVal::Number(n) => *n,
            VmVal::Bool(true) => 1.0,
            VmVal::Bool(false) | VmVal::Null => 0.0,
            VmVal::Str(s) => s.trim().parse::<f64>().unwrap_or(f64::NAN),
            _ => f64::NAN,
        }
    }

    /// Computes an iterative depth- and byte-bounded heap estimate for this value subtree.
    pub fn metered_tree_bytes(
        &self,
        max_bytes: u64,
        max_depth: usize,
    ) -> Result<u64, &'static str> {
        let mut total = 0u64;
        let mut stack: Vec<(&TaggedVal, usize)> = vec![(self, 0)];
        while let Some((cur, depth)) = stack.pop() {
            if depth > max_depth {
                return Err("max_depth");
            }
            total = total.saturating_add(cur.shallow_bytes());
            if total > max_bytes {
                return Err("heap_bytes");
            }
            match &cur.val {
                VmVal::Array(items) => {
                    total = total.saturating_add((items.len() as u64).saturating_mul(16));
                    if total > max_bytes {
                        return Err("heap_bytes");
                    }
                    let next_depth = depth.saturating_add(1);
                    if next_depth > max_depth && !items.is_empty() {
                        return Err("max_depth");
                    }
                    for item in items.iter().rev() {
                        stack.push((item, next_depth));
                    }
                }
                VmVal::Object(map) => {
                    let next_depth = depth.saturating_add(1);
                    if next_depth > max_depth && !map.is_empty() {
                        return Err("max_depth");
                    }
                    for (k, v) in map.iter().rev() {
                        total = total.saturating_add(24u64.saturating_add(k.len() as u64));
                        if total > max_bytes {
                            return Err("heap_bytes");
                        }
                        stack.push((v, next_depth));
                    }
                }
                _ => {}
            }
        }
        Ok(total)
    }

    /// Iteratively formats this value in JS string form under byte, depth, and optional fuel caps.
    pub fn to_js_string_bounded(
        &self,
        max_bytes: usize,
        max_depth: usize,
        mut fuel: Option<&mut FuelMeter>,
    ) -> Result<String, &'static str> {
        enum StrFrame<'a> {
            Val {
                val: &'a TaggedVal,
                depth: usize,
                in_array: bool,
            },
            Comma,
        }
        let mut out = String::new();
        let mut stack: Vec<StrFrame<'_>> = vec![StrFrame::Val {
            val: self,
            depth: 0,
            in_array: false,
        }];
        let push_chunk = |dst: &mut String,
                          chunk: &str,
                          fuel_opt: &mut Option<&mut FuelMeter>|
         -> Result<(), &'static str> {
            if dst
                .len()
                .checked_add(chunk.len())
                .is_none_or(|n| n > max_bytes)
            {
                return Err("heap_bytes");
            }
            if let Some(f) = fuel_opt.as_deref_mut() {
                f.charge_bytes(chunk.len() as u64)?;
            }
            dst.push_str(chunk);
            Ok(())
        };
        while let Some(frame) = stack.pop() {
            if let Some(f) = fuel.as_deref_mut() {
                f.charge_op(1)?;
            }
            match frame {
                StrFrame::Comma => push_chunk(&mut out, ",", &mut fuel)?,
                StrFrame::Val {
                    val,
                    depth,
                    in_array,
                } => {
                    if depth > max_depth {
                        return Err("max_depth");
                    }
                    if in_array && val.is_nullish() {
                        continue;
                    }
                    match &val.val {
                        VmVal::Null => push_chunk(&mut out, "null", &mut fuel)?,
                        VmVal::Undefined => push_chunk(&mut out, "undefined", &mut fuel)?,
                        VmVal::Bool(true) => push_chunk(&mut out, "true", &mut fuel)?,
                        VmVal::Bool(false) => push_chunk(&mut out, "false", &mut fuel)?,
                        VmVal::Number(n) => {
                            let s = format_js_number(*n);
                            push_chunk(&mut out, &s, &mut fuel)?;
                        }
                        VmVal::Str(s) => push_chunk(&mut out, s, &mut fuel)?,
                        VmVal::Array(items) => {
                            let next_depth = depth.saturating_add(1);
                            if next_depth > max_depth && !items.is_empty() {
                                return Err("max_depth");
                            }
                            for (i, item) in items.iter().enumerate().rev() {
                                stack.push(StrFrame::Val {
                                    val: item,
                                    depth: next_depth,
                                    in_array: true,
                                });
                                if i > 0 {
                                    stack.push(StrFrame::Comma);
                                }
                            }
                        }
                        VmVal::Object(_) => push_chunk(&mut out, "[object Object]", &mut fuel)?,
                        VmVal::Closure(_) => push_chunk(&mut out, "[Function]", &mut fuel)?,
                        VmVal::Namespace(_) => {
                            push_chunk(&mut out, "[object Namespace]", &mut fuel)?;
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    pub fn to_js_string(&self) -> String {
        self.to_js_string_bounded(64 * 1024, MAX_AST_DEPTH, None)
            .unwrap_or_else(|_| "[truncated]".to_owned())
    }

    pub fn js_typeof(&self) -> &'static str {
        match &self.val {
            VmVal::Undefined => "undefined",
            VmVal::Null | VmVal::Array(_) | VmVal::Object(_) | VmVal::Namespace(_) => "object",
            VmVal::Bool(_) => "boolean",
            VmVal::Number(_) => "number",
            VmVal::Str(_) => "string",
            VmVal::Closure(_) => "function",
        }
    }

    pub fn strict_eq(&self, other: &Self) -> bool {
        match (&self.val, &other.val) {
            (VmVal::Null, VmVal::Null) | (VmVal::Undefined, VmVal::Undefined) => true,
            (VmVal::Bool(a), VmVal::Bool(b)) => a == b,
            (VmVal::Number(a), VmVal::Number(b)) => a == b,
            (VmVal::Str(a), VmVal::Str(b)) => a == b,
            (VmVal::Closure(a), VmVal::Closure(b)) => a == b,
            (VmVal::Namespace(a), VmVal::Namespace(b)) => a == b,
            _ => false,
        }
    }

    /// Approximate incremental heap footprint of this single value header (non-recursive).
    pub const fn shallow_bytes(&self) -> u64 {
        match &self.val {
            VmVal::Null | VmVal::Undefined | VmVal::Bool(_) | VmVal::Number(_) => 16,
            VmVal::Str(s) => 24u64.saturating_add(s.len() as u64),
            VmVal::Array(_) => 32,
            VmVal::Object(_) => 48,
            VmVal::Closure(_) | VmVal::Namespace(_) => 16,
        }
    }
}

/// Formats an IEEE-754 `f64` deterministically in standard JS style.
pub fn format_js_number(n: f64) -> String {
    if n.is_nan() {
        return "NaN".to_owned();
    }
    if n.is_infinite() {
        return if n.is_sign_positive() {
            "Infinity".to_owned()
        } else {
            "-Infinity".to_owned()
        };
    }
    if n == 0.0 {
        return "0".to_owned();
    }
    if n.fract() == 0.0 && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

/// Computes the exact JS UTF-16 code-unit length of a UTF-8 string.
pub fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// Slices a UTF-8 string using JS UTF-16 code-unit indices (supports negative offsets).
pub fn utf16_slice(s: &str, start: i64, end: Option<i64>) -> String {
    let total = utf16_len(s) as i64;
    let resolve = |idx: i64| -> usize {
        let r = if idx < 0 {
            (total + idx).max(0)
        } else {
            idx.min(total)
        };
        usize::try_from(r).unwrap_or(0)
    };
    let s_u16 = resolve(start);
    let e_u16 = end.map_or(total as usize, resolve);
    if s_u16 >= e_u16 {
        return String::new();
    }
    let mut cur = 0usize;
    let mut out = String::new();
    for ch in s.chars() {
        let w = ch.len_utf16();
        let next = cur + w;
        if cur >= s_u16 && next <= e_u16 {
            out.push(ch);
        } else if cur >= e_u16 {
            break;
        }
        cur = next;
    }
    out
}

/// Finds the first JS UTF-16 code-unit offset of `needle` at or after `from_u16`.
pub fn utf16_index_of(s: &str, needle: &str, from_u16: usize) -> i64 {
    let total = utf16_len(s);
    if from_u16 >= total {
        return if needle.is_empty() { total as i64 } else { -1 };
    }
    // Map UTF-16 offset `from_u16` to nearest UTF-8 byte boundary.
    let mut cur_u16 = 0usize;
    let mut byte_start = 0usize;
    for (bi, ch) in s.char_indices() {
        if cur_u16 >= from_u16 {
            byte_start = bi;
            break;
        }
        cur_u16 += ch.len_utf16();
        byte_start = bi + ch.len_utf8();
    }
    let Some(tail) = s.get(byte_start..) else {
        return -1;
    };
    let Some(found_rel) = tail.find(needle) else {
        return -1;
    };
    let prefix = &s[..byte_start + found_rel];
    prefix.encode_utf16().count() as i64
}

/// Appends secret-scrubbed log text into `log_buf` bounded by [`PTC_MAX_LOG_BYTES`].
pub fn append_log_scrubbed(log_buf: &mut Vec<u8>, args: &[TaggedVal]) -> u32 {
    if log_buf.len() >= PTC_MAX_LOG_BYTES {
        return 0;
    }
    let rem = PTC_MAX_LOG_BYTES.saturating_sub(log_buf.len());
    let line_cap = rem.saturating_add(256);
    let mut line = String::new();
    for (i, a) in args.iter().enumerate() {
        if line.len() >= line_cap {
            break;
        }
        if i > 0 {
            line.push(' ');
        }
        let avail = line_cap.saturating_sub(line.len());
        let piece = a
            .to_js_string_bounded(avail, MAX_AST_DEPTH, None)
            .unwrap_or_else(|_| "[truncated]".to_owned());
        line.push_str(&piece);
    }
    if line.len() > line_cap {
        let mut end = line_cap;
        while end > 0 && !line.is_char_boundary(end) {
            end -= 1;
        }
        line.truncate(end);
    }
    line.push('\n');
    let (scrubbed, hits) = LinearSecretMatcher::new().redact(&line);
    let bytes = scrubbed.as_bytes();
    let take = bytes.len().min(rem);
    // Avoid splitting a UTF-8 code point when truncating.
    let mut end = take;
    while end > 0 && !scrubbed.is_char_boundary(end) {
        end -= 1;
    }
    log_buf.extend_from_slice(&bytes[..end]);
    hits
}

/// Streaming iterative JSON parser with O(1) incremental heap and fuel accounting.
pub fn parse_json_metered(
    bytes: &[u8],
    origin: PtcOrigin,
    trust: TrustRank,
    heap: &mut HeapMeter,
    fuel: &mut FuelMeter,
) -> Result<TaggedVal, JsonParseErr> {
    let mut parser = JsonReader::new(bytes, origin, trust, heap, fuel);
    let val = parser.parse_value()?;
    parser.skip_ws();
    if parser.pos != bytes.len() {
        return Err(JsonParseErr::Syntax("trailing bytes after JSON value"));
    }
    Ok(val)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonParseErr {
    Syntax(&'static str),
    Budget(&'static str),
}

struct JsonReader<'a> {
    bytes: &'a [u8],
    pos: usize,
    origin: PtcOrigin,
    trust: TrustRank,
    heap: &'a mut HeapMeter,
    fuel: &'a mut FuelMeter,
}

impl<'a> JsonReader<'a> {
    fn new(
        bytes: &'a [u8],
        origin: PtcOrigin,
        trust: TrustRank,
        heap: &'a mut HeapMeter,
        fuel: &'a mut FuelMeter,
    ) -> Self {
        Self {
            bytes,
            pos: 0,
            origin,
            trust,
            heap,
            fuel,
        }
    }

    fn skip_ws(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn charge_alloc(&mut self, bytes: u64) -> Result<(), JsonParseErr> {
        self.heap.alloc(bytes).map_err(JsonParseErr::Budget)?;
        self.fuel.charge_bytes(bytes).map_err(JsonParseErr::Budget)
    }

    fn read_str(&mut self) -> Result<String, JsonParseErr> {
        if self.bytes.get(self.pos) != Some(&b'"') {
            return Err(JsonParseErr::Syntax("expected '\"'"));
        }
        self.pos += 1;
        let mut out = String::new();
        while let Some(&b) = self.bytes.get(self.pos) {
            self.pos += 1;
            if b == b'"' {
                self.charge_alloc(24u64.saturating_add(out.len() as u64))?;
                return Ok(out);
            }
            if b == b'\\' {
                let Some(&esc) = self.bytes.get(self.pos) else {
                    return Err(JsonParseErr::Syntax("truncated JSON escape"));
                };
                self.pos += 1;
                let ch = match esc {
                    b'"' => '"',
                    b'\\' => '\\',
                    b'/' => '/',
                    b'b' => '\u{0008}',
                    b'f' => '\u{000C}',
                    b'n' => '\n',
                    b'r' => '\r',
                    b't' => '\t',
                    b'u' => {
                        let code = self.read_hex4()?;
                        if (0xD800..=0xDBFF).contains(&code)
                            && self.bytes.get(self.pos..self.pos + 2) == Some(b"\\u")
                        {
                            self.pos += 2;
                            let low = self.read_hex4()?;
                            if (0xDC00..=0xDFFF).contains(&low) {
                                let combined = 0x10000
                                    + (((u32::from(code) - 0xD800) << 10)
                                        | (u32::from(low) - 0xDC00));
                                char::from_u32(combined).unwrap_or('\u{FFFD}')
                            } else {
                                '\u{FFFD}'
                            }
                        } else {
                            char::from_u32(u32::from(code)).unwrap_or('\u{FFFD}')
                        }
                    }
                    _ => return Err(JsonParseErr::Syntax("invalid JSON escape")),
                };
                out.push(ch);
            } else if b < 0x80 {
                if b < 0x20 {
                    return Err(JsonParseErr::Syntax(
                        "unescaped control byte in JSON string",
                    ));
                }
                out.push(b as char);
            } else {
                // Multi-byte UTF-8 sequence.
                self.pos -= 1;
                let rest = self
                    .bytes
                    .get(self.pos..)
                    .ok_or(JsonParseErr::Syntax("invalid UTF-8"))?;
                let ch = match std::str::from_utf8(rest) {
                    Ok(s) => s.chars().next(),
                    Err(e) => {
                        let valid = e.valid_up_to();
                        std::str::from_utf8(&rest[..valid])
                            .ok()
                            .and_then(|s| s.chars().next())
                    }
                }
                .ok_or(JsonParseErr::Syntax("invalid UTF-8 in JSON string"))?;
                self.pos += ch.len_utf8();
                out.push(ch);
            }
            if out.len() as u64 > self.heap.limit {
                return Err(JsonParseErr::Budget("heap_bytes"));
            }
        }
        Err(JsonParseErr::Syntax("unterminated JSON string"))
    }

    fn read_hex4(&mut self) -> Result<u16, JsonParseErr> {
        let slice = self
            .bytes
            .get(self.pos..self.pos + 4)
            .ok_or(JsonParseErr::Syntax("truncated \\uXXXX"))?;
        let s = std::str::from_utf8(slice).map_err(|_| JsonParseErr::Syntax("bad \\uXXXX"))?;
        self.pos += 4;
        u16::from_str_radix(s, 16).map_err(|_| JsonParseErr::Syntax("invalid hex in \\uXXXX"))
    }

    fn read_number(&mut self) -> Result<f64, JsonParseErr> {
        let start = self.pos;
        if self.bytes.get(self.pos) == Some(&b'-') {
            self.pos += 1;
        }
        while let Some(&b) = self.bytes.get(self.pos) {
            if b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| JsonParseErr::Syntax("invalid JSON number"))?;
        self.charge_alloc(16)?;
        s.parse::<f64>()
            .map_err(|_| JsonParseErr::Syntax("invalid JSON number"))
    }

    fn parse_value(&mut self) -> Result<TaggedVal, JsonParseErr> {
        enum Frame {
            Arr(Vec<TaggedVal>),
            Obj {
                map: BTreeMap<String, TaggedVal>,
                pending_key: Option<String>,
            },
        }
        let mut stack: Vec<Frame> = Vec::new();
        loop {
            if stack.len() > MAX_AST_DEPTH {
                return Err(JsonParseErr::Syntax("JSON nesting depth exceeds limit"));
            }
            self.skip_ws();
            let Some(&b) = self.bytes.get(self.pos) else {
                return Err(JsonParseErr::Syntax("unexpected EOF in JSON"));
            };

            let produced = match b {
                b'{' => {
                    self.pos += 1;
                    self.charge_alloc(48)?;
                    self.skip_ws();
                    if self.bytes.get(self.pos) == Some(&b'}') {
                        self.pos += 1;
                        TaggedVal::tagged(VmVal::Object(BTreeMap::new()), self.origin, self.trust)
                    } else {
                        let key = self.read_str()?;
                        self.skip_ws();
                        if self.bytes.get(self.pos) != Some(&b':') {
                            return Err(JsonParseErr::Syntax("expected ':' in JSON object"));
                        }
                        self.pos += 1;
                        stack.push(Frame::Obj {
                            map: BTreeMap::new(),
                            pending_key: Some(key),
                        });
                        continue;
                    }
                }
                b'[' => {
                    self.pos += 1;
                    self.charge_alloc(32)?;
                    self.skip_ws();
                    if self.bytes.get(self.pos) == Some(&b']') {
                        self.pos += 1;
                        TaggedVal::tagged(VmVal::Array(Vec::new()), self.origin, self.trust)
                    } else {
                        stack.push(Frame::Arr(Vec::new()));
                        continue;
                    }
                }
                b'"' => {
                    let s = self.read_str()?;
                    TaggedVal::tagged(VmVal::Str(s), self.origin, self.trust)
                }
                b't' => {
                    if self.bytes.get(self.pos..self.pos + 4) == Some(b"true") {
                        self.pos += 4;
                        self.charge_alloc(16)?;
                        TaggedVal::tagged(VmVal::Bool(true), self.origin, self.trust)
                    } else {
                        return Err(JsonParseErr::Syntax("invalid token"));
                    }
                }
                b'f' => {
                    if self.bytes.get(self.pos..self.pos + 5) == Some(b"false") {
                        self.pos += 5;
                        self.charge_alloc(16)?;
                        TaggedVal::tagged(VmVal::Bool(false), self.origin, self.trust)
                    } else {
                        return Err(JsonParseErr::Syntax("invalid token"));
                    }
                }
                b'n' => {
                    if self.bytes.get(self.pos..self.pos + 4) == Some(b"null") {
                        self.pos += 4;
                        self.charge_alloc(16)?;
                        TaggedVal::tagged(VmVal::Null, self.origin, self.trust)
                    } else {
                        return Err(JsonParseErr::Syntax("invalid token"));
                    }
                }
                b'-' | b'0'..=b'9' => {
                    let n = self.read_number()?;
                    TaggedVal::tagged(VmVal::Number(n), self.origin, self.trust)
                }
                _ => return Err(JsonParseErr::Syntax("unexpected byte in JSON")),
            };

            let mut cur = produced;
            loop {
                match stack.last_mut() {
                    None => return Ok(cur),
                    Some(Frame::Arr(items)) => {
                        items.push(cur);
                        self.skip_ws();
                        match self.bytes.get(self.pos) {
                            Some(b',') => {
                                self.pos += 1;
                                break;
                            }
                            Some(b']') => {
                                self.pos += 1;
                                let done = std::mem::take(items);
                                let _ = stack.pop();
                                cur =
                                    TaggedVal::tagged(VmVal::Array(done), self.origin, self.trust);
                            }
                            _ => return Err(JsonParseErr::Syntax("expected ',' or ']' in JSON")),
                        }
                    }
                    Some(Frame::Obj { map, pending_key }) => {
                        if let Some(k) = pending_key.take() {
                            map.insert(k, cur);
                        }
                        self.skip_ws();
                        match self.bytes.get(self.pos) {
                            Some(b',') => {
                                self.pos += 1;
                                self.skip_ws();
                                let key = self.read_str()?;
                                self.skip_ws();
                                if self.bytes.get(self.pos) != Some(&b':') {
                                    return Err(JsonParseErr::Syntax(
                                        "expected ':' in JSON object",
                                    ));
                                }
                                self.pos += 1;
                                *pending_key = Some(key);
                                break;
                            }
                            Some(b'}') => {
                                self.pos += 1;
                                let done = std::mem::take(map);
                                let _ = stack.pop();
                                cur =
                                    TaggedVal::tagged(VmVal::Object(done), self.origin, self.trust);
                            }
                            _ => return Err(JsonParseErr::Syntax("expected ',' or '}' in JSON")),
                        }
                    }
                }
            }
        }
    }
}

/// Iteratively converts a [`TaggedVal`] to `serde_json::Value` and aggregate `(origin, trust)`.
pub fn tagged_to_json_value(
    root: &TaggedVal,
    max_nodes: usize,
) -> Result<(Value, PtcOrigin, TrustRank), &'static str> {
    enum Frame<'a> {
        Arr {
            items: &'a [TaggedVal],
            next: usize,
            out: Vec<Value>,
        },
        Obj {
            entries: Vec<(&'a str, &'a TaggedVal)>,
            next: usize,
            out: Map<String, Value>,
        },
    }
    let mut stack: Vec<Frame<'_>> = Vec::new();
    let mut origin = root.origin;
    let mut trust = root.trust;
    let mut visited = 0usize;
    let mut cur = root;

    loop {
        if stack.len() > MAX_AST_DEPTH {
            return Err("max_depth");
        }
        visited += 1;
        if visited > max_nodes {
            return Err("heap_bytes");
        }
        origin = origin.join(cur.origin);
        trust = TaggedVal::join_trust(trust, cur.trust);

        let produced = match &cur.val {
            VmVal::Null | VmVal::Undefined | VmVal::Closure(_) | VmVal::Namespace(_) => Value::Null,
            VmVal::Bool(b) => Value::Bool(*b),
            VmVal::Number(n) => {
                if n.is_finite() && n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0 {
                    Value::Number(serde_json::Number::from(*n as i64))
                } else {
                    serde_json::Number::from_f64(*n).map_or(Value::Null, Value::Number)
                }
            }
            VmVal::Str(s) => Value::String(s.clone()),
            VmVal::Array(items) => {
                if items.is_empty() {
                    Value::Array(Vec::new())
                } else {
                    cur = &items[0];
                    stack.push(Frame::Arr {
                        items: items.as_slice(),
                        next: 1,
                        out: Vec::with_capacity(items.len()),
                    });
                    continue;
                }
            }
            VmVal::Object(map) => {
                if map.is_empty() {
                    Value::Object(Map::new())
                } else {
                    let entries: Vec<(&str, &TaggedVal)> =
                        map.iter().map(|(k, v)| (k.as_str(), v)).collect();
                    cur = entries[0].1;
                    stack.push(Frame::Obj {
                        entries,
                        next: 1,
                        out: Map::with_capacity(map.len()),
                    });
                    continue;
                }
            }
        };

        let mut val = produced;
        loop {
            match stack.last_mut() {
                None => return Ok((val, origin, trust)),
                Some(Frame::Arr { items, next, out }) => {
                    out.push(val);
                    if *next < items.len() {
                        cur = &items[*next];
                        *next += 1;
                        break;
                    }
                    let done = std::mem::take(out);
                    let _ = stack.pop();
                    val = Value::Array(done);
                }
                Some(Frame::Obj { entries, next, out }) => {
                    let k = entries[next.saturating_sub(1)].0.to_owned();
                    out.insert(k, val);
                    if *next < entries.len() {
                        cur = entries[*next].1;
                        *next += 1;
                        break;
                    }
                    let done = std::mem::take(out);
                    let _ = stack.pop();
                    val = Value::Object(done);
                }
            }
        }
    }
}

/// Deterministic merge sort for `TaggedVal` slices (stable, O(n log n)).
pub fn merge_sort_by<F>(items: &mut [TaggedVal], cmp: &mut F) -> Result<(), &'static str>
where
    F: FnMut(&TaggedVal, &TaggedVal) -> Result<std::cmp::Ordering, &'static str>,
{
    let n = items.len();
    if n <= 1 {
        return Ok(());
    }
    let mut width = 1usize;
    let mut buf: Vec<TaggedVal> = Vec::with_capacity(n);
    while width < n {
        buf.clear();
        let mut start = 0usize;
        while start < n {
            let mid = (start + width).min(n);
            let end = (start + width.saturating_mul(2)).min(n);
            let (mut i, mut j) = (start, mid);
            while i < mid && j < end {
                let ord = cmp(&items[i], &items[j])?;
                if ord != std::cmp::Ordering::Greater {
                    buf.push(items[i].clone());
                    i += 1;
                } else {
                    buf.push(items[j].clone());
                    j += 1;
                }
            }
            while i < mid {
                buf.push(items[i].clone());
                i += 1;
            }
            while j < end {
                buf.push(items[j].clone());
                j += 1;
            }
            start = end;
        }
        items.clone_from_slice(&buf);
        width = width.saturating_mul(2);
    }
    Ok(())
}

/// Splits a literal tool name into `(server_id, tool_name)` per `design/ptc.md`.
pub fn split_tool_name(raw: &str) -> (Option<String>, String) {
    if let Some(rest) = raw.strip_prefix("mcp:")
        && let Some((srv, tool)) = rest.split_once(':')
        && !srv.is_empty()
        && !tool.is_empty()
        && !srv.contains([':', '/', '\\'])
    {
        return (Some(srv.to_owned()), tool.to_owned());
    }
    if let Some((srv, tool)) = raw.split_once("__")
        && !srv.is_empty()
        && !tool.is_empty()
        && !srv.contains([':', '/', '\\'])
    {
        return (Some(srv.to_owned()), tool.to_owned());
    }
    (None, raw.to_owned())
}
