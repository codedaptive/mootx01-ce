//! Exact cl100k_base counts for Microsoft's LLMLingua word-weighted percentile.
use base64::{engine::general_purpose::STANDARD, Engine};
use onig::Regex;
use sha2::{Digest, Sha256};
use std::{collections::HashMap, path::Path};

pub struct LLMLinguaBudgetTokenizer {
    ranks: HashMap<Vec<u8>, usize>,
    pattern: Regex,
}
impl LLMLinguaBudgetTokenizer {
    /// Loads the cl100k_base ranks at `path` and compiles the cl100k pre-tokenizer pattern. Only the
    /// canonical file is accepted: its SHA-256 must be 223921b76ee99bde995b7ff738513eef100fb51d18c93597a113bcffe865b2a7.
    /// Returns Err(String) for an unreadable file, another hash, non-UTF-8 content, a malformed or duplicate
    /// rank line, or a rank set that is not exactly 100,256 entries containing all 256 single bytes.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("cl100k ranks: {e}"))?;
        // Pin: only the canonical cl100k_base.tiktoken (this SHA-256) is accepted, so every count is that file's count.
        if format!("{:x}", Sha256::digest(&bytes)) != "223921b76ee99bde995b7ff738513eef100fb51d18c93597a113bcffe865b2a7" {
            return Err("Expected canonical cl100k_base.tiktoken SHA256".into());
        }
        let source = std::str::from_utf8(&bytes).map_err(|e| e.to_string())?;
        let mut ranks = HashMap::with_capacity(100_256);
        for line in source.lines() {
            let columns: Vec<_> = line.split_whitespace().collect();
            if columns.len() != 2 { return Err("Malformed cl100k rank".into()); }
            let token = STANDARD.decode(columns[0]).map_err(|e| e.to_string())?;
            let rank = columns[1].parse::<usize>().map_err(|e| e.to_string())?;
            if ranks.insert(token, rank).is_some() { return Err("Duplicate cl100k rank".into()); }
        }
        // Cardinality of the pinned file: exactly 100,256 distinct mergeable ranks, including every single byte.
        // This is the cl100k_base rank count, not a model vocabulary or alias limit. The five special spellings
        // are checked separately, in count().
        if ranks.len() != 100_256 || (0..=255).any(|v| !ranks.contains_key(&vec![v as u8])) {
            return Err("Incomplete cl100k byte vocabulary".into());
        }
        let pattern = Regex::new(r"'(?i:[sdmt]|ll|ve|re)|[^\r\n\p{L}\p{N}]?+\p{L}++|\p{N}{1,3}+| ?[^\s\p{L}\p{N}]++[\r\n]*+|\s++$|\s*[\r\n]|\s+(?!\S)|\s").map_err(|e| e.to_string())?;
        Ok(Self { ranks, pattern })
    }
    /// Number of cl100k_base tokens in `text`, the count LLMLingua's word-weighted percentile uses.
    /// Returns Err(String) when `text` contains one of the five cl100k special spellings
    /// (`<|endoftext|>`, `<|fim_prefix|>`, `<|fim_middle|>`, `<|fim_suffix|>`, `<|endofprompt|>`), or when
    /// the pre-tokenizer pattern does not cover all of `text`.
    pub fn count(&self, text: &str) -> Result<usize, String> {
        for token in ["<|endoftext|>", "<|fim_prefix|>", "<|fim_middle|>", "<|fim_suffix|>", "<|endofprompt|>"] {
            if text.contains(token) { return Err(format!("Disallowed cl100k special token {token}")); }
        }
        let mut cursor = 0;
        let mut count = 0;
        for (start, end) in self.pattern.find_iter(text) {
            if start != cursor { return Err("Incomplete cl100k regex coverage".into()); }
            cursor = end;
            count += self.piece_count(&text.as_bytes()[start..end]);
        }
        if cursor != text.len() { return Err("Incomplete cl100k regex coverage".into()); }
        Ok(count)
    }
    fn piece_count(&self, bytes: &[u8]) -> usize {
        if self.ranks.contains_key(bytes) { return 1; }
        let mut boundaries: Vec<usize> = (0..=bytes.len()).collect();
        while boundaries.len() > 2 {
            let mut best = None;
            let mut lowest = usize::MAX;
            for index in 0..boundaries.len() - 2 {
                if let Some(&rank) = self.ranks.get(&bytes[boundaries[index]..boundaries[index + 2]]) {
                    if rank < lowest { lowest = rank; best = Some(index); }
                }
            }
            match best { Some(index) => { boundaries.remove(index + 1); }, None => break }
        }
        boundaries.len() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires MOOT_TEST_CL100K_RANKS (canonical cl100k_base.tiktoken)"]
    fn upstream_counts_and_reserved_tokens() {
        let path = std::env::var("MOOT_TEST_CL100K_RANKS").expect("MOOT_TEST_CL100K_RANKS");
        let tokenizer = LLMLinguaBudgetTokenizer::load(path).unwrap();
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../Tests/Fixtures/cl100k-counts.json")).unwrap();
        for row in cases {
            assert_eq!(tokenizer.count(row["text"].as_str().unwrap()).unwrap(), row["count"].as_u64().unwrap() as usize);
        }
        assert!(tokenizer.count("<|endoftext|>").is_err());
    }
}
