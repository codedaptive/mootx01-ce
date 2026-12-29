use super::LocusKitError;

impl LocusKitError {
    /// The upgrade error for a canonical row in the earlier Rust encoding.
    pub fn unconverted_canonical_payload() -> Self {
        LocusKitError::CanonicalPayloadNeedsUpgrade(
            "a canonical fact value is stored in the retired Rust payload format; run `mootx01 upgrade` to convert it".into())
    }
}
