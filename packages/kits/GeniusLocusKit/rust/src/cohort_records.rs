// cohort_records.rs: the content records of a cohort of drawer rows the caller
// has already read (Swift `GeniusLocusKit.cohortRecords(_:corpus:)`).
//
// The GLK INTERFACE requires a registered engine to be built over this estate's
// `LocusDrawerContentSource`, attached and whole-content, so an attached
// engine's records for these rows are exactly that source's records of these
// rows. Building them from the rows already in hand saves a second drawer read.
// A standalone engine keeps its own canonical document store, so its records
// come from the engine's source.

use std::collections::HashMap;

use corpus_kit::content::CorpusContentRecord;
use corpus_kit::error::CorpusKitError;
use corpus_kit::{CorpusContentEngine, CorpusOperatingMode};
use locus_kit::drawer::Drawer;

use crate::intake::LocusDrawerContentSource;

/// The records of `rows`, keyed by record id; a row with no record (empty
/// content or a dataset handle) is left out. Attached: built from the rows,
/// no read. Standalone: one batched read of the engine's source.
pub(crate) fn cohort_records(
    rows: &[Drawer],
    corpus: &CorpusContentEngine,
) -> Result<HashMap<String, CorpusContentRecord>, CorpusKitError> {
    if corpus.engine_mode().mode() == CorpusOperatingMode::Attached {
        return Ok(rows
            .iter()
            .filter_map(LocusDrawerContentSource::content_record)
            .map(|record| (record.id.clone(), record))
            .collect());
    }
    let (_, _, source) = corpus.scoped_lsa_resources();
    let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    source.records_for(&ids)
}
