// MARK: - Bitmap construction helpers

/// Build the `operationalBitmap` for a fresh active-content checkpoint.
/// Sets `lexically_indexed=1`; all other bits start at 0.
internal func freshCheckpointBitmap() -> Int64 {
    indexBitLexicallyIndexed
}
