//! Reference-tag and linked-id parsing shared by the reference transforms.

use super::decimal::decimal_prefix;

pub(super) fn ref_tag<'a>(line: &'a str, kind: &str) -> Option<(&'a str, &'a str)> {
    let tail = line.strip_prefix("[[TSREF:")?;
    let n = decimal_prefix(tail);
    if n == 0 {
        return None;
    }
    let rest = tail[n..].strip_prefix(kind)?;
    Some((&tail[..n], rest))
}

pub(super) fn linked_id(value: &str) -> Option<&str> {
    let rest = value.strip_prefix("- [[")?;
    let n = rest.bytes().take_while(|c| c.is_ascii_digit()).count();
    if n == 0 {
        return None;
    }
    let suffix = rest[n..].strip_prefix('-')?;
    let end = suffix.find("]]")?;
    if end == 0 || suffix[..end].contains([']', '\n']) {
        return None;
    }
    Some(&rest[..n])
}
