// CapturingSink.swift
//
// The StatsSink the CognitionKit telemetry suites install to count emissions.

import Foundation
import IntellectusLib

// MARK: - Capturing sink

/// Records every received StatSample. Thread-safe via NSLock.
/// Mirrors NeuronKitTelemetryTests.CapturingSink.
final class CapturingSink: StatsSink, @unchecked Sendable {
    private let lock = NSLock()
    private var _samples: [StatSample] = []

    func receive(_ sample: StatSample) {
        lock.lock(); defer { lock.unlock() }
        _samples.append(sample)
    }

    var count: Int {
        lock.lock(); defer { lock.unlock() }
        return _samples.count
    }

    /// All metric samples with the given name.
    func metrics(named name: String) -> [StatSample] {
        lock.lock(); defer { lock.unlock() }
        return _samples.filter {
            if case let .metric(n, _, _, _) = $0 { return n == name }
            return false
        }
    }
}
