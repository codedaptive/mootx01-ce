use crate::TrustValue;

impl TrustValue {
    /// All seven values, in declaration order.
    pub const ALL: [TrustValue; 7] = [
        TrustValue::Verbatim, TrustValue::Observed, TrustValue::Imported, TrustValue::Canonical,
        TrustValue::Derived, TrustValue::Proposed, TrustValue::Ambient,
    ];

    /// The wire string for this trust value. serde produces the same string.
    pub fn as_str(self) -> &'static str {
        match self {
            TrustValue::Verbatim  => "verbatim",
            TrustValue::Observed  => "observed",
            TrustValue::Imported  => "imported",
            TrustValue::Canonical => "canonical",
            TrustValue::Derived   => "derived",
            TrustValue::Proposed  => "proposed",
            TrustValue::Ambient   => "ambient",
        }
    }

    /// The raw tier LocusKit stores for this value in the adjective
    /// bitmap's trust field.
    pub fn bitmap_raw(self) -> i64 {
        match self {
            TrustValue::Verbatim  => 0,
            TrustValue::Observed  => 1,
            TrustValue::Imported  => 2,
            TrustValue::Canonical => 3,
            TrustValue::Derived   => 4,
            TrustValue::Proposed  => 5,
            TrustValue::Ambient   => 6,
        }
    }
}

#[cfg(test)]
#[path = "trust_value_impl_tests.rs"]
mod tests;
