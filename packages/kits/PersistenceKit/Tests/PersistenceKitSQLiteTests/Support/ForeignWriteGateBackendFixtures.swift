// ForeignWriteGateBackendFixtures.swift
// ForeignWriteGateTests setup: the backends that share one state across tasks.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import PersistenceKitInMemory
import PersistenceKitTestSupport

enum GateBackend: String, CaseIterable, Sendable {
    case sqlite, inMemory
}
