// bias/category_bias.rs
//
// The `CategoryBias` struct.

/// One category's representation bias: estate share, reference share, and the
/// signed difference. Positive = over-represented; negative = avoided.
#[derive(Clone, Debug, PartialEq)]
pub struct CategoryBias {
    pub label: String,
    pub estate_share: f64,
    pub reference_share: f64,
    pub bias: f64,
}
