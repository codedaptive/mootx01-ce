//! `PAYLOAD_QUERY_ID_CHUNK`: the id bound of one `IN (...)` payload query.

/// Upper bound on ids per `IN (...)` clause of `vectors_for_item_ids`. The
/// row store builds an `IN` list as one expression per id and SQLite caps
/// expression-tree depth at 1000; 900 leaves headroom for the surrounding
/// predicate. The span reader's bound (`SPAN_QUERY_ID_CHUNK`), so a recall
/// pool of up to 900 ids is one statement.
pub(super) const PAYLOAD_QUERY_ID_CHUNK: usize = 900;
