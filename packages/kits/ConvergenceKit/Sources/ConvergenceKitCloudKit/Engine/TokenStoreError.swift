// TokenStoreError.swift
//
// The errors TokenStore (TokenStore.swift) throws when a stored change token
// cannot be read back.

/// Errors specific to TokenStore operations.
enum TokenStoreError: Error, Equatable {
    /// NSKeyedUnarchiver returned nil for the expected type.
    /// Indicates the stored blob is corrupt or was produced by a
    /// different archiver/class combination.
    case unarchiveFailed
}
