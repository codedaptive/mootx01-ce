// RECALL_FORMULA_BY_DOOR_META_KEY: the manifest key of the by-door formula selector.

/// The manifest key of the by-door selector (sixteen 4-bit nibbles, nibble
/// `d` for door index `d`; 0 = default, 1 to 12 = `RecallFormula::ALL`
/// order, 13 to 15 reserved).
pub const RECALL_FORMULA_BY_DOOR_META_KEY: &str = "recall_formula_by_door";
