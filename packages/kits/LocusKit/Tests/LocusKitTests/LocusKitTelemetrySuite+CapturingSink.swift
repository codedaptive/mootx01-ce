// LocusKitTelemetrySuite+CapturingSink.swift
// The sample-recording sink the LocusKitTelemetrySuite tests install.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension LocusKitTelemetrySuite {
    // MARK: - Capturing sink

    /// Records every received StatSample. Thread-safe via NSLock.
    ///
    /// Many test files call telemetry-emitting functions (addDrawer, drawersIn,
    /// addKGFact, addTunnel), so wrapping every test body in `withIntellectusLock`
    /// is impractical. The telemetry tests use estate-filtered counting instead:
    /// each test creates a store with a fresh UUID, and `metrics(named:forEstate:)`
    /// keeps only samples carrying that estate's tag. Concurrent tests on other
    /// stores carry other tags and are invisible to these assertions.
    ///
    /// `intellectusTestMutex` is still acquired by tests that need to reason
    /// about the TOTAL count (e.g. disabled-gate tests where count == 0).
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

        /// All metric samples with the given name AND whose estate tag matches
        /// the given estate UUID string. Use this to isolate metrics from
        /// concurrent tests that operate on different stores.
        func metrics(named name: String, forEstate estateTag: String) -> [StatSample] {
            lock.lock(); defer { lock.unlock() }
            return _samples.filter {
                if case let .metric(n, _, tags, _) = $0 {
                    return n == name && tags["estate"] == estateTag
                }
                return false
            }
        }

        /// Count of all samples with the given name AND estate tag.
        func count(named name: String, forEstate estateTag: String) -> Int {
            metrics(named: name, forEstate: estateTag).count
        }

        /// All event samples whose estate field matches the given UUID string.
        func events(forEstate estateTag: String) -> [StatSample] {
            lock.lock(); defer { lock.unlock() }
            return _samples.filter {
                if case let .event(_, _, _, estate, _) = $0 { return estate == estateTag }
                return false
            }
        }
    }
}
