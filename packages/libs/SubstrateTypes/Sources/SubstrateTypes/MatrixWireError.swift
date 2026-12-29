/// Validation failures shared by the four matrix wire readers.
public enum MatrixWireError: Error, Equatable, Sendable {
    /// The payload length does not match the matrix's declared wire size.
    case lengthMismatch
    /// A decoded key field, value, or lag bucket exceeds its supported range.
    case fieldOutOfRange
    /// A decoded key is less than the preceding key.
    case unsortedKeys
    /// A decoded key equals the preceding key.
    case duplicateKey
}
