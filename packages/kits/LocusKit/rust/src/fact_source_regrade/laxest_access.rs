/// The access fields with no floor on any field: each at its laxest value,
/// sensitivity normal (raw 0), exportability public (raw 32), trust raw 0
/// (verbatim, the most trusted). [`stricter`](super::stricter) passes a field at its laxest value
/// through, so a floor field holding it is no floor. Exportability's laxest raw
/// is 32, not 0: a zero-filled floor would floor every fact private, so floors
/// are built from this value.
pub const LAXEST_ACCESS: i64 = 32 << 12;
