// run.rs: `run`, both owner entries over one Serializable transaction.

use super::{failure, scan, CorpusCountsUpgradeReport};
use crate::CorpusKitResult;
use persistence_kit::{with_transaction, IsolationLevel, Storage};

/// Execute either owner entry against a consistent, projection-preserving transaction view.
pub(crate) fn run(
    storage: &dyn Storage,
    delete: bool,
) -> CorpusKitResult<CorpusCountsUpgradeReport> {
    // Transaction row stores are the backend's own uncached store, so the scan's
    // projected read decodes only the declared columns it names. Inspection uses
    // the same stable view, but scan(false) issues no row mutations and never
    // authorizes a later delete.
    let mut report = CorpusCountsUpgradeReport {
        observations: Vec::new(),
    };
    // Retain the observed keys only for transaction-level (BEGIN/COMMIT) diagnostics;
    // neither this context nor any preceding inspection authorizes a deletion.
    let commit_keys = std::cell::RefCell::new(String::from("all generations"));
    let result = with_transaction(
        storage,
        IsolationLevel::Serializable,
        |txn| {
            report = scan(txn.row_store().as_ref(), delete)?;
            *commit_keys.borrow_mut() = report
                .observations
                .iter()
                .map(|o| format!("{}@{}", o.model_id, o.model_version))
                .collect::<Vec<_>>()
                .join(", ");
            Ok(())
        },
        |error| failure("begin/commit", &commit_keys.borrow(), error),
    );
    match result {
        Ok(()) => Ok(report),
        Err(error) => Err(error),
    }
}
