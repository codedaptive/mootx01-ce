// VocabularyError.swift
//
// Why `VocabularyValidator.freeze` refuses a union.

public enum VocabularyError: Error, Sendable, Equatable {
    /// Two slots (in the same column) occupy overlapping bits.
    case overlap(String, String)
    /// A union slot collides with a basis slot's bits.
    case basisCollision(String)
    /// A slot's width is non-positive or exceeds its column (64 bits),
    /// or its shift+width runs past the column.
    case malformedWidth(String)
    /// A legal value does not fit the slot width.
    case valueExceedsWidth(String, Int64)
}
