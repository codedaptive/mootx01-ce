/// Slots for the `associate` verb.
#[derive(Debug, Clone, PartialEq)]
pub struct AssociateFrame {
    /// One endpoint.
    pub a: String,
    /// The other endpoint.
    pub b: String,
    /// Coarse weight, nominally in [0, 1]; the range is not checked. `associate`
    /// accepts it and does not store it. No signal source is recorded either:
    /// the association row is built with operational bitmap 0.
    pub weight: f64,
}
