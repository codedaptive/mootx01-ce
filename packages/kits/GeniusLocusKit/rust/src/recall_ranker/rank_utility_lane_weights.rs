// RANK_UTILITY_LANE_WEIGHTS: the rank-utility formulas' default lane weights and missing rule.

/// The rank-utility formulas' default lane weights and `missing` rule (see
/// `RecallFormula::LogAgreement`): `w_<lane>` over `LANE_RANK_KEYS`.
pub const RANK_UTILITY_LANE_WEIGHTS: &[(&str, f32)] = &[
    ("w_locus", 0.0), ("w_graph", 0.0), ("w_bm25", 1.0), ("w_hamming", 0.0), ("w_dense", 1.0),
    ("w_span", 1.0), ("w_cross", 1.0), ("missing", 0.0),
];
