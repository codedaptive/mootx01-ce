// TopologyDrawerInput.swift
//
// One drawer descriptor `NeuronKit.graphTopology` (TopologyAnalysis.swift) reads.

import CoreFoundation
import Foundation
import OSLog
import SubstrateML

// MARK: - Input descriptors

/// One drawer, reduced to the fields topology analysis reads. The caller
/// resolves estate I/O — including the tombstone instant, which may require
/// an audit-trail read (see ARIA_MCP's graphSnapshot) — before constructing
/// descriptors, keeping this module free of store access (NeuronKit
/// boundary: no DrawerStore).
public struct TopologyDrawerInput: Sendable, Equatable {
    public let id: String
    /// Lattice address; "" = unanchored sentinel.
    public let udcCode: String
    /// Ingest clock — when the row entered the estate (alive(t) boundary).
    public let filedAt: Date
    /// Event time — when the thing happened in the world (recency signal).
    public let eventTime: Date
    /// True when the drawer is dead (state axis or stamp). Dead drawers are
    /// excluded from all math and appended with sentinel values.
    public let tombstoned: Bool
    /// The resolved tombstone instant; nil when alive, and possibly nil for
    /// a dead drawer whose instant could not be resolved (the node still
    /// carries the -1 sentinel in that case).
    public let tombstonedAt: Date?
    /// Sensitivity tier spelling (normal, elevated, restricted, secret),
    /// carried to the node unchanged; nil leaves the node without one.
    public let sensitivity: String?

    public init(id: String, udcCode: String, filedAt: Date, eventTime: Date,
                tombstoned: Bool, tombstonedAt: Date?, sensitivity: String? = nil) {
        self.id = id; self.udcCode = udcCode
        self.filedAt = filedAt; self.eventTime = eventTime
        self.tombstoned = tombstoned; self.tombstonedAt = tombstonedAt
        self.sensitivity = sensitivity
    }
}
