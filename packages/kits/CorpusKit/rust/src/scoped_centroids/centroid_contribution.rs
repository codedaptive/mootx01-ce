// centroid_contribution.rs: `CentroidContribution`, what one member source added.

/// What one member source added: the caller persists it beside (not inside)
/// the accumulator and hands it back to `remove`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CentroidContribution {
    /// The source's revision under this container (content, placement, coefficients).
    pub revision: String,
    /// Spans the source added to `count`.
    pub count: usize,
    /// Digest of the coefficients that were added, so a later removal can
    /// prove a live input is exactly what was summed.
    pub value_revision: String,
}
