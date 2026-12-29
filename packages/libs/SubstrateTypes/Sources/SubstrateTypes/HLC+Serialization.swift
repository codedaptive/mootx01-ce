// HLC+Serialization.swift

import Foundation

// MARK: - Serialization
//
// Wire format is 16 bytes: 8 bytes physicalTime LE + 4 bytes
// logicalCount LE + 4 bytes nodeID LE.

extension HLC {
    /// Canonical 16-byte wire form: physicalTime, logicalCount, nodeID,
    /// each little-endian.
    public var wireBytes: [UInt8] {
        var bytes = [UInt8]()
        bytes.reserveCapacity(16)
        for shift in stride(from: 0, through: 56, by: 8) {
            bytes.append(UInt8((physicalTime >> shift) & 0xFF))
        }
        for shift in stride(from: 0, through: 24, by: 8) {
            bytes.append(UInt8((logicalCount >> shift) & 0xFF))
        }
        for shift in stride(from: 0, through: 24, by: 8) {
            bytes.append(UInt8((nodeID >> shift) & 0xFF))
        }
        return bytes
    }

    /// Recover an HLC from its 16-byte canonical wire form
    /// (the lossless format; inverse of `wireBytes`).
    /// Throws `HLCError.invalidWireLength` if the buffer is
    /// not exactly 16 bytes.
    public init(wireBytes bytes: [UInt8]) throws {
        guard bytes.count == 16 else {
            throw HLCError.invalidWireLength(bytes.count)
        }
        var physicalTime: Int64 = 0
        for i in 0..<8 {
            physicalTime |= Int64(bytes[i]) << (i * 8)
        }
        var logicalCount: Int32 = 0
        for i in 0..<4 {
            logicalCount |= Int32(bytes[8 + i]) << (i * 8)
        }
        var nodeID: Int32 = 0
        for i in 0..<4 {
            nodeID |= Int32(bytes[12 + i]) << (i * 8)
        }
        self.init(physicalTime: physicalTime,
                  logicalCount: logicalCount,
                  nodeID: nodeID)
    }
}
