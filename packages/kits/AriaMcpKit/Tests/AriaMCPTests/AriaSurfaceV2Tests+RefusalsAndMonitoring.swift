// AriaSurfaceV2Tests+RefusalsAndMonitoring.swift: inactive-name and invalid-argument refusals, frozen inspection, and the monitoring read and set.
import Foundation
import CognitionKit
@_spi(Testing) import GeniusLocusKit
import LocusKit
import LoopbackHTTP
import PersistenceKit
import PersistenceKitInMemory
import Testing
import ServingLib
@testable import AriaMCP

extension AriaSurfaceV2Tests {
    @Test func inactiveNamesRejectBeforeClockAndSessionMutationEvenWithTeachme() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        do {
            _ = try await dispatcher.dispatch(
                name: "moot_inactive_legacy_memory_action",
                arguments: .object(["teachme": .bool(true)]))
            Issue.record("inactive v1 name unexpectedly reached dispatch")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.methodNotFound)
        } catch {
            Issue.record("inactive v1 name returned an unexpected error: \(error)")
        }

        let sessionSnapshot = await dispatcher.modeSessionState.snapshot
        #expect(sessionSnapshot.totalCalls == 0)
        let firstClockSample = dispatcher.benchClock.now()
        let pinnedBase = try #require(dispatcher.benchClock.pinnedBase)
        #expect(firstClockSample == pinnedBase)
    }

    @Test func monitoringResultsUseV2ReadEnvelopeIncludingUnavailable() async throws {
        for (expectedState, control) in [
            ("enabled", V2RecordingMonitoringControl(enabled: true)),
            ("unavailable", nil),
        ] as [(String, V2RecordingMonitoringControl?)] {
            let (dispatcher, kit, handle) = try await makeDispatcher(control: control)
            let result = try await dispatcher.dispatch(
                name: "moot_monitoring_status", arguments: .object([:]))
            let structured = result.objectValue?["structuredContent"]?.objectValue
            #expect(structured?["data"]?.objectValue?["monitoring"] == .string(expectedState))
            #expect(structured?["meta"]?.objectValue?["effect"] == .string("read"))
            #expect(structured?["meta"]?.objectValue?["capability_digest"] == .string(AriaV2SelectedCatalog.capabilityDigest))
            #expect(structured?["meta"]?.objectValue?["build_id"] == .string(dispatcher.buildSerial))
            if let control {
                let counts = await control.counts()
                #expect(counts.reads == 1)
                #expect(counts.writes == 0)
            }
            try await kit.close(handle)
        }
    }

    @Test func invalidArgumentErrorsMatchSharedFixtureBeforeReading() async throws {
        let fixture = try loadFixture()
        let control = V2RecordingMonitoringControl(enabled: true)
        let (dispatcher, kit, handle) = try await makeDispatcher(control: control)
        defer { Task { try? await kit.close(handle) } }

        for vectorName in ["non_object_arguments_are_invalid", "enabled_argument_is_invalid_for_inspection"] {
            let vector = try fixtureVector(vectorName, from: fixture)
            let request = try #require(vector["request"] as? [String: Any])
            let arguments = try JSONValue.from(try #require(request["arguments"]))
            let expected = try JSONValue.from(try #require(vector["expected_jsonrpc_error"]))
            do {
                _ = try await dispatcher.dispatch(
                    name: try #require(request["name"] as? String), arguments: arguments)
                Issue.record("v2 monitoring inspection accepted invalid vector \(vectorName)")
            } catch let error as JSONRPCError {
                #expect(try JSONValue.parse(JSONRPCResponse.failure(.null, error).encoded()).objectValue?["error"] == expected)
            } catch {
                Issue.record("v2 monitoring inspection returned an unexpected error for \(vectorName): \(error)")
            }
        }
        let rejectedCounts = await control.counts()
        #expect(rejectedCounts.reads == 0)
        #expect(rejectedCounts.writes == 0)
    }

    @Test func frozenV2InspectionReadsAndRendersTypedEnvelopeWithoutWriting() async throws {
        let control = V2RecordingMonitoringControl(enabled: true)
        let (dispatcher, kit, handle) = try await makeDispatcher(frozen: true, control: control)
        defer { Task { try? await kit.close(handle) } }

        let result = try await dispatcher.dispatch(name: "moot_monitoring_status", arguments: .object([:]))
        let structured = result.objectValue?["structuredContent"]?.objectValue
        #expect(structured?["data"]?.objectValue?["monitoring"] == .string("enabled"))
        #expect(structured?["meta"]?.objectValue?["effect"] == .string("read"))
        let inspectionCounts = await control.counts()
        #expect(inspectionCounts.reads == 1)
        #expect(inspectionCounts.writes == 0)

        let diagnostic = try await dispatcher.dispatch(name: "moot_drain_status", arguments: .object([:]))
        #expect(diagnostic.objectValue?["isError"] == .bool(false))
        #expect(diagnostic.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("read"))

        let cognitionDirectory = try await dispatcher.dispatch(name: "moot_list_lenses", arguments: .object([:]))
        #expect(cognitionDirectory.objectValue?["isError"] == .bool(false))
        #expect(cognitionDirectory.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("read"))
    }

    @Test func monitoringSetWritesOnlyWhenLiveAndReturnsConfirmedState() async throws {
        let liveControl = V2RecordingMonitoringControl(enabled: true)
        let (live, liveKit, liveHandle) = try await makeDispatcher(control: liveControl)
        let written = try await live.dispatch(
            name: "moot_monitoring_set", arguments: .object(["enabled": .bool(false)]))
        #expect(written.objectValue?["structuredContent"]?.objectValue?["data"] == .object([:]))
        #expect(written.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"] == .string("write"))
        let liveCounts = await liveControl.counts()
        #expect(liveCounts.reads == 1)
        #expect(liveCounts.writes == 1)
        try await liveKit.close(liveHandle)

        let frozenControl = V2RecordingMonitoringControl(enabled: true)
        let (frozen, frozenKit, frozenHandle) = try await makeDispatcher(
            frozen: true, control: frozenControl)
        defer { Task { try? await frozenKit.close(frozenHandle) } }
        let refused = try await frozen.dispatch(
            name: "moot_monitoring_set", arguments: .object(["enabled": .bool(false)]))
        #expect(refused.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("estate_frozen"))
        let frozenCounts = await frozenControl.counts()
        #expect(frozenCounts.reads == 0)
        #expect(frozenCounts.writes == 0)
    }
}
