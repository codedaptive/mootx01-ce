// engine_mode.rs: `CorpusContentEngine::engine_mode`, the read-only report of
// the engine's operating mode and index unit (S-589). The engine's
// `configuration` field stays private; this child module reads it.
//
// Tests: rust/tests/corpus_content_engine_mode_tests.rs.

use super::CorpusContentEngine;
use crate::corpus_content_engine_mode::CorpusContentEngineMode;

impl CorpusContentEngine {
    /// The operating mode and index unit this engine was opened with.
    pub fn engine_mode(&self) -> CorpusContentEngineMode {
        CorpusContentEngineMode::new(self.configuration.mode(), self.configuration.index_unit())
    }
}
