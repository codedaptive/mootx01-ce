//! The failure alias, lock failure and event-window helpers the coordinator
//! lower's two impl blocks share.

use locus_kit::fact_query::FactQuery;

use super::V2KnowledgeJournalError;

pub(super) type Failure = V2KnowledgeJournalError;
pub(super) fn lock_failed<T>(_: T) -> Failure { V2KnowledgeJournalError::Failed("the estate coordinator lock is poisoned".to_owned()) }
/// The call's start_date / end_date window bounds a
/// canonical query too, as the help text promises for moot_fact_search and
/// moot_fact_timeline. It goes into the query, so LocusKit applies it before
/// paging and the cursor binds it.
pub(super) fn windowed_canonical_query(mut query: FactQuery) -> Result<FactQuery, Failure> {
    if let Some(window) = crate::v2::event_window::window().map_err(invalid_window)? {
        query.event_after = window.start_millis;
        query.event_before = window.end_millis;
    }
    Ok(query)
}
/// An unreadable start_date / end_date bound: the fact reads refuse it as
/// `invalid_argument` naming the argument.
pub(super) fn invalid_window(w: crate::v2::event_window::InvalidWindow) -> Failure { V2KnowledgeJournalError::invalid("invalid_argument", w.path, &w.message) }
