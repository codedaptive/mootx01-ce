/// The repair's floor for one fact ([`re_derived_floor`](fn@super::re_derived_floor)).
pub(super) struct DerivedFloor {
    /// The floor the repair writes, `None` when it writes none and the fact's
    /// own floor stands (the write's reading of it).
    pub(super) floor: Option<i64>,
    /// Whether the floor was read against the source today
    /// ([`LaxRepair::fell_back`](super::LaxRepair::fell_back)).
    pub(super) fell_back: bool,
    /// The fields the floor read at filing clears from the floor read against
    /// the source today ([`trail_cleared_fields`](fn@super::trail_cleared_fields)); empty when the floor fell
    /// back, carries bit 36 or is a demoted fact's.
    pub(super) cleared: Vec<&'static str>,
}
