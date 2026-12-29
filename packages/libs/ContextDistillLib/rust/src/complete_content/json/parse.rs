//! The strict, depth-bounded JSON parser.

use super::j::J;

struct Parser<'a> {
    s: &'a str,
    at: usize,
}

impl<'a> Parser<'a> {
    fn whitespace(&mut self) {
        while self
            .s
            .as_bytes()
            .get(self.at)
            .is_some_and(|b| matches!(b, b' ' | b'\n' | b'\r' | b'\t'))
        {
            self.at += 1;
        }
    }
    fn take(&mut self, b: u8) -> bool {
        self.whitespace();
        if self.s.as_bytes().get(self.at) == Some(&b) {
            self.at += 1;
            true
        } else {
            false
        }
    }
    fn string(&mut self) -> Option<String> {
        self.whitespace();
        let start = self.at;
        if !self.take(b'"') {
            return None;
        }
        let mut escaped = false;
        while let Some(&b) = self.s.as_bytes().get(self.at) {
            self.at += 1;
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                return serde_json::from_str(&self.s[start..self.at]).ok();
            }
        }
        None
    }
    fn value(&mut self, depth: usize) -> Option<J> {
        if depth >= 128 {
            return None;
        }
        self.whitespace();
        match *self.s.as_bytes().get(self.at)? {
            b'"' => Some(J::String(self.string()?)),
            b'{' => {
                self.at += 1;
                let mut p = Vec::new();
                if self.take(b'}') {
                    return Some(J::Object(p));
                }
                loop {
                    let key = self.string()?;
                    if p.iter().any(|(k, _)| *k == key) || !self.take(b':') {
                        return None;
                    }
                    let v = self.value(depth + 1)?;
                    p.push((key, v));
                    if self.take(b'}') {
                        break;
                    }
                    if !self.take(b',') {
                        return None;
                    }
                }
                Some(J::Object(p))
            }
            b'[' => {
                self.at += 1;
                let mut a = Vec::new();
                if self.take(b']') {
                    return Some(J::Array(a));
                }
                loop {
                    a.push(self.value(depth + 1)?);
                    if self.take(b']') {
                        break;
                    }
                    if !self.take(b',') {
                        return None;
                    }
                }
                Some(J::Array(a))
            }
            b't' | b'f' | b'n' => {
                for lit in ["true", "false", "null"] {
                    if self.s[self.at..].starts_with(lit) {
                        self.at += lit.len();
                        return Some(J::Scalar(lit.into()));
                    }
                }
                None
            }
            b'-' | b'0'..=b'9' => {
                let start = self.at;
                if self.s.as_bytes()[self.at] == b'-' {
                    self.at += 1;
                }
                let digits = self.at;
                while self
                    .s
                    .as_bytes()
                    .get(self.at)
                    .is_some_and(u8::is_ascii_digit)
                {
                    self.at += 1;
                }
                let v = &self.s[start..self.at];
                if digits == self.at
                    || self.at - digits > 4300
                    || v == "-0"
                    || (self.at - digits > 1 && self.s.as_bytes()[digits] == b'0')
                {
                    return None;
                }
                Some(J::Scalar(v.into()))
            }
            _ => None,
        }
    }
}

pub(super) fn parse(s: &str) -> Option<J> {
    let mut p = Parser { s, at: 0 };
    let v = p.value(0)?;
    p.whitespace();
    (p.at == s.len()).then_some(v)
}
