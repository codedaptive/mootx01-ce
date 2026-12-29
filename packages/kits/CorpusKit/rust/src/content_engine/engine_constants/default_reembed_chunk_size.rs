// default_reembed_chunk_size.rs: `DEFAULT_REEMBED_CHUNK_SIZE`, the default records per re-embed chunk.

/// Default records per chunk of the whole-estate re-embed, the unit embedded across all cores at
/// once (see `CorpusContentEngine::reembed_chunk_size`).
pub const DEFAULT_REEMBED_CHUNK_SIZE: usize = 20_000;
