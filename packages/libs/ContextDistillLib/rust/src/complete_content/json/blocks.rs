//! The packed-table transform for multi-line JSON blocks.

use crate::complete_content::fences::fence_step;
use crate::complete_content::gated::gated;
use crate::complete_content::lines::{lines, trim};
use crate::complete_content::counter::Counter;
use super::table_legend::TABLE_LEGEND;
use super::encode::encode;
use super::ending::ending;
use super::parse::parse;
use super::unpack::unpack;

fn block_end(source: &str, start: usize) -> Option<usize> {
    let mut stack = Vec::new();
    let mut quoted = false;
    let mut escaped = false;
    for (i, b) in source.bytes().enumerate().skip(start) {
        if quoted {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                quoted = false;
            }
        } else {
            match b {
                b'"' => quoted = true,
                b'{' | b'[' => stack.push(b),
                b'}' | b']' => {
                    if stack.pop() != Some(if b == b'}' { b'{' } else { b'[' }) {
                        return None;
                    }
                    if stack.is_empty() {
                        return Some(i + 1);
                    }
                }
                _ => {}
            }
        }
    }
    None
}

pub(in crate::complete_content) fn blocks(source: &str, count: &Counter<'_>) -> String {
    let ls = lines(source);
    let mut offsets = Vec::new();
    let mut cursor = 0;
    for l in &ls {
        offsets.push(cursor);
        cursor += l.len();
    }
    let mut out = String::new();
    let mut fence = None;
    let mut i = 0;
    while i < ls.len() {
        let line = ls[i];
        let marker = fence_step(line, 1, &mut fence);
        let stripped = line.trim_start_matches([' ', '\t']);
        if marker || fence.is_some() || !stripped.starts_with(['{', '[']) {
            out.push_str(line);
            i += 1;
            continue;
        }
        let start = offsets[i] + line.len() - stripped.len();
        let Some(end) = block_end(source, start) else {
            out.push_str(&source[offsets[i]..]);
            break;
        };
        let mut j = i + 1;
        while j < ls.len() && offsets[j] < end {
            j += 1;
        }
        let boundary = if j < ls.len() {
            offsets[j]
        } else {
            source.len()
        };
        let original = &source[offsets[i]..boundary];
        let candidate = if !trim(&source[end..boundary]).is_empty() {
            None
        } else {
            parse(&source[start..end]).and_then(|v| {
                let e = encode(&v)?;
                if unpack(&e)? != v {
                    return None;
                }
                Some(format!(
                    "{}{}{}",
                    if e != v { TABLE_LEGEND } else { "" },
                    e.dump(),
                    ending(original)
                ))
            })
        };
        if let Some(c) = candidate {
            if count(&c) < count(original) {
                out.push_str(&c);
            } else {
                out.push_str(original);
            }
        } else {
            out.push_str(original);
        }
        i = j;
    }
    gated(source, out, count)
}
