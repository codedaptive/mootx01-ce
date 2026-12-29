/// Strings the GLiClass prompt grammar owns. Any of them in source or label
/// text is refused with `RuntimeFailure::ReservedMarker`; anything else, plain
/// `<<` included, is ordinary text. Swift twin: `LatticePrompt.reservedMarkers`.
pub const RESERVED_MARKERS: [&str; 4] = ["<<LABEL>>", "<<SEP>>", "[CLS]", "[SEP]"];
