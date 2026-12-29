import Testing
import Foundation
import GeniusLocusKit
import AriaMCP
import AriaResident
import MootDaemonProvider
@testable import MootCommunityDaemon

@Suite("Community resident model composition")
struct CommunityModelRuntimeTests {
    private struct Scratch {
        let directory: URL
        init() throws {
            directory = FileManager.default.temporaryDirectory
                .appendingPathComponent("community-runtime-\(UUID().uuidString)", isDirectory: true)
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true,
                attributes: [.posixPermissions: 0o700])
        }
        var record: EstateRecord {
            EstateRecord(name: directory.lastPathComponent, directory: directory, kind: .transient)
        }
        func settings(batch: Int, cadence: Int) throws {
            let data = try JSONSerialization.data(withJSONObject: [
                "duties": ["fact_extraction_batch": batch, "fact_extraction_cadence_seconds": cadence]
            ])
            let path = directory.appendingPathComponent("config.json")
            try data.write(to: path, options: .atomic)
            try FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: path.path)
        }
        func remove() { try? FileManager.default.removeItem(at: directory) }
    }

    // slow: end-to-end product validation (live estate, FDC build)
    @Test("composition reuses the host handle and reloads duty settings with extraction disabled")
    func sameHandleAndDeferredDisabledFactory() async throws {
        let scratch = try Scratch()
        defer { scratch.remove() }
        let kit = GeniusLocusKit()
        let host = CommunityEstateHost(record: scratch.record, kit: kit,
            ownerIdentifier: "community-runtime-test")
        let proof = try await host.openEstate()
        let handle = try await host.handle()
        try await kit.provisionPreference(.factExtraction, .off, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        try scratch.settings(batch: 3, cadence: 113)
        let first = try await CommunityResidentMain.modelRuntimeConfiguration(host: host,
            settingsDirectory: scratch.directory,
            executableURL: scratch.directory.appendingPathComponent("not-an-executable"))
        let factory = try #require(first.factExtractorFactory)
        let disabled = await factory()
        #expect(disabled == nil)
        #expect(first.dutyLimits.factExtractionBatch == 3)
        #expect(first.factExtractionCadenceSeconds == 113)

        // Reconfiguration must reload settings without opening a second estate
        // or resetting the preference which the deferred factory consumes.
        try scratch.settings(batch: 7, cadence: 127)
        let second = try await CommunityResidentMain.modelRuntimeConfiguration(host: host,
            settingsDirectory: scratch.directory,
            executableURL: scratch.directory.appendingPathComponent("not-an-executable"))
        let currentHandle = try await host.handle()
        let currentProof = try await host.openEstate()
        let setting = try await kit.provisionedPreference(.factExtraction, for: handle)
        #expect(currentHandle == handle)
        #expect(currentProof == proof)
        #expect(setting == .off)
        #expect(second.dutyLimits.factExtractionBatch == 7)
        #expect(second.factExtractionCadenceSeconds == 127)
        #expect(first.dutyLimits.factExtractionBatch == 3)
        try await host.closeEstate()
    }

    private enum TransportExit: Error { case expected }

    // slow: end-to-end product validation (live estate, FDC build)
    @Test("injected transport error returns through resident teardown before caller closes its host",
          .timeLimit(.minutes(1)))
    func injectedTransportUsesExistingHost() async throws {
        let scratch = try Scratch()
        defer { scratch.remove() }
        let kit = GeniusLocusKit()
        let host = CommunityEstateHost(record: scratch.record, kit: kit,
            ownerIdentifier: "community-runtime-transport-test")
        _ = try await host.openEstate()
        let handle = try await host.handle()
        try await kit.provisionPreference(.factExtraction, .off, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        try scratch.settings(batch: 2, cadence: 600)
        var config = try await CommunityResidentMain.modelRuntimeConfiguration(host: host,
            settingsDirectory: scratch.directory,
            executableURL: scratch.directory.appendingPathComponent("not-an-executable"))
        config.port = 0
        config.brainTickMs = 60_000
        config.monitoringPollMs = 60_000
        let dispatcher = ARIA_MCPDispatcher(info: .init(name: "community-runtime-test", version: "test"),
            tooling: ToolDispatcher(kit: kit, handle: handle, buildSerial: "test",
                serverIdentity: "community-runtime-test", environment: [:]))
        do {
            try await AriaResident.runResidentDaemon(dispatcher: dispatcher, kit: kit,
                handle: handle, config: config,
                now: Date(timeIntervalSince1970: 1_767_225_600), connectionSecret: nil, serve: { _ in
                    let active = try await host.handle()
                    #expect(active == handle)
                    throw TransportExit.expected
                })
            Issue.record("the injected transport error must reach its caller")
        } catch TransportExit.expected {
            // This error can only originate from the injected transport closure.
            // An extra listener would prevent this bounded path from completing.
        }
        let stillOpen = try await host.handle()
        #expect(stillOpen == handle, "the resident does not own or replace the host estate")
        try await host.closeEstate()
    }
}
