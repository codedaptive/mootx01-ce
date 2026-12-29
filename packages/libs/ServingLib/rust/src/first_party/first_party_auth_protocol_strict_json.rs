use std::collections::BTreeSet;

use serde_json::{Map, Value};

use super::first_party_auth_protocol::FirstPartyAuthProtocol;
use crate::JSONUTF8Gate;

impl FirstPartyAuthProtocol {
    pub fn strict_json_object(
        data: &[u8],
        expected: &BTreeSet<&str>,
        max_bytes: usize,
    ) -> Option<Map<String, Value>> {
        if data.len() > max_bytes {
            return None;
        }
        JSONUTF8Gate::require_utf8(data).ok()?;
        let Ok(Value::Object(object)) = serde_json::from_slice::<Value>(data) else {
            return None;
        };
        if object.keys().map(String::as_str).collect::<BTreeSet<&str>>() != *expected {
            return None;
        }
        let keys = Self::top_level_json_keys(data)?;
        let scanned: BTreeSet<&str> = keys.iter().map(String::as_str).collect();
        (keys.len() == expected.len() && scanned == *expected).then_some(object)
    }

    pub fn top_level_json_keys(data: &[u8]) -> Option<Vec<String>> {
        let mut scan = KeyScan::default();
        for &byte in data {
            if scan.in_string {
                scan.string_byte(byte);
            } else if !scan.structural_byte(byte) {
                return None;
            }
        }
        (scan.depth == 0 && !scan.in_string).then_some(scan.keys)
    }

    pub fn exact_u64(value: Option<&Value>) -> Option<u64> {
        let number = value?.as_number()?;
        if let Some(unsigned) = number.as_u64() {
            return Some(unsigned);
        }
        if number.is_i64() {
            return None;
        }
        let text = general_16_digits(number.as_f64()?)?;
        let (negative, digits) = text.strip_prefix('-').map_or((false, text.as_str()), |rest| (true, rest));
        digits.parse::<u64>().ok().filter(|&parsed| !negative || parsed == 0)
    }
}

fn general_16_digits(value: f64) -> Option<String> {
    let scientific = format!("{value:.15e}");
    let exponent: i32 = scientific.split_once('e')?.1.parse().ok()?;
    if !(-4..16).contains(&exponent) {
        return None;
    }
    let fixed = format!("{:.*}", usize::try_from(15 - exponent).ok()?, value);
    Some(crate::frames::trim_fraction(&fixed).to_owned())
}

#[derive(Default)]
struct KeyScan {
    keys: Vec<String>,
    depth: i64,
    pending_key: Option<String>,
    in_string: bool,
    escaped: bool,
    current: Vec<u8>,
}

impl KeyScan {
    fn string_byte(&mut self, byte: u8) {
        if self.escaped {
            self.escaped = false;
            self.current.push(byte);
        } else if byte == b'\\' {
            self.escaped = true;
            self.current.push(byte);
        } else if byte == b'"' {
            self.in_string = false;
            if self.depth == 1 {
                self.pending_key = Some(String::from_utf8_lossy(&self.current).into_owned());
            }
            self.current.clear();
        } else {
            self.current.push(byte);
        }
    }

    fn structural_byte(&mut self, byte: u8) -> bool {
        match byte {
            b'"' => self.in_string = true,
            b'{' | b'[' => {
                self.depth += 1;
                self.pending_key = None;
            }
            b'}' | b']' => {
                self.depth -= 1;
                self.pending_key = None;
                if self.depth < 0 {
                    return false;
                }
            }
            b':' => {
                if let Some(key) = self.pending_key.take() {
                    if self.depth == 1 {
                        self.keys.push(key);
                    }
                }
            }
            b',' => self.pending_key = None,
            _ => {}
        }
        true
    }
}
