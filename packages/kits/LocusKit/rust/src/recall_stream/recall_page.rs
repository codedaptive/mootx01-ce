use crate::drawer::Drawer;

/// One page of recall results. `page_index` is zero-based; `is_last` is
/// true only on the final page emitted by the cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecallPage {
    /// The rows in this page, hydrated according to the stream's
    /// `HydrationLevel`.
    pub rows: Vec<Drawer>,
    /// Zero-based page index.
    pub page_index: usize,
    /// True when this is the last page in the stream.
    pub is_last: bool,
}
