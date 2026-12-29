/// How a label span becomes one class feature row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LatticeClassTokenPooling {
    /// Select the label marker at the start of the span.
    First,
    /// Average every token in the label span, including the marker.
    Average,
}
