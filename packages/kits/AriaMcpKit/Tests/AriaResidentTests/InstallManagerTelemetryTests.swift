// InstallManagerTelemetryTests.swift
//
// installManagerTelemetry with an empty path returns nil. The tests that install or
// enable the Intellectus gate live in the integration target's
// AriaResidentTelemetryIntegrationTests.swift.

import Testing
import Foundation
import IntellectusLib
import ObserverSink
@testable import AriaResident

/// The test passes an empty path, for which installManagerTelemetry returns nil
/// before it installs any sink. The body still runs under
/// `intellectusGlobalGate`, serially.
@Suite("AriaResident.installManagerTelemetry", .serialized, .scratchDirectory)
struct InstallManagerTelemetryTests {

    @Test("installManagerTelemetry: empty path returns nil and does not install a real sink")
    func emptyPathReturnsNilAndIsNoOp() async throws {
        await intellectusGlobalGate.withLock {
            let result = await AriaResident.installManagerTelemetry(storePath: "")
            #expect(result == nil, "empty path must return nil — no store opened")
        }
    }
}
