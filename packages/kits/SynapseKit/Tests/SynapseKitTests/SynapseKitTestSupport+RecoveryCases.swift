// SynapseKitTestSupport+RecoveryCases.swift
//
// Shared resident recovery: the case enums.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

// MARK: - Shared resident recovery

// MARK: - Cases

/// The window that fails: a small one, or past the incremental publish limit.
/// Each window also replaces a base row, and the delete case removes one more.
enum WindowShape: CaseIterable, Sendable {
    case incremental, full, incrementalWithDelete, fullWithDelete

    // 256 new positions + one replacement exceed incrementalPublishLimit (256).
    var rows: Int { self == .incremental || self == .incrementalWithDelete ? 6 : 256 }
    var deletesBaseRow: Bool { self == .incrementalWithDelete || self == .fullWithDelete }
}

/// Caller staging that rolls back, on a sidecar or memory-only store, small or
/// past the incremental publish limit. Each batch also replaces a committed row.
enum StagingCase: CaseIterable, Sendable {
    case sidecarSmall, sidecarFull, memorySmall, memoryFull

    var sidecar: Bool { self == .sidecarSmall || self == .sidecarFull }
    // 256 new positions + one replacement exceed incrementalPublishLimit (256),
    // including caller staging whose rollback must leave no rows or notifications.
    var stagedRows: Int { self == .sidecarFull || self == .memoryFull ? 256 : 6 }
}

/// Nonbinary caller staging over a pending binary position: a float32 or int8
/// payload, on a sidecar or memory-only store.
enum NonbinaryCase: CaseIterable, Sendable {
    case sidecarFloat, sidecarInt8, memoryFloat, memoryInt8

    var sidecar: Bool { self == .sidecarFloat || self == .sidecarInt8 }

    var payload: VectorPayload {
        switch self {
        case .sidecarFloat, .memoryFloat: VectorPayload(floats: [0.25, -0.5, 0.75, 1.0])
        case .sidecarInt8, .memoryInt8: VectorPayload(kind: .int8, dim: 4, bytes: [1, 2, 3, 4], scale: 0.25)
        }
    }
}
