//! Production retraining boundary. BACKSTOPS AGAINST THE ABSURD, not working
//! limits: the dense basis must be learned from every
//! document, so the retrain is never capped in normal use; if the data is
//! there it is processed. Ten million documents is more than an order of
//! magnitude past a decade of heavy filing plus palace imports; a retrain
//! running past a day on a daily cadence is a broken system, not a slow one.
//! Thirty sweeps is the SVD's fixed iteration count. Reaching a backstop keeps
//! the serving basis and is an error-level event; the estate ping declares an
//! estate at the document backstop LSA-degraded.
//! Callers must release their coordinator lock.

mod backstop_budget;
mod lsa_retraining_document_backstop;
mod lsa_retraining_time_backstop;
mod reindex_with_budget_reporting;
mod reindex_with_settings;
mod reindex_with_settings_reporting;

pub(crate) use backstop_budget::backstop_budget;
pub use lsa_retraining_document_backstop::LSA_RETRAINING_DOCUMENT_BACKSTOP;
pub use lsa_retraining_time_backstop::LSA_RETRAINING_TIME_BACKSTOP;
pub use reindex_with_budget_reporting::reindex_with_budget_reporting;
pub use reindex_with_settings::reindex_with_settings;
pub use reindex_with_settings_reporting::reindex_with_settings_reporting;
