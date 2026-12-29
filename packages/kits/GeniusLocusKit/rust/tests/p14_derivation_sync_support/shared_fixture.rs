// The P14 clock constants, the transfer kit id and the shared fixture file.

use genius_locus_kit::derivation_receiver::DerivationTransferTables;
use serde_json::Value;

pub(crate) const NOW: i64 = 1_790_000_000_000;
/// Producer rows are filed by `produced()` at NOW and sent at that same instant.
/// The sync engine stamps its own local writes from the wall clock; writes
/// after NOW (2026-09-21) outrank SENT_AT. Inline wall-clock offsets outrank
/// it when their resulting timestamp is after NOW.
pub(crate) const SENT_AT: i64 = NOW;
pub(crate) const KIT: &str = DerivationTransferTables::KIT_ID;

pub(crate) fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../Tests/Fixtures/adr032033/P14-artifact-sync.json"))
        .expect("shared P14 fixture")
}
