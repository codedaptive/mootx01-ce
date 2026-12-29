/// One classification window: the full label block and specials plus a slice
/// of the source, with each label's pooling span `[start, end)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LatticeClassifierWindow {
    /// Unpadded token ids, specials included.
    pub ids: Vec<u32>,
    /// Per label, the class-token position up to the next class token.
    /// The last label's span ends at the window's end.
    pub label_spans: Vec<(usize, usize)>,
    /// Position of the source marker; segment id 1 from here on.
    pub separator: usize,
}
