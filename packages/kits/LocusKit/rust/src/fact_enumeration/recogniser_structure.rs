use super::*;

impl Recogniser<'_> {
    pub(super) fn peek(&self) -> Option<u8> { self.bytes.get(self.index).copied() }
    pub(super) fn whitespace(&mut self) { while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) { self.index += 1; } }
    fn literal(&mut self, word: &[u8]) -> Option<()> {
        self.bytes[self.index..].starts_with(word).then(|| self.index += word.len())
    }

    /// One value at `depth` (an object or array opened here is at `depth`).
    /// `key`: the member key it belongs to, if any.
    pub(super) fn value(&mut self, depth: usize, key: Option<&str>) -> Option<()> {
        match self.peek()? {
            b'{' => self.object(depth),
            b'[' => self.array(depth),
            b'"' => self.string().map(|_| ()),
            b't' => self.literal(b"true"),
            b'f' => self.literal(b"false"),
            b'n' => self.literal(b"null"),
            b'-' | b'0'..=b'9' => self.number(key),
            _ => None,
        }
    }

    fn object(&mut self, depth: usize) -> Option<()> {
        if depth > FactCanonicalValueStore::MAXIMUM_PAYLOAD_NESTING { return None; }
        self.index += 1;
        self.whitespace();
        let mut keys = std::collections::BTreeSet::new();
        if self.peek() == Some(b'}') { self.index += 1; return Some(()); }
        loop {
            if self.peek() != Some(b'"') { return None; }
            let key = self.string()?;
            if !key.is_ascii() || !keys.insert(key.clone()) { return None; }
            self.whitespace();
            if self.peek() != Some(b':') { return None; }
            self.index += 1;
            self.whitespace();
            self.value(depth + 1, Some(&key))?;
            self.whitespace();
            match self.peek()? {
                b',' => { self.index += 1; self.whitespace(); }
                b'}' => { self.index += 1; return Some(()); }
                _ => return None,
            }
        }
    }

    fn array(&mut self, depth: usize) -> Option<()> {
        if depth > FactCanonicalValueStore::MAXIMUM_PAYLOAD_NESTING { return None; }
        self.index += 1;
        self.whitespace();
        if self.peek() == Some(b']') { self.index += 1; return Some(()); }
        loop {
            self.value(depth + 1, None)?;
            self.whitespace();
            match self.peek()? {
                b',' => { self.index += 1; self.whitespace(); }
                b']' => { self.index += 1; return Some(()); }
                _ => return None,
            }
        }
    }
}
