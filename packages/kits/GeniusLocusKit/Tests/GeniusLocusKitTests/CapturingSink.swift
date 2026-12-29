// CapturingSink.swift
// An Intellectus sink that records every sample, for the recall degradation and
// dense lane status suites that count emitted metrics.

import Foundation
import IntellectusLib

final class CapturingSink: StatsSink, @unchecked Sendable {
    private let lock = NSLock()
    private var _samples: [StatSample] = []
    func receive(_ sample: StatSample) {
        lock.lock(); defer { lock.unlock() }
        _samples.append(sample)
    }
    func count(name: String) -> Int {
        lock.lock(); defer { lock.unlock() }
        return _samples.filter {
            if case let .metric(n, _, _, _) = $0 { return n == name }
            return false
        }.count
    }
}
