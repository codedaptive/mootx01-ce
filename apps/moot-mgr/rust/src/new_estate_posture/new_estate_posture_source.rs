// `NewEstatePostureSource`: where a host or admin engine reads its new-estate posture from.
// Its `resolve` is new_estate_posture_source_resolve.rs.

/// Where a host or admin engine reads its `NewEstatePosture` from.
///
/// A source, not a value, because the posture is read again at every create and at every host
/// start: the owner can change the default estate's setting while the host runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewEstatePostureSource {
    /// Read the `estate.json` encryption declaration of the catalog record named `default`
    /// (rule P, S-222). The production source.
    DefaultEstate,
    /// Always `NewEstatePosture::Encrypted`; reads nothing. The memberwise (test and embedded)
    /// default, and the posture of any engine that was not told to read the default estate.
    Encrypted,
}
