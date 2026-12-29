// hybrid_recall/recall_page.rs
//
// The `RecallPage` struct.

use serde::{Deserialize, Serialize};

use super::DrawerRow;

/// One page of reranked drawers. Carries `rows`, zero-based
/// `page_index`, and `is_last`. Empty result emits one final page so
/// callers see a uniform iteration without special-casing the
/// zero-row outcome.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecallPage {
    pub rows: Vec<DrawerRow>,
    pub page_index: i32,
    pub is_last: bool,
}
