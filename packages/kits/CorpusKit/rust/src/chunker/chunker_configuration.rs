// chunker_configuration.rs: `ChunkerConfiguration`, the chunk size, overlap and sentence policy.

#[derive(Debug, Clone, Copy)]
pub struct ChunkerConfiguration {
    pub target_chars: usize,
    pub overlap_chars: usize,
    pub respect_sentences: bool,
}

impl ChunkerConfiguration {
    pub fn new(target_chars: usize, overlap_chars: usize, respect_sentences: bool) -> Self {
        let target = target_chars.max(1);
        let overlap = overlap_chars.min(target.saturating_sub(1));
        ChunkerConfiguration {
            target_chars: target,
            overlap_chars: overlap,
            respect_sentences,
        }
    }
}

impl Default for ChunkerConfiguration {
    fn default() -> Self {
        ChunkerConfiguration::new(800, 100, true)
    }
}
