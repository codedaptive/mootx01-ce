// dreaming_decision/ewc_retention.rs
//
// The `EWC_RETENTION` constant.

/// EWC++ retention factor (step 4): a consolidated confidence decays by at
/// most this factor per barren cycle rather than being overwritten.
pub const EWC_RETENTION: f32 = 0.9;
