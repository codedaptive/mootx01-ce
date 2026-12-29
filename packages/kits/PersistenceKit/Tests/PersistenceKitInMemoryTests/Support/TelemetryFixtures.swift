// TelemetryFixtures.swift
//
// The capturing sink and the schema the PKTelemetryInMemory suites share
// (PersistenceKitTelemetryTests.swift, PKTelemetryInMemoryShapeTests.swift and
// PKTelemetryInMemoryConformanceTests.swift).

import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitConformance
import IntellectusLib

// MARK: - Helper: capturing sink

/// A sink that records every received StatSample. Thread-safe via NSLock.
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

    /// Count of samples whose name starts with the given prefix.
    func count(prefix: String) -> Int {
        lock.lock(); defer { lock.unlock() }
        return _samples.filter {
            if case let .metric(name, _, _, _) = $0 { return name.hasPrefix(prefix) }
            return false
        }.count
    }

    /// All samples whose name starts with the given prefix.
    func samples(prefix: String) -> [StatSample] {
        lock.lock(); defer { lock.unlock() }
        return _samples.filter {
            if case let .metric(name, _, _, _) = $0 { return name.hasPrefix(prefix) }
            return false
        }
    }
}

// MARK: - Schema

let schema = SchemaDeclaration(
    kitID: "pk-telemetry-test",
    version: 1,
    tables: [
        TableDeclaration(
            name: "items",
            columns: [
                ColumnDeclaration(name: "id", type: .uuid, nullable: false),
                ColumnDeclaration(name: "payload", type: .text, nullable: false),
            ],
            primaryKey: ["id"]
        )
    ]
)
