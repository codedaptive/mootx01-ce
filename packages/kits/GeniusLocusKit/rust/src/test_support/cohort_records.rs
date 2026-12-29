// cohort_records.rs: the test-seams door to the crate-private
// `crate::cohort_records::cohort_records`, so the integration program
// (tests/integration/cohort_records_tests.rs) can call it without widening the
// crate's own module.

use std::collections::HashMap;

use corpus_kit::content::CorpusContentRecord;
use corpus_kit::error::CorpusKitError;
use corpus_kit::CorpusContentEngine;
use locus_kit::drawer::Drawer;

/// The records of `rows`, keyed by record id, as `crate::cohort_records`
/// returns them.
pub fn cohort_records(
    rows: &[Drawer],
    corpus: &CorpusContentEngine,
) -> Result<HashMap<String, CorpusContentRecord>, CorpusKitError> {
    crate::cohort_records::cohort_records(rows, corpus)
}
