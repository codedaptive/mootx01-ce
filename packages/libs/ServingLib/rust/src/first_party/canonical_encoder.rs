use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CanonicalEncoder {
    bytes: Vec<u8>,
}

impl CanonicalEncoder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    pub fn append_string(&mut self, value: &str) {
        self.append_bytes(value.as_bytes());
    }

    pub fn append_bytes(&mut self, value: &[u8]) {
        self.append_length(value.len());
        self.bytes.extend_from_slice(value);
    }

    pub fn append_u64(&mut self, value: u64) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    pub fn append_u32(&mut self, value: u32) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    pub fn append_u16(&mut self, value: u16) {
        self.bytes.extend_from_slice(&value.to_be_bytes());
    }

    pub fn append_uuid(&mut self, value: [u8; 16]) {
        self.bytes.extend_from_slice(&value);
    }

    pub fn append_capabilities(&mut self, values: &[String]) {
        let mut sorted: Vec<&String> = values.iter().collect();
        sorted.sort();
        self.append_length(sorted.len());
        for value in sorted {
            self.append_string(value);
        }
    }

    pub fn append_sorted_map(&mut self, map: &BTreeMap<String, u64>) {
        self.append_length(map.len());
        for (key, value) in map {
            self.append_string(key);
            self.append_u64(*value);
        }
    }

    fn append_length(&mut self, length: usize) {
        self.append_u32(u32::try_from(length).unwrap_or(u32::MAX));
    }
}
