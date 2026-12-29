// hybrid_recall/page_recall.rs
//
// The `page_recall` function.

use super::{DrawerRow, RecallPage};

/// Page a reranked sequence using the spec C-8 paging rule. Pure helper.
pub fn page_recall(rows: &[DrawerRow], page_size: i32) -> Vec<RecallPage> {
    // Page size below 1 would loop forever / emit zero-progress
    // pages. Clamp to keep the invariant that every page either makes
    // progress or is the last.
    let size = page_size.max(1) as usize;
    if rows.is_empty() {
        return vec![RecallPage {
            rows: vec![],
            page_index: 0,
            is_last: true,
        }];
    }
    let mut pages = Vec::new();
    let mut offset = 0usize;
    let mut idx = 0i32;
    while offset < rows.len() {
        let end = (offset + size).min(rows.len());
        let slice = rows[offset..end].to_vec();
        let is_last = end >= rows.len();
        pages.push(RecallPage {
            rows: slice,
            page_index: idx,
            is_last,
        });
        offset = end;
        idx += 1;
    }
    pages
}
