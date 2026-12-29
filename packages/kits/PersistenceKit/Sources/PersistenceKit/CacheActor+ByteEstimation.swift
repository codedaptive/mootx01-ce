// CacheActor+ByteEstimation.swift
//
// Byte estimates for the hot tier's ceiling.

import Foundation
import SubstrateTypes

extension CacheActor {
    // MARK: — Byte estimation

    /// Conservative estimate of the in-memory footprint of one `row`. Used
    /// only for eviction budget decisions — intentional over-estimation is safe.
    func estimatedBytes(_ row: StorageRow) -> Int {
        var size = 64   // per-entry overhead: RowHandle, Entry struct, dict bucket
        for (key, value) in row.values {
            size += key.utf8.count + 8
            size += estimatedValueBytes(value)
        }
        return size
    }

    private func estimatedValueBytes(_ value: TypedValue) -> Int {
        switch value {
        case .null:            return 8
        case .bool:            return 8
        case .int, .bitmap:    return 16
        case .float:           return 16
        case .text(let s):     return s.utf8.count + 16
        case .blob(let d):     return d.count + 16
        case .uuid:            return 24
        case .timestamp:       return 24
        case .json(let d):     return d.count + 16
        case .hlc:             return 24
        case .fingerprint:     return 40
        case .array(let arr):  return arr.reduce(16) { $0 + estimatedValueBytes($1) }
        }
    }
}
