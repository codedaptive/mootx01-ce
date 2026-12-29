/// Build the `operationalBitmap` for a soft-removed content row.
/// Sets `removed=1`; clears `lexically_indexed`, `has_dense_text`,
/// coverage mask, and generation stamp. With `sharedRowsRetained`, also sets
/// bit 16 (`indexBitSharedRowsRetained`): the removal left vector rows in a
/// family another consumer claims.
internal func softRemovedBitmap(sharedRowsRetained: Bool = false) -> Int64 {
    sharedRowsRetained ? (indexBitRemoved | indexBitSharedRowsRetained) : indexBitRemoved
}
