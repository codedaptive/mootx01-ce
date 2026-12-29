//! `ManifestJsonValue::parse`: export-manifest bytes to a value that keeps
//! every number's source text.

use crate::canonical_key::canonical_key;
use crate::error::VaultKitError;
use crate::manifest_json_value::ManifestJsonValue;
use crate::read_json_number::read_json_number;
use crate::read_json_string::read_json_string;
use std::collections::{BTreeMap, HashSet};

impl ManifestJsonValue {
    /// Parses `bytes` as one JSON document (RFC 8259, UTF-8), as Swift's
    /// `ManifestJSONValue.parse` does. This parser is the validity gate:
    /// invalid UTF-8 anywhere, malformed JSON, trailing content and nesting
    /// deeper than `MAXIMUM_DEPTH` are "The export manifest is not valid
    /// JSON". A leading UTF-8 byte order mark is skipped. Each number keeps its
    /// source text unconverted, so no size or precision is refused or rounded.
    /// Object keys that are canonically equivalent (equal in Unicode NFC) are
    /// one key, as in Swift: the first occurrence keeps its original bytes and
    /// its value; later values are still parsed, so they must be valid JSON.
    pub(crate) fn parse(bytes: &[u8]) -> Result<Self, VaultKitError> {
        let invalid = || VaultKitError::AdapterError("The export manifest is not valid JSON".to_owned());
        let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
        let text = std::str::from_utf8(bytes).map_err(|_| invalid())?;
        let mut parser = Parser { text, pos: 0 };
        let value = parser.value(0).ok_or_else(invalid)?;
        parser.skip_whitespace();
        if parser.pos == text.len() { Ok(value) } else { Err(invalid()) }
    }
}

/// A recursive-descent reader over text already checked as UTF-8. `depth`
/// counts the arrays and objects around the value being read, so recursion
/// stops at `ManifestJsonValue::MAXIMUM_DEPTH`.
struct Parser<'a> {
    text: &'a str,
    pos: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.pos).copied()
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    fn expect(&mut self, literal: &str) -> Option<()> {
        self.text.get(self.pos..)?.starts_with(literal).then(|| self.pos += literal.len())
    }

    /// The value at `pos`, inside `depth` arrays and objects.
    fn value(&mut self, depth: usize) -> Option<ManifestJsonValue> {
        self.skip_whitespace();
        match self.peek()? {
            b'n' => self.expect("null").map(|()| ManifestJsonValue::Null),
            b't' => self.expect("true").map(|()| ManifestJsonValue::Bool(true)),
            b'f' => self.expect("false").map(|()| ManifestJsonValue::Bool(false)),
            b'"' => read_json_string(self.text, &mut self.pos).map(ManifestJsonValue::String),
            b'[' | b'{' if depth >= ManifestJsonValue::MAXIMUM_DEPTH => None,
            b'[' => self.array(depth + 1),
            b'{' => self.object(depth + 1),
            _ => read_json_number(self.text, &mut self.pos).map(ManifestJsonValue::Number),
        }
    }

    fn array(&mut self, depth: usize) -> Option<ManifestJsonValue> {
        self.expect("[")?;
        let mut values = Vec::new();
        self.skip_whitespace();
        if self.expect("]").is_some() {
            return Some(ManifestJsonValue::Array(values));
        }
        loop {
            values.push(self.value(depth)?);
            self.skip_whitespace();
            if self.expect("]").is_some() {
                return Some(ManifestJsonValue::Array(values));
            }
            self.expect(",")?;
        }
    }

    fn object(&mut self, depth: usize) -> Option<ManifestJsonValue> {
        self.expect("{")?;
        let mut members = BTreeMap::new();
        let mut seen = HashSet::new();
        self.skip_whitespace();
        if self.expect("}").is_some() {
            return Some(ManifestJsonValue::Object(members));
        }
        loop {
            self.skip_whitespace();
            let key = read_json_string(self.text, &mut self.pos)?;
            self.skip_whitespace();
            self.expect(":")?;
            let value = self.value(depth)?;
            if seen.insert(canonical_key(&key).into_owned()) {
                members.insert(key, value);
            }
            self.skip_whitespace();
            if self.expect("}").is_some() {
                return Some(ManifestJsonValue::Object(members));
            }
            self.expect(",")?;
        }
    }
}
