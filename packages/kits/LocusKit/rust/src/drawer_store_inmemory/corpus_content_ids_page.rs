//! Training-corpus id paging and the room-read id order.
use super::*;

/// Ascending order of one column value as SQLite orders it: NULL first,
/// text by its UTF-8 bytes (BINARY collation), timestamps and integers by
/// value. Values of different kinds compare equal (a column holds one kind).
pub(super) fn order_key_cmp(a: Option<&TypedValue>, b: Option<&TypedValue>) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match (a.unwrap_or(&TypedValue::Null), b.unwrap_or(&TypedValue::Null)) {
        (TypedValue::Null, TypedValue::Null) => Ordering::Equal,
        (TypedValue::Null, _) => Ordering::Less,
        (_, TypedValue::Null) => Ordering::Greater,
        (TypedValue::Text(x), TypedValue::Text(y)) => x.as_bytes().cmp(y.as_bytes()),
        (TypedValue::Timestamp(x), TypedValue::Timestamp(y)) => x.cmp(y),
        (TypedValue::Int(x), TypedValue::Int(y)) => x.cmp(y),
        _ => Ordering::Equal,
    }
}

/// The room read's id key: ASCII lower case, then UTF-8 bytes, and last the
/// stored bytes, so two spellings of one id still have a fixed order. Folding
/// case keeps both ports on one read order for a store that holds upper-case
/// and lower-case spellings of the same id.
/// Folds byte by byte, so no string is built per comparison.
pub(crate) fn room_read_id_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.bytes()
        .map(|c| c.to_ascii_lowercase())
        .cmp(b.bytes().map(|c| c.to_ascii_lowercase()))
        .then_with(|| a.as_bytes().cmp(b.as_bytes()))
}

/// One id-only page of the training-corpus read: `predicate`, ordered by
/// (filedAt, content) ascending then id in `id_direction`, at most
/// `limit` rows. The two directions are the inputs `fold_tied_id_runs`
/// compares.
pub(super) fn corpus_content_ids_page(
    store: &DrawerStoreCore,
    predicate: &StoragePredicate,
    limit: usize,
    id_direction: OrderDirection,
) -> Result<Vec<String>, LocusKitError> {
    let rows = store
        .storage
        .row_store()
        .query_projected(
            T_DRAWERS,
            &["id"],
            Some(predicate),
            &[
                OrderClause::new(Column::new(T_DRAWERS, "filedAt"), OrderDirection::Ascending),
                OrderClause::new(Column::new(T_DRAWERS, "content"), OrderDirection::Ascending),
                OrderClause::new(Column::new(T_DRAWERS, "id"), id_direction),
            ],
            Some(limit),
            None,
        )
        .map_err(LocusKitError::Storage)?;
    rows.into_iter()
        .map(|row| match row.get("id") {
            Some(TypedValue::Text(id)) => Ok(id.clone()),
            _ => Err(LocusKitError::CorruptStoredValue {
                table: T_DRAWERS.to_string(),
                column: "id".to_string(),
                stored_text: String::new(),
            }),
        })
        .collect()
}

/// Re-sorts the runs of tied rows in an id-only read by `room_read_id_cmp`.
///
/// `ascending` and `descending` are the same read, ordered by (filedAt,
/// content) then id ascending and id descending, cut at the same row count.
/// Rows equal on filedAt and content form a run that holds the same positions
/// in both reads, in reverse id order; rows in different runs keep their
/// order. So the shortest stretch from a run's start where both reads hold
/// the same ids is exactly that run: a shorter stretch holds the run's
/// byte-smallest ids in one read and its byte-largest in the other. Each run
/// is sorted by the folded id key and the runs are joined in order.
///
/// A last run that does not close was cut by the row limit, and its members
/// past the limit may fold ahead of those inside it: the result is `None`
/// and the caller reads further. With `whole` (the read returned fewer rows
/// than its limit) the reads reached the end, so a stretch that does not
/// close can only come from a write landing between the two reads; it is
/// then sorted as one run rather than refused. Such a write can also move a
/// run boundary when the reads did not reach the end, so that one call may
/// return a misordered prefix; nothing fails.
pub(super) fn fold_tied_id_runs(ascending: &[String], descending: &[String], whole: bool) -> Option<Vec<String>> {
    let n = ascending.len().min(descending.len());
    let mut out: Vec<String> = Vec::with_capacity(ascending.len());
    let mut start = 0;
    while start < n {
        // Net count per id over the stretch: +1 for the ascending read, -1
        // for the descending read. The stretch closes when every count is 0.
        let mut net: std::collections::HashMap<&str, i64> = std::collections::HashMap::new();
        let mut open = 0usize;
        let mut end = start;
        while end < n {
            for (id, delta) in [(ascending[end].as_str(), 1), (descending[end].as_str(), -1)] {
                let count = net.entry(id).or_insert(0);
                let before = *count;
                *count += delta;
                if before == 0 {
                    open += 1;
                } else if *count == 0 {
                    open -= 1;
                }
            }
            end += 1;
            if open == 0 {
                break;
            }
        }
        if open != 0 && !whole {
            return None;
        }
        let mut run: Vec<String> = ascending[start..end].to_vec();
        run.sort_by(|a, b| room_read_id_cmp(a, b));
        out.extend(run);
        start = end;
    }
    // Rows past `n` exist only when a write landed between the two reads.
    out.extend(ascending[n..].iter().cloned());
    Some(out)
}
