// HLC.swift
//
// Hybrid Logical Clock per cookbook § 5.2.
//
// HLC gives partial ordering across replicas of an estate without
// requiring synchronized clocks. Every audit row carries an HLC
// timestamp; comparison is lexicographic on (physical, logical,
// node) and total within an estate.
//
// This is the mechanism that lets two replicas of an estate
// (e.g. iPhone + Mac sharing via CloudKit) exchange audit log
// entries in any order and project to identical visible state.
// The convergence proof in cookbook § 5.4 depends on HLC
// providing a total ordering that all replicas agree on.
//
// CONSTITUTIONAL: HLC is the audit ordering; wall-clock `updatedAt` is not.

import Foundation

/// Hybrid Logical Clock timestamp. Comparable via lexicographic
/// (physical, logical, node) order.
///
/// `physicalTime`: wall-clock milliseconds since Unix epoch. May
///   be skewed across replicas. The type does not bound the skew; the
///   ordering stays total either way.
///
/// `logicalCount`: monotonic counter that increments when
///   physical time does not advance (or when receiving a
///   message with a higher physical time than ours).
///
/// `nodeID`: per-replica identifier so two replicas with
///   identical (physical, logical) still order deterministically.
///   Typically the low 32 bits of a UUID-derived hash.
public struct HLC: Hashable, Sendable, Codable, Comparable {
    /// Wall-clock milliseconds since the Unix epoch.
    public let physicalTime: Int64
    /// Logical counter. Breaks ties when physical time does not advance.
    public let logicalCount: Int32
    /// Replica identifier. Breaks ties on identical (physical, logical).
    public let nodeID: Int32

    /// Creates a timestamp from its three components. No validation.
    public init(physicalTime: Int64, logicalCount: Int32, nodeID: Int32) {
        self.physicalTime = physicalTime
        self.logicalCount = logicalCount
        self.nodeID = nodeID
    }

    /// Lexicographic order on (physicalTime, logicalCount, nodeID).
    public static func < (lhs: HLC, rhs: HLC) -> Bool {
        if lhs.physicalTime != rhs.physicalTime {
            return lhs.physicalTime < rhs.physicalTime
        }
        if lhs.logicalCount != rhs.logicalCount {
            return lhs.logicalCount < rhs.logicalCount
        }
        return lhs.nodeID < rhs.nodeID
    }

    /// The all-zero timestamp.
    public static let zero = HLC(physicalTime: 0, logicalCount: 0, nodeID: 0)

    // MARK: - Adapter API

    /// Alias initializer using `nodeId` (camelCase 'd'). Forwards
    /// to the canonical `nodeID` field.
    public init(physicalTime: Int64, logicalCount: Int32, nodeId: Int32) {
        self.init(physicalTime: physicalTime,
                  logicalCount: logicalCount,
                  nodeID: nodeId)
    }

    /// The carry successor of this stamp on the same node (strictly greater
    /// than it). The carry rule lives only here; every counter-advancing
    /// branch of the generator's send and receive computes its stamp here.
    ///
    /// - Counter below Int32.max: logical + 1, physical and node preserved.
    /// - Counter at Int32.max: carry into the next millisecond, giving
    ///   (physical + 1, 0, node). Restarting the counter without the
    ///   physical bump would give a stamp below its predecessor and break
    ///   the strict order SPEC § 5.2 requires.
    /// - Physical at Int64.max with counter at Int32.max: no successor is
    ///   representable, so this throws `HLCError.counterExhausted`.
    public func advanced() throws -> HLC {
        if logicalCount < Int32.max {
            return HLC(physicalTime: physicalTime,
                       logicalCount: logicalCount + 1,
                       nodeID: nodeID)
        }
        if physicalTime < Int64.max {
            return HLC(physicalTime: physicalTime + 1,
                       logicalCount: 0,
                       nodeID: nodeID)
        }
        throw HLCError.counterExhausted
    }

    /// Physical time, converted from the canonical milliseconds-
    /// since-epoch representation to whole seconds.
    public func physicalSecondsSinceEpoch() -> Int64 {
        return self.physicalTime / 1000
    }

    /// Pack to a compact 8-byte representation:
    ///
    ///   top 8 bits     = nodeID (low 8 bits)
    ///   next 16 bits   = logicalCount (low 16 bits)
    ///   bottom 40 bits = physicalTime (low 40 bits)
    ///
    /// The 40 physical bits hold 2^40 ms, about 34.8 years. Current
    /// Unix-epoch milliseconds (~1.8e12) exceed that range, so `packed`
    /// keeps only the low 40 bits of present-day timestamps. The 16-byte
    /// `wireBytes` form is the lossless format; `packed` is the lossy
    /// compact form.
    public var packed: UInt64 {
        let node = UInt64(UInt8(truncatingIfNeeded: self.nodeID))
        let logical = UInt64(UInt16(truncatingIfNeeded: self.logicalCount))
        let phys = UInt64(self.physicalTime) & 0xFF_FFFF_FFFF
        return (node << 56) | (logical << 40) | phys
    }

    /// Recover an HLC from its 8-byte packed form. Not an exact inverse of
    /// `packed`: the node field is sign-extended from 8 bits, so node
    /// values 128...255 come back as nodeID - 256. physicalTime is the
    /// 40-bit field read as non-negative, and logicalCount is the 16-bit
    /// field read as 0...65535.
    public init(packed: UInt64) {
        let node = Int32(Int8(bitPattern: UInt8(truncatingIfNeeded: (packed >> 56) & 0xFF)))
        let logical = Int32(UInt16(truncatingIfNeeded: (packed >> 40) & 0xFFFF))
        let phys = Int64(packed & 0xFF_FFFF_FFFF)
        self.init(physicalTime: phys, logicalCount: logical, nodeID: node)
    }
}
