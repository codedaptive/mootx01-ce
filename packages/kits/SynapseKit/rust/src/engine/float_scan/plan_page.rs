//! `plan_page`: the keyset-paging rule that never splits one item's rows.

use super::*;

/// Plan the consumption of one page fetched `ORDER BY item_id` with `limit`.
///
/// A page cut by the limit can end inside an item with several vectors
/// (multi-vector models). Rows within one item arrive in no particular order,
/// so the cut rows cannot be told apart from the missing ones: the last
/// item's rows are discarded and re-read from the start of the next page. An
/// item with more rows than a page would then never advance, which
/// [`PageEnd::ReadItemWhole`] resolves.
pub fn plan_page(item_ids: &[&str], limit: usize) -> PagePlan {
    if item_ids.len() < limit || item_ids.is_empty() {
        return PagePlan { complete_rows: item_ids.len(), end: PageEnd::Done };
    }
    let last = item_ids[item_ids.len() - 1];
    match item_ids.iter().rposition(|id| *id != last) {
        Some(position) => PagePlan { complete_rows: position + 1, end: PageEnd::ResumeAtItem },
        None => PagePlan { complete_rows: 0, end: PageEnd::ReadItemWhole },
    }
}
