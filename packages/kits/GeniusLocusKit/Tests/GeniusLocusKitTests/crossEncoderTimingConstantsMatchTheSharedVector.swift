// crossEncoderTimingConstantsMatchTheSharedVector.swift
// The cross-encoder timing constants against the shared lifecycle vector;
// design notes in EncoderActivationTests.swift.

import Testing
import Foundation
@testable import GeniusLocusKit

/// The shared lifecycle vector, read from SynapseKit's fixtures (the Rust
/// tests read the same file).
private func crossEncoderLifecycleVector() throws -> [String: Any] {
    let kits = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent()
    let url = kits.appendingPathComponent("SynapseKit/Tests/Fixtures/encoder/cross_encoder_lifecycle.json")
    return try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])
}

/// The named timing constants are the vector's values, and the doubling
/// schedule they produce is the vector's schedule. Twin of Rust
/// `cross_encoder_lifecycle_tests::timing_constants_and_retry_schedule_match_the_shared_vector`.
@Test("the cross-encoder timing constants and retry schedule match the shared vector")
func crossEncoderTimingConstantsMatchTheSharedVector() throws {
    let v = try crossEncoderLifecycleVector()
    #expect(CrossEncoderLifecycle.idleUnloadSeconds == (v["idle_unload_seconds"] as? Double))
    #expect(CrossEncoderLifecycle.retryStartSeconds == (v["retry_start_seconds"] as? Double))
    #expect(CrossEncoderLifecycle.retryCapSeconds == (v["retry_cap_seconds"] as? Double))
    let schedule = try #require(v["retry_wait_seconds_by_consecutive_failure"] as? [Double])
    let defaults = CrossEncoderTimings()
    for (index, wait) in schedule.enumerated() {
        #expect(defaults.retryWaitSeconds(afterFailures: index + 1) == wait, "failure \(index + 1)")
    }
}
