/// Why a JSON number's text was refused as a whole number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonWholeNumberError {
    /// The text is not exactly one RFC 8259 number.
    Malformed,
    /// The written exponent's magnitude, leading zeros not counted, is above 127.
    ExponentTooLarge,
    /// The number has a non-zero digit after the decimal point once its exponent is applied.
    Fraction,
    /// The number is whole but lies outside the caller's range.
    OutOfRange,
}
