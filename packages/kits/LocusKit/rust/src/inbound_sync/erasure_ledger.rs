/// The ledger the local expunge records an erased drawer's id in
/// (`schema::erasure_ledger_table`), keyed on `drawer_id` TEXT.
pub(super) const ERASURE_LEDGER: &str = "erasure_ledger";
