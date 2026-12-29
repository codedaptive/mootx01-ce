// storedBitmapValue.swift
//
// One reader for an Int64 bitmap column as a RowStore hands it back.

import PersistenceKit

/// The Int64 a bitmap column holds: `.bitmap` from the declared column (the
/// InMemory backend keeps it), `.int` from a raw SQLite read; anything else,
/// NULL or a missing column included, reads as 0.
func storedBitmapValue(_ value: TypedValue?) -> Int64 {
    switch value {
    case .bitmap(let bits), .int(let bits): bits
    default: 0
    }
}
