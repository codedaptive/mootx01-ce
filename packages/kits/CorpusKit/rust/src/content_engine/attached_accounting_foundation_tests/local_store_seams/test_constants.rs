// test_constants.rs: the local store tables, model ids and bitmap values the seam tests use.

use super::super::test_constants::NOW_MILLIS;

pub(super) const LATER_MILLIS: i64 = NOW_MILLIS + 60_000;

pub(super) const CONFIG: &str = "corpus_provider_configuration";

pub(super) const GENERATION: &str = "corpus_bitmap_generation";

pub(super) const INDEX: &str = "corpus_index_state";

pub(super) const SENTINEL: &str = "feed-cursor";

pub(super) const LSA: &str = "corpus-lsa-v1";

pub(super) const RI: &str = "corpus-ri-v1";

/// Coverage slot 0 (bit 4).
pub(super) const COVERED_SLOT_ZERO: i64 = 1 << 4;

/// Generation 5 (the field starts at bit 12).
pub(super) const GENERATION_FIVE: i64 = 5 << 12;

/// Coverage slot 0 plus generation 3, the Swift suite's `coverageAndGeneration`.
pub(super) const COVERAGE_AND_GENERATION: i64 = (1 << 4) | (3 << 12);
