// scan: the lexical pre-pass over a job file's JSON (nesting bound, NFC-equal keys, `-0` paths).

use std::borrow::Cow;
use std::collections::HashMap;

use unicode_normalization::UnicodeNormalization;

use super::{decode_key, string_body, Member, WireScan};

/// One open container while scanning.
enum Frame {
    Object {
        /// Each key seen so far, by its NFC form, as first written (decoded).
        keys: HashMap<String, String>,
        /// The current member's key.
        key: String,
        /// The current member repeats an earlier key, so no reader visits
        /// its value.
        shadowed: bool,
        /// The next string is a key.
        expect_key: bool,
    },
    Array {
        index: usize,
    },
}

/// One linear lexical pass over a JSON text, before serde_json reads it.
/// Refuses a text nested deeper than `limit` (the root counting 1) and an
/// object with two keys equal under NFC but not code-point equal; records the
/// paths of integer-written `-0` (`WireScan`) when `record` is set: only the
/// extensions reader rewrites them, so a whole-file scan records nothing.
/// Keys are compared after
/// unescaping, as the readers compare them; a lone surrogate escape in a key
/// stands as U+FFFD. Grammar is not checked here: a
/// malformed text is left to serde_json to refuse, and nothing here panics or
/// backtracks on it. Each key is decoded and hashed once, and normalised only
/// when it is not ASCII (an ASCII string is its own NFC form).
pub(crate) fn scan(bytes: &[u8], limit: usize, record: bool) -> Result<WireScan, serde_json::Error> {
    use serde::de::Error;
    let n = bytes.len();
    let mut i = 0usize;
    let mut frames: Vec<Frame> = Vec::new();
    // The path node of each open frame's current member, once a recorded
    // `-0` needed it. Only the top frame's member ever changes (a deeper
    // frame is closed first), so a set entry implies every entry below it is
    // set, and a change clears the top entry alone.
    let mut frame_nodes: Vec<Option<usize>> = Vec::new();
    let mut out = WireScan::default();
    while i < n {
        match bytes[i] {
            b'{' | b'[' => {
                if frames.len() >= limit {
                    return Err(serde_json::Error::custom(format!("nested deeper than {limit}")));
                }
                frames.push(if bytes[i] == b'{' {
                    Frame::Object { keys: HashMap::new(), key: String::new(), shadowed: false, expect_key: true }
                } else {
                    Frame::Array { index: 0 }
                });
                frame_nodes.push(None);
                i += 1;
            }
            b'}' | b']' => {
                frames.pop();
                frame_nodes.pop();
                i += 1;
            }
            b',' => {
                match frames.last_mut() {
                    Some(Frame::Array { index }) => {
                        *index += 1;
                        if let Some(node) = frame_nodes.last_mut() {
                            *node = None;
                        }
                    }
                    Some(Frame::Object { expect_key, .. }) => *expect_key = true,
                    None => {}
                }
                i += 1;
            }
            b'"' => {
                let (body, end) = string_body(bytes, i);
                if let Some(Frame::Object { keys, key, shadowed, expect_key }) = frames.last_mut() {
                    if *expect_key {
                        let written = decode_key(body);
                        let form: Cow<str> = if written.is_ascii() {
                            Cow::Borrowed(written.as_str())
                        } else {
                            Cow::Owned(written.nfc().collect())
                        };
                        match keys.get(form.as_ref()) {
                            Some(first) if *first != written => {
                                return Err(serde_json::Error::custom(
                                    "two keys of one object are equal under Unicode normalisation"));
                            }
                            Some(_) => *shadowed = true,
                            None => {
                                keys.insert(form.into_owned(), written.clone());
                                *shadowed = false;
                            }
                        }
                        *key = written;
                        *expect_key = false;
                        if let Some(node) = frame_nodes.last_mut() {
                            *node = None;
                        }
                    }
                }
                i = end;
            }
            b'-' | b'0'..=b'9' => {
                let start = i;
                i += 1;
                while i < n && matches!(bytes[i], b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-') {
                    i += 1;
                }
                if record && &bytes[start..i] == b"-0"
                    && !frames.iter().any(|f| matches!(f, Frame::Object { shadowed: true, .. }))
                {
                    // Make the missing path nodes, deepest set entry upward;
                    // each member's node is made once.
                    let first_missing = frame_nodes.iter().position(Option::is_none).unwrap_or(frame_nodes.len());
                    for depth in first_missing..frames.len() {
                        let parent = if depth == 0 { None } else { frame_nodes[depth - 1] };
                        let member = match &frames[depth] {
                            Frame::Object { key, .. } => Member::Key(key.clone()),
                            Frame::Array { index } => Member::Index(*index),
                        };
                        out.nodes.push((parent, member));
                        frame_nodes[depth] = Some(out.nodes.len() - 1);
                    }
                    if let Some(Some(leaf)) = frame_nodes.last() {
                        out.integer_negative_zeros.push(*leaf);
                    }
                }
            }
            _ => i += 1,
        }
    }
    Ok(out)
}
