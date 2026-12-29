//! The clock-time transform.

use super::counter::Counter;
use super::decimal::decimal_ascii;
use super::gated::gated;
use super::lines::{lines, trim};

fn multiply_add_decimal(s: &str, multiplier: u32, addition: u32) -> String {
    let mut carry = addition;
    let mut digits = Vec::new();
    for b in s.bytes().rev() {
        let n = (b - b'0') as u32 * multiplier + carry;
        digits.push(b'0' + (n % 10) as u8);
        carry = n / 10;
    }
    while carry > 0 {
        digits.push(b'0' + (carry % 10) as u8);
        carry /= 10;
    }
    while digits.len() > 1 && digits.last() == Some(&b'0') {
        digits.pop();
    }
    digits.reverse();
    String::from_utf8(digits).unwrap()
}

pub(super) fn clocks(source: &str, count: &Counter<'_>) -> String {
    let mut offset = 0;
    let mut marker_end = None;
    for line in source.split_inclusive('\n') {
        let raw = line.strip_suffix('\n').unwrap_or(line);
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if raw.trim_end_matches([' ', '\t']) == "## Transcript" {
            marker_end = Some(offset + line.strip_suffix('\n').unwrap_or(line).len());
            break;
        }
        offset += line.len();
    }
    let Some(end) = marker_end else {
        return source.into();
    };
    let mut rendered = String::new();
    let mut previous = String::new();
    let mut edits = 0;
    for line in lines(&source[end..]) {
        if trim(line).is_empty() {
            rendered.push_str(line);
            continue;
        }
        let Some(close) = line.find("] ") else {
            return source.into();
        };
        if !line.starts_with('[') {
            return source.into();
        }
        let fields: Vec<_> = line[1..close].split(':').collect();
        if !(fields.len() == 2 || fields.len() == 3)
            || fields[0].chars().count() < 2
            || fields[1..].iter().any(|s| s.chars().count() != 2)
        {
            return source.into();
        }
        let Some(nums) = fields
            .iter()
            .map(|s| decimal_ascii(s))
            .collect::<Option<Vec<_>>>()
        else {
            return source.into();
        };
        let b: u32 = nums[1].parse().unwrap();
        let c: u32 = if nums.len() == 3 {
            nums[2].parse().unwrap()
        } else {
            0
        };
        if b >= 60 || c >= 60 {
            return source.into();
        }
        let value = if nums.len() == 2 {
            multiply_add_decimal(&nums[0], 60, b)
        } else {
            multiply_add_decimal(&nums[0], 3600, b * 60 + c)
        };
        if edits > 0 && (value.len(), &value) < (previous.len(), &previous) {
            return source.into();
        }
        previous = value.clone();
        edits += 1;
        rendered.push_str(&format!("{value} {}", &line[close + 2..]));
    }
    if edits < 8 {
        return source.into();
    }
    gated(source,format!("{}\nEach nonblank line starts with its elapsed time in seconds, followed by the spoken segment.\n{rendered}",&source[..end]),count)
}
