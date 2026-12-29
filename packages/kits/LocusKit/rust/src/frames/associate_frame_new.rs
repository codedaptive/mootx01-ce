use super::AssociateFrame;

impl AssociateFrame {
    /// Create an `AssociateFrame` with two endpoints and a weight.
    pub fn new(a: impl Into<String>, b: impl Into<String>, weight: f64) -> Self {
        Self {
            a: a.into(),
            b: b.into(),
            weight,
        }
    }
}
