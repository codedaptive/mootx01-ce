// DegradationCounterGateTests.swift
//
// Proves each forced recall degradation emits its own Intellectus metric; when
// only the vector lane is forced, the pool counter stays 0. It is an integration
// test because it installs the process-global Intellectus sink and runs recall
// over a wired in-memory estate (locus, corpus and VectorStore).

import Testing
import Foundation
import IntellectusLib
import LocusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - §11 Counter gate: counters increment per forced failure

@Suite("§11 Degradation counter gate", .serialized)
struct DegradationCounterGateTests {

    @Test("each degraded stage emits its own metric name — not a sibling metric")
    func eachStageSeparateCounter() async throws {
        try await withIntellectusLock {
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            let (kit, handle, _) = try await openFullyWiredEstate(ownerSuffix: "cnt-gate")

            // --- vector hamming ---
            await kit._inject(vectorHammingError: GeniusLocusKitError.recallLaneUnavailable(.corpus))
            _ = try await kit.recall(handle, unionBestRequest(), now: testSupportEstateInstant)
            #expect(sink.count(name: GLKMetricName.vectorHammingDegraded) == 1,
                "vectorHamming counter must be exactly 1 after one forced failure")
            #expect(sink.count(name: GLKMetricName.poolGetDrawersDegraded) == 0,
                "poolGetDrawers counter must remain 0 when only vector was forced")

            // --- pool.getDrawers ---
            await kit._inject(poolGetDrawersError: GeniusLocusKitError.recallLaneUnavailable(.corpus))
            _ = try await kit.recall(handle, unionBestRequest(), now: testSupportEstateInstant)
            #expect(sink.count(name: GLKMetricName.poolGetDrawersDegraded) == 1,
                "poolGetDrawers counter must be exactly 1 after one forced failure")
        }
    }
}
