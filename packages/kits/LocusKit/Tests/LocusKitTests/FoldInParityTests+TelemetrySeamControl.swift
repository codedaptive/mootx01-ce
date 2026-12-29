// FoldInParityTests+TelemetrySeamControl.swift
// FoldInParityTests: the control proving the telemetry sink sees a plain capture.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension FoldInParityTests {
    // MARK: Telemetry seam control: proves the sink sees a plain capture, so the one-event counts the coverage tests assert are real

    @Test("capture telemetry seam observes one plain capture", arguments: ["InMemory", "SQLite"])
    func captureTelemetrySeamObservesPlainCapture(_ backend: String) async throws {
        let estate = try await Estate.create(storage: storage(backend), owner: owner, now: now)
        let emitted = try await countCaptureTelemetry(estate) {
            _ = try await estate.capture(captureFrame("control capture"), now: now)
        }
        #expect(emitted == 1, "\(backend): a plain capture must emit one capture telemetry event; got \(emitted)")
    }
}
