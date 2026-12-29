// TestSupport.swift
//
// Shared setup for the IntellectusLibTests target: fakes used by more than one test file.

import Foundation
@testable import IntellectusLib

// MARK: - Helper: counting sink

/// A sink that records every sample received.
/// Used to verify that the sink IS called when enabled and is NOT
/// called when disabled.
final class CountingSink: StatsSink, @unchecked Sendable {
    private let lock = NSLock()
    private var _received: [StatSample] = []

    func receive(_ sample: StatSample) {
        lock.lock()
        _received.append(sample)
        lock.unlock()
    }

    var count: Int {
        lock.lock(); defer { lock.unlock() }
        return _received.count
    }

    var all: [StatSample] {
        lock.lock(); defer { lock.unlock() }
        return _received
    }
}
