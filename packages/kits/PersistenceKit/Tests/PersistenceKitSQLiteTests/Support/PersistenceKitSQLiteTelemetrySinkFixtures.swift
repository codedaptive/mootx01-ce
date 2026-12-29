// PersistenceKitSQLiteTelemetrySinkFixtures.swift
// SQLite telemetry tests setup: the capturing stats sink.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitConformance
import IntellectusLib
import PersistenceKitTestSupport

// MARK: - Helper: capturing sink

final class CapturingSink: StatsSink, @unchecked Sendable {
    private let lock = NSLock()
    private var _samples: [StatSample] = []

    func receive(_ sample: StatSample) {
        lock.lock()
        _samples.append(sample)
        lock.unlock()
    }

    var count: Int {
        lock.lock(); defer { lock.unlock() }
        return _samples.count
    }

    func count(prefix: String) -> Int {
        lock.lock(); defer { lock.unlock() }
        return _samples.filter {
            if case let .metric(name, _, _, _) = $0 { return name.hasPrefix(prefix) }
            return false
        }.count
    }

    func samples(prefix: String) -> [StatSample] {
        lock.lock(); defer { lock.unlock() }
        return _samples.filter {
            if case let .metric(name, _, _, _) = $0 { return name.hasPrefix(prefix) }
            return false
        }
    }
}
