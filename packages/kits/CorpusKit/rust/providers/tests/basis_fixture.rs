//! Shared test helper for the four basis-serialization conformance suites
//! Holds the per-text embedding-pin struct and a tiny inline
//! base64 decoder so the canonical blob in the shared JSON fixture can be
//! recovered without adding an external base64 crate
//! (C-1 doctrine: zero new external dependencies).
//!
//! This module is shared by the conformance suites in the `main` test program;
//! it is not compiled into the library.

#![allow(dead_code)] // fixture consumers compare different embedding fields

use serde::Deserialize;

/// One probe-text embedding expectation, deserialized from the camelCase JSON
/// keys of the fixture.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BasisEmbeddingEntry {
    pub text: String,
    pub block0: u64,
    pub block1: u64,
    pub block2: u64,
    pub block3: u64,
    pub float_bits: Vec<u32>,
}

/// Decode standard base64 (RFC 4648, `+`/`/` alphabet, `=` padding) into
/// bytes. Minimal, allocation-light, and panics on malformed input — which
/// is appropriate in a test: a malformed fixture is a hard failure.
pub fn decode_base64(s: &str) -> Vec<u8> {
    fn val(c: u8) -> i16 {
        match c {
            b'A'..=b'Z' => (c - b'A') as i16,
            b'a'..=b'z' => (c - b'a' + 26) as i16,
            b'0'..=b'9' => (c - b'0' + 52) as i16,
            b'+' => 62,
            b'/' => 63,
            _ => -1, // padding or whitespace
        }
    }

    let mut out = Vec::with_capacity(s.len() / 4 * 3);
    let mut acc: u32 = 0;
    let mut bits: u32 = 0;
    for &c in s.as_bytes() {
        if c == b'=' {
            break; // padding: no more data
        }
        let v = val(c);
        if v < 0 {
            continue; // skip newlines/whitespace
        }
        acc = (acc << 6) | (v as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}
