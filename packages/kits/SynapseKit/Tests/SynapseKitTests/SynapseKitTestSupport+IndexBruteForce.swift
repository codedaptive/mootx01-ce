// SynapseKitTestSupport+IndexBruteForce.swift
//
// Fixtures shared by BruteForceIndexTests and ResidentArrayStoreTests. The
// record-key fixture: SynapseKitTestSupport+IndexKeys.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

// MARK: - Helpers

/// 256-bit Engram → 32-byte wire form (4×UInt64 LE).
func engramBytes(_ e: Engram) -> [UInt8] {
    var out = [UInt8](repeating: 0, count: 32)
    func le64(_ v: UInt64, into buf: inout [UInt8], at offset: Int) {
        buf[offset]     = UInt8(v & 0xFF)
        buf[offset + 1] = UInt8((v >> 8)  & 0xFF)
        buf[offset + 2] = UInt8((v >> 16) & 0xFF)
        buf[offset + 3] = UInt8((v >> 24) & 0xFF)
        buf[offset + 4] = UInt8((v >> 32) & 0xFF)
        buf[offset + 5] = UInt8((v >> 40) & 0xFF)
        buf[offset + 6] = UInt8((v >> 48) & 0xFF)
        buf[offset + 7] = UInt8((v >> 56) & 0xFF)
    }
    le64(e.block0, into: &out, at: 0)
    le64(e.block1, into: &out, at: 8)
    le64(e.block2, into: &out, at: 16)
    le64(e.block3, into: &out, at: 24)
    return out
}

/// Build a VectorPayload from an Engram.
func binaryPayload(_ e: Engram) -> VectorPayload {
    VectorPayload(engram: e)
}

/// Zero Engram.
let zeroEngram = Engram(blocks: 0, 0, 0, 0)
