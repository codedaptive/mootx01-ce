/// Why `JSONWholeNumber.decode(_:in:)` refused a number's text. When more than
/// one applies, the first in declaration order is thrown.
public enum JSONWholeNumberError: Error, Equatable, Sendable {
    /// The text is not exactly one RFC 8259 number.
    case malformed

    /// The written exponent, leading zeros not counted, is above 127 or below
    /// -127. Refused whatever the value, so `0e400` is refused.
    case exponentTooLarge

    /// The number has a non-zero digit after the decimal point once its
    /// exponent is applied.
    case fraction

    /// The number is whole but lies outside the caller's range.
    case outOfRange
}
