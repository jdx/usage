//! Compact string-table spans and compile-time/runtime packing helpers.
//!
//! Every derived command struct packs its string literals into one `"\0"`-prefixed UTF-8
//! string (`&'a str`) and stores 6-byte [`StrSpan`] offsets inside its flag and argument
//! tables instead of 16-byte fat pointers. That shrinks each entry and removes PIE relative
//! relocations from position-independent binaries.
//!
//! Offset `0` is reserved as absent (`None` for a single string, empty for a list). Because
//! every real table begins with a sentinel `"\0"` byte, a present empty string (`Some("")` or
//! `default = [""]`) has `offset >= 1, len == 0` and remains distinct from absent.

use std::collections::HashMap;

/// A 6-byte `(offset: u32, len: u16)` span into a `"\0"`-prefixed UTF-8 string table.
///
/// Stored as `[u8; 6]` (alignment 1) so structs packing multiple spans pay zero inter-field
/// alignment padding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct StrSpan([u8; 6]);

impl StrSpan {
    /// Absent value (`None` for a single string, empty for a string list).
    pub const NONE: Self = Self([0; 6]);

    /// Construct a span from a 1-based byte offset and byte length.
    pub const fn new(offset: u32, len: u16) -> Self {
        let o = offset.to_le_bytes();
        let l = len.to_le_bytes();
        Self([o[0], o[1], o[2], o[3], l[0], l[1]])
    }

    /// Construct a span from `usize` values, panicking at compile time if either overflows.
    #[doc(hidden)]
    pub const fn from_usize(offset: usize, len: usize) -> Self {
        assert!(offset <= u32::MAX as usize, "string table exceeds 4 GiB");
        assert!(len <= u16::MAX as usize, "string entry exceeds 65535 bytes");
        Self::new(offset as u32, len as u16)
    }

    /// Whether this span is absent (`offset == 0`).
    #[inline]
    pub const fn is_none(self) -> bool {
        self.offset() == 0
    }

    /// Whether this span is present (`offset != 0`).
    #[inline]
    pub const fn is_some(self) -> bool {
        self.offset() != 0
    }

    /// Starting byte offset into the string table (`0` when absent).
    #[inline]
    pub const fn offset(self) -> usize {
        u32::from_le_bytes([self.0[0], self.0[1], self.0[2], self.0[3]]) as usize
    }

    /// Byte length of the slice.
    #[inline]
    pub const fn len(self) -> usize {
        u16::from_le_bytes([self.0[4], self.0[5]]) as usize
    }

    /// Whether the slice has length 0.
    #[inline]
    pub const fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// Resolve a single string from `table`, or `None` when absent.
    #[inline]
    pub fn get(self, table: &str) -> Option<&str> {
        if self.is_none() {
            return None;
        }
        let start = self.offset();
        let end = start + self.len();
        table.get(start..end)
    }

    /// Resolve a byte slice from a UTF-8 `table`, or `None` when absent.
    #[inline]
    pub fn bytes(self, table: &str) -> Option<&[u8]> {
        self.bytes_from(table.as_bytes())
    }

    /// Resolve a raw byte slice from a byte `table`, or `None` when absent.
    #[inline]
    pub fn bytes_from(self, table: &[u8]) -> Option<&[u8]> {
        if self.is_none() {
            return None;
        }
        let start = self.offset();
        let end = start + self.len();
        table.get(start..end)
    }

    /// Resolve a length-prefixed list of strings from `table`.
    #[inline]
    pub fn list<'a>(self, table: &'a str) -> StrList<'a> {
        StrList {
            rest: self.get(table).filter(|s| !s.is_empty()),
        }
    }

    /// Const check: whether a length-prefixed list span contains `"--"` + item == `selector`.
    #[cfg(feature = "spec")]
    pub(crate) const fn const_list_matches_long_selector(
        self,
        table: &str,
        selector: &[u8],
    ) -> bool {
        if self.is_none() || selector.len() <= 2 || selector[0] != b'-' || selector[1] != b'-' {
            return false;
        }
        let bytes = table.as_bytes();
        let mut at = self.offset();
        let end = at + self.len();
        if end > bytes.len() {
            return false;
        }
        while at < end {
            let (item_len, start) = const_read_list_len(bytes, at);
            let item_end = start + item_len;
            if item_end > end {
                return false;
            }
            if const_long_selector_eq(selector, bytes, start, item_end) {
                return true;
            }
            at = item_end;
        }
        false
    }

    /// Const check: whether a single-string span matches `"--"` + span == `selector`.
    #[cfg(feature = "spec")]
    pub(crate) const fn const_matches_long_selector(self, table: &str, selector: &[u8]) -> bool {
        if self.is_none() || selector.len() <= 2 || selector[0] != b'-' || selector[1] != b'-' {
            return false;
        }
        let bytes = table.as_bytes();
        let start = self.offset();
        let end = start + self.len();
        if end > bytes.len() {
            return false;
        }
        const_long_selector_eq(selector, bytes, start, end)
    }

    /// Const check: whether any item in `self` (a length-prefixed list) equals any item in `other`.
    pub(crate) const fn const_list_overlaps(
        self,
        table_a: &str,
        other: StrSpan,
        table_b: &str,
    ) -> bool {
        if self.is_none() || other.is_none() {
            return false;
        }
        let bytes_a = table_a.as_bytes();
        let bytes_b = table_b.as_bytes();
        let mut at_a = self.offset();
        let end_a = at_a + self.len();
        let start_b_all = other.offset();
        let end_b_all = start_b_all + other.len();
        if end_a > bytes_a.len() || end_b_all > bytes_b.len() {
            return false;
        }
        while at_a < end_a {
            let (len_a, start_a) = const_read_list_len(bytes_a, at_a);
            let item_end_a = start_a + len_a;
            if item_end_a > end_a {
                return false;
            }
            let mut at_b = start_b_all;
            while at_b < end_b_all {
                let (len_b, start_b) = const_read_list_len(bytes_b, at_b);
                let item_end_b = start_b + len_b;
                if item_end_b > end_b_all {
                    return false;
                }
                if const_ranges_eq(bytes_a, start_a, item_end_a, bytes_b, start_b, item_end_b) {
                    return true;
                }
                at_b = item_end_b;
            }
            at_a = item_end_a;
        }
        false
    }

    /// Const check: whether any item in `self` (a length-prefixed list) equals single span `other`.
    pub(crate) const fn const_list_contains_span(
        self,
        table_a: &str,
        other: StrSpan,
        table_b: &str,
    ) -> bool {
        if self.is_none() || other.is_none() {
            return false;
        }
        let bytes_a = table_a.as_bytes();
        let bytes_b = table_b.as_bytes();
        let mut at_a = self.offset();
        let end_a = at_a + self.len();
        let start_b = other.offset();
        let end_b = start_b + other.len();
        if end_a > bytes_a.len() || end_b > bytes_b.len() {
            return false;
        }
        while at_a < end_a {
            let (len_a, start_a) = const_read_list_len(bytes_a, at_a);
            let item_end_a = start_a + len_a;
            if item_end_a > end_a {
                return false;
            }
            if const_ranges_eq(bytes_a, start_a, item_end_a, bytes_b, start_b, end_b) {
                return true;
            }
            at_a = item_end_a;
        }
        false
    }

    /// Const check: whether two single-string spans are equal.
    pub(crate) const fn const_span_eq(self, table_a: &str, other: StrSpan, table_b: &str) -> bool {
        if self.is_none() || other.is_none() {
            return false;
        }
        let bytes_a = table_a.as_bytes();
        let bytes_b = table_b.as_bytes();
        let start_a = self.offset();
        let end_a = start_a + self.len();
        let start_b = other.offset();
        let end_b = start_b + other.len();
        if end_a > bytes_a.len() || end_b > bytes_b.len() {
            return false;
        }
        const_ranges_eq(bytes_a, start_a, end_a, bytes_b, start_b, end_b)
    }

    /// Const check: whether any byte in `self` appears in `other` (for short flag overlap).
    pub(crate) const fn const_bytes_overlap(
        self,
        bytes_a: &[u8],
        other: StrSpan,
        bytes_b: &[u8],
    ) -> bool {
        if self.is_none() || other.is_none() {
            return false;
        }
        let start_a = self.offset();
        let end_a = start_a + self.len();
        let start_b = other.offset();
        let end_b = start_b + other.len();
        if end_a > bytes_a.len() || end_b > bytes_b.len() {
            return false;
        }
        let mut i = start_a;
        while i < end_a {
            let mut j = start_b;
            while j < end_b {
                if bytes_a[i] == bytes_b[j] {
                    return true;
                }
                j += 1;
            }
            i += 1;
        }
        false
    }

    /// Const check: whether `byte` appears in `self`.
    #[cfg(feature = "spec")]
    pub(crate) const fn const_contains_byte(self, bytes: &[u8], byte: u8) -> bool {
        if self.is_none() {
            return false;
        }
        let start = self.offset();
        let end = start + self.len();
        if end > bytes.len() {
            return false;
        }
        let mut i = start;
        while i < end {
            if bytes[i] == byte {
                return true;
            }
            i += 1;
        }
        false
    }
}

const fn const_ranges_eq(
    a: &[u8],
    start_a: usize,
    end_a: usize,
    b: &[u8],
    start_b: usize,
    end_b: usize,
) -> bool {
    let len = end_a - start_a;
    if len != end_b - start_b {
        return false;
    }
    let mut i = 0;
    while i < len {
        if a[start_a + i] != b[start_b + i] {
            return false;
        }
        i += 1;
    }
    true
}

#[cfg(feature = "spec")]
const fn const_long_selector_eq(selector: &[u8], bytes: &[u8], start: usize, end: usize) -> bool {
    let len = end - start;
    if selector.len() != len + 2 {
        return false;
    }
    let mut i = 0;
    while i < len {
        if selector[i + 2] != bytes[start + i] {
            return false;
        }
        i += 1;
    }
    true
}

/// Encode a `StrList` item byte length (`0..=u16::MAX`) as a valid Unicode scalar value,
/// skipping the UTF-16 surrogate gap (`0xD800..=0xDFFF`).
///
/// Lengths `< 128` encode to a single ASCII byte; longer items encode to 2–4 UTF-8 bytes so
/// the entire string table stays valid UTF-8 with zero `unsafe` while preserving embedded
/// `'\0'` bytes and distinguishing `[""]` from `[]`.
const fn list_len_code(len: usize) -> u32 {
    assert!(
        len <= u16::MAX as usize,
        "string list item exceeds 65535 bytes"
    );
    let code = if len >= 0xD800 { len + 0x800 } else { len };
    code as u32
}

const fn const_list_len_bytes(len: usize) -> usize {
    let code = list_len_code(len);
    if code < 0x80 {
        1
    } else if code < 0x800 {
        2
    } else if code < 0x10000 {
        3
    } else {
        4
    }
}

const fn const_write_list_len(buf: &mut [u8], at: usize, len: usize) -> usize {
    let code = list_len_code(len);
    if code < 0x80 {
        buf[at] = code as u8;
        at + 1
    } else if code < 0x800 {
        buf[at] = 0xC0 | ((code >> 6) as u8);
        buf[at + 1] = 0x80 | ((code & 0x3F) as u8);
        at + 2
    } else if code < 0x10000 {
        buf[at] = 0xE0 | ((code >> 12) as u8);
        buf[at + 1] = 0x80 | (((code >> 6) & 0x3F) as u8);
        buf[at + 2] = 0x80 | ((code & 0x3F) as u8);
        at + 3
    } else {
        buf[at] = 0xF0 | ((code >> 18) as u8);
        buf[at + 1] = 0x80 | (((code >> 12) & 0x3F) as u8);
        buf[at + 2] = 0x80 | (((code >> 6) & 0x3F) as u8);
        buf[at + 3] = 0x80 | ((code & 0x3F) as u8);
        at + 4
    }
}

const fn const_read_list_len(bytes: &[u8], at: usize) -> (usize, usize) {
    let b0 = bytes[at] as u32;
    let (code, next) = if b0 < 0x80 {
        (b0, at + 1)
    } else if (b0 & 0xE0) == 0xC0 {
        let b1 = (bytes[at + 1] & 0x3F) as u32;
        (((b0 & 0x1F) << 6) | b1, at + 2)
    } else if (b0 & 0xF0) == 0xE0 {
        let b1 = (bytes[at + 1] & 0x3F) as u32;
        let b2 = (bytes[at + 2] & 0x3F) as u32;
        (((b0 & 0x0F) << 12) | (b1 << 6) | b2, at + 3)
    } else {
        let b1 = (bytes[at + 1] & 0x3F) as u32;
        let b2 = (bytes[at + 2] & 0x3F) as u32;
        let b3 = (bytes[at + 3] & 0x3F) as u32;
        (((b0 & 0x07) << 18) | (b1 << 12) | (b2 << 6) | b3, at + 4)
    };
    let len = if code >= 0xE000 { code - 0x800 } else { code };
    (len as usize, next)
}

/// Iterator over a length-prefixed list of strings stored inside a string table.
#[derive(Clone, Copy, Debug)]
pub struct StrList<'a> {
    rest: Option<&'a str>,
}

impl<'a> StrList<'a> {
    /// An empty list.
    pub const EMPTY: Self = Self { rest: None };

    /// Whether the list contains no items.
    #[inline]
    pub const fn is_empty(self) -> bool {
        self.rest.is_none()
    }

    /// The first item, without consuming the iterator.
    #[inline]
    pub fn first(mut self) -> Option<&'a str> {
        self.next()
    }

    /// Number of items in this list.
    #[inline]
    pub fn len(self) -> usize {
        self.count()
    }

    /// Whether any item equals `needle`.
    #[inline]
    pub fn contains(mut self, needle: &str) -> bool {
        self.any(|item| item == needle)
    }

    /// Whether any item's bytes equal `needle`.
    #[inline]
    pub fn contains_bytes(mut self, needle: &[u8]) -> bool {
        self.any(|item| item.as_bytes() == needle)
    }

    /// Collect into a `Vec<&'a str>` (cold paths and tests).
    pub fn to_vec(self) -> Vec<&'a str> {
        self.collect()
    }
}

impl<'a> Iterator for StrList<'a> {
    type Item = &'a str;

    #[inline]
    fn next(&mut self) -> Option<&'a str> {
        let s = self.rest?;
        let mut chars = s.chars();
        let c = chars.next()?;
        let code = c as u32;
        let len = (if code >= 0xE000 { code - 0x800 } else { code }) as usize;
        let after_len = chars.as_str();
        let (head, tail) = after_len.split_at(len);
        self.rest = if tail.is_empty() { None } else { Some(tail) };
        Some(head)
    }
}

impl PartialEq for StrList<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.rest == other.rest
    }
}

impl Eq for StrList<'_> {}

/// Runtime builder for constructing a `"\0"`-prefixed string table with deduplication.
///
/// Used by dynamic table builders (such as conformance harnesses and cold-path view
/// projections); derived CLIs pack their string tables at macro-expansion time instead.
#[derive(Debug, Clone)]
pub struct StrTableBuilder {
    buf: String,
    seen: HashMap<String, StrSpan>,
}

impl Default for StrTableBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl StrTableBuilder {
    /// Start a new empty string table (pre-seeded with the sentinel `"\0"` byte at offset 0).
    pub fn new() -> Self {
        Self {
            buf: String::from("\0"),
            seen: HashMap::new(),
        }
    }

    /// Intern a single string and return its [`StrSpan`].
    pub fn push(&mut self, value: &str) -> StrSpan {
        if let Some(&span) = self.seen.get(value) {
            return span;
        }
        let offset = self.buf.len();
        self.buf.push_str(value);
        let span = StrSpan::from_usize(offset, value.len());
        self.seen.insert(value.to_string(), span);
        span
    }

    /// Intern an optional string (`None` returns [`StrSpan::NONE`]).
    pub fn push_opt(&mut self, value: Option<&str>) -> StrSpan {
        match value {
            Some(s) => self.push(s),
            None => StrSpan::NONE,
        }
    }

    /// Intern an ASCII/UTF-8 byte slice (empty returns [`StrSpan::NONE`]).
    pub fn push_bytes(&mut self, bytes: &[u8]) -> StrSpan {
        if bytes.is_empty() {
            return StrSpan::NONE;
        }
        let s = core::str::from_utf8(bytes).expect("table bytes must be UTF-8");
        self.push(s)
    }

    /// Intern an optional UTF-8 byte slice (`None` returns [`StrSpan::NONE`]).
    pub fn push_opt_bytes(&mut self, bytes: Option<&[u8]>) -> StrSpan {
        match bytes {
            Some(b) => {
                let s = core::str::from_utf8(b).expect("table bytes must be UTF-8");
                self.push(s)
            }
            None => StrSpan::NONE,
        }
    }

    /// Intern a list of strings with UTF-8 length prefixes (empty slice returns [`StrSpan::NONE`]).
    pub fn push_list<S: AsRef<str>>(&mut self, items: &[S]) -> StrSpan {
        if items.is_empty() {
            return StrSpan::NONE;
        }
        let mut encoded = String::new();
        for item in items {
            let s = item.as_ref();
            encoded.push(char::from_u32(list_len_code(s.len())).expect("valid Unicode scalar"));
            encoded.push_str(s);
        }
        self.push(&encoded)
    }

    /// Finish building and return the backing string.
    pub fn finish(self) -> String {
        self.buf
    }
}

/// Runtime builder for constructing a `0`-prefixed arbitrary byte table with deduplication.
#[derive(Debug, Clone)]
pub struct ByteTableBuilder {
    buf: Vec<u8>,
    seen: HashMap<Vec<u8>, StrSpan>,
}

impl Default for ByteTableBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl ByteTableBuilder {
    /// Start a new empty byte table (pre-seeded with the sentinel `0` byte at offset 0).
    pub fn new() -> Self {
        Self {
            buf: vec![0],
            seen: HashMap::new(),
        }
    }

    /// Intern a byte slice (empty returns [`StrSpan::NONE`]).
    pub fn push(&mut self, bytes: &[u8]) -> StrSpan {
        if bytes.is_empty() {
            return StrSpan::NONE;
        }
        self.push_non_absent(bytes)
    }

    /// Intern an optional byte slice (`None` returns [`StrSpan::NONE`], `Some(&[])` stays present).
    pub fn push_opt(&mut self, bytes: Option<&[u8]>) -> StrSpan {
        match bytes {
            Some(b) => self.push_non_absent(b),
            None => StrSpan::NONE,
        }
    }

    fn push_non_absent(&mut self, bytes: &[u8]) -> StrSpan {
        if let Some(&span) = self.seen.get(bytes) {
            return span;
        }
        let offset = self.buf.len();
        self.buf.extend_from_slice(bytes);
        let span = StrSpan::from_usize(offset, bytes.len());
        self.seen.insert(bytes.to_vec(), span);
        span
    }

    /// Finish building and return the backing byte vector.
    pub fn finish(self) -> Vec<u8> {
        self.buf
    }
}

/// Const helper for compile-time packing in `flag_table!` / `arg_table!` / `*_meta_table!` macros.
#[doc(hidden)]
pub const fn __const_copy_bytes(buf: &mut [u8], mut at: usize, src: &[u8]) -> usize {
    let mut i = 0;
    while i < src.len() {
        buf[at] = src[i];
        at += 1;
        i += 1;
    }
    at
}

/// Const helper computing the byte length of a length-prefixed list of string slices.
#[doc(hidden)]
pub const fn __const_list_len(items: &[&str]) -> usize {
    if items.is_empty() {
        return 0;
    }
    let mut len = 0;
    let mut i = 0;
    while i < items.len() {
        len += const_list_len_bytes(items[i].len()) + items[i].len();
        i += 1;
    }
    len
}

/// Const helper writing a length-prefixed list of string slices into `buf` at `at`.
#[doc(hidden)]
pub const fn __const_copy_list(buf: &mut [u8], mut at: usize, items: &[&str]) -> (StrSpan, usize) {
    if items.is_empty() {
        return (StrSpan::NONE, at);
    }
    let start = at;
    let mut i = 0;
    while i < items.len() {
        at = const_write_list_len(buf, at, items[i].len());
        at = __const_copy_bytes(buf, at, items[i].as_bytes());
        i += 1;
    }
    (StrSpan::from_usize(start, at - start), at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn str_list_preserves_embedded_nul_empty_items_and_long_items() {
        let long = "x".repeat(200);
        let mut builder = StrTableBuilder::new();
        let empty_list = builder.push_list::<&str>(&[]);
        let single_empty = builder.push_list(&[""]);
        let with_nul = builder.push_list(&["a\0b"]);
        let mixed = builder.push_list(&["a\0b", "", long.as_str(), "λ\0μ"]);
        let table = builder.finish();

        assert!(empty_list.list(&table).is_empty());
        assert_eq!(empty_list.list(&table).to_vec(), Vec::<&str>::new());
        assert_eq!(single_empty.list(&table).to_vec(), vec![""]);
        assert_eq!(with_nul.list(&table).to_vec(), vec!["a\0b"]);
        assert_eq!(
            mixed.list(&table).to_vec(),
            vec!["a\0b", "", long.as_str(), "λ\0μ"]
        );
    }

    #[test]
    fn const_list_helpers_round_trip_and_match() {
        const ITEMS: &[&str] = &["alpha", "a\0b", "beta"];
        const LEN: usize = 1 + __const_list_len(ITEMS) + "beta".len();
        const PACKED: ([u8; LEN], StrSpan, StrSpan) = {
            let mut buf = [0u8; LEN];
            let (list_span, at) = __const_copy_list(&mut buf, 1, ITEMS);
            let beta_start = at;
            let at = __const_copy_bytes(&mut buf, at, b"beta");
            let _ = at;
            (buf, list_span, StrSpan::from_usize(beta_start, 4))
        };
        let table = core::str::from_utf8(&PACKED.0).expect("valid UTF-8");
        assert_eq!(PACKED.1.list(table).to_vec(), vec!["alpha", "a\0b", "beta"]);
        assert!(PACKED.1.const_list_contains_span(table, PACKED.2, table));
        assert!(PACKED.1.const_list_overlaps(table, PACKED.1, table));
        #[cfg(feature = "spec")]
        assert!(PACKED.1.const_list_matches_long_selector(table, b"--alpha"));
    }
}
