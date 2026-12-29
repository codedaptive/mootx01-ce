//! The strings the GLiClass prompt grammar owns.
/// Strings the GLiClass prompt grammar owns. Any of them in source or label
/// text is refused with `RuntimeFailure::ReservedMarker`; anything else, plain
/// `<<` included, is ordinary text. Swift: `GliclassPrompt.reservedMarkers`.
pub const RESERVED_MARKERS: [&str; 4] = ["<<LABEL>>", "<<SEP>>", "[CLS]", "[SEP]"];
