// AdminPlaneProvisionClockTests.swift
//
// The UDS admin dispatch stamps a real SQLite estate using the host's injected clock.
// rust/tests/integration/estate_admin_provision_now_tests.rs pins 1_765_000_000 s;
// The Rust route twin, admin_plane.rs's
// admin_provision_over_uds_stamps_whole_second_manifest_from_route_clock, bounds the stamp by
// wall clock because Rust's HTTP read API has no clock seam.

#if canImport(Security)
import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport
@_spi(Testing) import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

@Suite("Admin plane — provision clock")
struct AdminPlaneProvisionClockTests {
    @Test("UDS provision stamps the manifest with the injected clock in whole seconds")
    func provisionUsesInjectedClock() async throws {
        try await withPostureFixture { fx in
            try await withSharedIntellectusLock {
                try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                    try writeDefaultCatalog(encryption: .plaintext)
                    let config = hostConfig(fx, posture: .defaultEstate)
                    let host = makeTestHost(
                        config: config, items: fx.items,
                        startInstant: Date(timeIntervalSince1970: 1000),
                        clock: { Date(timeIntervalSince1970: 1_765_000_000.75) })
                    var failure: Error?
                    do {
                        try await host.start()
                        let body = try APIJSON.encode(provisionRequest(backend: "SQLite", name: "ClockScratch"))
                        let json = try #require(String(data: body, encoding: .utf8))
                        let response = await udsRoundTripToClose(
                            socketPath: config.controlSocketPath,
                            request: "/api/control/estate/provision\t\(json)\n")
                        let result = try JSONDecoder().decode(
                            EstateAdminResult.self, from: Data(response.trimmingCharacters(in: .whitespacesAndNewlines).utf8))
                        try #require(result.ok)
                    } catch {
                        failure = error
                    }
                    await host.stop()
                    if let failure { throw failure }

                    let names = estateFileNames(in: fx.estates)
                    try #require(names.count == 1)
                    let file = fx.estates.appendingPathComponent(try #require(names.first))
                    let storage = try SQLiteStorage(configuration: EstateConfiguration(
                        estateID: UUID(), backend: .sqlite(url: file)))
                    let expected = Date(timeIntervalSince1970: 1_765_000_000)
                    let store = try await DrawerStore(storage: storage, frozen: true, now: expected)
                    let manifest = try await store.readManifest()
                    #expect(manifest.createdAt == expected)
                    #expect(manifest.lastModified == expected)
                    await storage.close()
                }
            }
        }
    }
}
#endif
