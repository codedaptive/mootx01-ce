// BodyRows: the bit set of rows whose body the fetch reads.

/// The rows whose body the fetch reads (bit set).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BodyRows(pub u8);

impl BodyRows {
    /// Rows tied with another row of the same lane list (the content
    /// tie-break).
    pub const TIE_ROWS: BodyRows = BodyRows(1 << 0);
    /// The rows the cross column scores.
    pub const CROSS_ROWS: BodyRows = BodyRows(1 << 1);
    /// Every admissible pool row, for the MMR shingles (`Full` frames).
    pub const MMR_ROWS: BodyRows = BodyRows(1 << 2);
    /// The returned rows (`Full` and `Structured` frames).
    pub const RETURNED_ROWS: BodyRows = BodyRows(1 << 3);

    /// Whether every bit of `other` is set here.
    pub fn contains(self, other: BodyRows) -> bool { self.0 & other.0 == other.0 }
    /// The union of the two sets.
    pub fn union(self, other: BodyRows) -> BodyRows { BodyRows(self.0 | other.0) }
    /// The bits set here and not in `other`.
    pub fn subtracting(self, other: BodyRows) -> BodyRows { BodyRows(self.0 & !other.0) }
}
