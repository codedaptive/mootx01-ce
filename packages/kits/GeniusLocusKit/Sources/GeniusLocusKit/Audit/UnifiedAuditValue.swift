// UnifiedAuditValue.swift

import Foundation
import MootProductIdentity
import SubstrateKernel
import OSLog
import SubstrateTypes

// MARK: - Value typing

/// Typed payload for an audit entry's before / after slots.
///
/// Both tiers express their state in one of these typed shapes — a
/// 64-bit bitmap, a string token, an integer, or `null` (capture /
/// retract boundary). Sites that need richer typing pack them through
/// `.bitmap` or `.bytes` and decode at the consumer.
public enum UnifiedAuditValue: Hashable, Sendable, Codable {
    case null
    case bitmap(UInt64)
    case integer(Int64)
    case string(String)
    case bytes([UInt8])

    var wireBytes: [UInt8] {
        switch self {
        case .null:
            return [0x00]
        case .bitmap(let v):
            var out: [UInt8] = [0x01]
            for shift in stride(from: 0, through: 56, by: 8) {
                out.append(UInt8((v >> shift) & 0xFF))
            }
            return out
        case .integer(let v):
            var out: [UInt8] = [0x02]
            let u = UInt64(bitPattern: v)
            for shift in stride(from: 0, through: 56, by: 8) {
                out.append(UInt8((u >> shift) & 0xFF))
            }
            return out
        case .string(let s):
            var out: [UInt8] = [0x03]
            let utf8 = Array(s.utf8)
            let len = UInt32(utf8.count)
            for shift in stride(from: 0, through: 24, by: 8) {
                out.append(UInt8((len >> shift) & 0xFF))
            }
            out.append(contentsOf: utf8)
            return out
        case .bytes(let b):
            var out: [UInt8] = [0x04]
            let len = UInt32(b.count)
            for shift in stride(from: 0, through: 24, by: 8) {
                out.append(UInt8((len >> shift) & 0xFF))
            }
            out.append(contentsOf: b)
            return out
        }
    }
}
