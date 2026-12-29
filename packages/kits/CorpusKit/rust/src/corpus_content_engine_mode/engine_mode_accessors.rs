// engine_mode_accessors.rs: the constructor and accessors of
// `CorpusContentEngineMode`, declared in its parent corpus_content_engine_mode.rs.
// As a child module it reads the type's private fields, so they stay private.
//
// Tests: rust/tests/corpus_content_engine_mode_tests.rs.

use super::CorpusContentEngineMode;
use crate::schema_profile::{CorpusIndexUnitPolicy, CorpusOperatingMode};

impl CorpusContentEngineMode {
    pub(crate) fn new(mode: CorpusOperatingMode, index_unit: CorpusIndexUnitPolicy) -> Self {
        CorpusContentEngineMode { mode, index_unit }
    }

    /// The engine's operating mode: standalone or attached.
    pub fn mode(&self) -> CorpusOperatingMode {
        self.mode
    }

    /// What one derived index entry covers in this engine.
    pub fn index_unit(&self) -> CorpusIndexUnitPolicy {
        self.index_unit
    }
}
