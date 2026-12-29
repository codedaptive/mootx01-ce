// corpus_content_engine_mode.rs: `CorpusContentEngineMode`, the read-only
// report of an engine's operating mode and index unit (S-589). It reuses the
// mode and index-unit types of `schema_profile`; its fields are private and its
// constructor is crate-only, so a caller can read a report but never build one.
// Its constructor and accessors live in
// corpus_content_engine_mode/engine_mode_accessors.rs.
//
// Tests: rust/tests/corpus_content_engine_mode_tests.rs.

use crate::schema_profile::{CorpusIndexUnitPolicy, CorpusOperatingMode};

mod engine_mode_accessors;

/// The operating mode and index unit a `CorpusContentEngine` was opened with,
/// as `CorpusContentEngine::engine_mode` reports them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CorpusContentEngineMode {
    mode: CorpusOperatingMode,
    index_unit: CorpusIndexUnitPolicy,
}
