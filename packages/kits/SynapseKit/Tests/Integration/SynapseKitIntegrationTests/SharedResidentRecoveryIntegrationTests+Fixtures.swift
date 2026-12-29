// SharedResidentRecoveryIntegrationTests+Fixtures.swift
//
// The `Latch` alias of SharedResidentRecoveryIntegrationTests
// (SharedResidentRecoveryIntegrationTests.swift).

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
@testable import SynapseKit

extension SharedResidentRecoveryIntegrationTests {
    /// The recovery case names `RecoveryLatch` as `Latch`. The shadow mutation
    /// cases' `Latch` (open and wait) is a different type in the same module;
    /// this member alias wins lookup inside this suite.
    typealias Latch = RecoveryLatch
}
