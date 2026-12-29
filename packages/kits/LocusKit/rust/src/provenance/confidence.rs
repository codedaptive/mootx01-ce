/// Confidence axis — system posterior. Lives in bits 24–29 of
/// `provenance` (6 bits scale-gapped per cookbook §2.5).
///
/// `Ord` is derived so retrieval-layer filters like "confidence >=
/// Medium" compose without raw-value math.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i64)]
pub enum Confidence {
    Null = 0,
    Low = 16,
    Medium = 32,
    High = 48,
    Verified = 56,
}
