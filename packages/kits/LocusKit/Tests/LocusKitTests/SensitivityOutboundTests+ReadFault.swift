// SensitivityOutboundTests+ReadFault.swift
//
// A query fault on one table, armed by a SensitivityOutboundTests test.

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

extension SensitivityOutboundTests {
    /// A query fault on one table, armed by the test.
    final class ReadFault: Sendable {
        let table: String
        private let armed = OSAllocatedUnfairLock<StorageError?>(initialState: nil)

        init(table: String) { self.table = table }

        func arm(_ error: StorageError) { armed.withLock { $0 = error } }

        func check(_ table: String) throws {
            guard table == self.table, let error = armed.withLock({ $0 }) else { return }
            throw error
        }
    }
}
