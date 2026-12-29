use super::CanonicalTemporalPrecision;

pub(super) struct DateValue {
    pub(super) value: String,
    pub(super) precision: CanonicalTemporalPrecision,
}
