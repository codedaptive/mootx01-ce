import Foundation
import Testing
import ObserverSink
import ObserverSinkSchemaMigrations
import PersistenceKitSchemaMigrations

struct StatsStoreUpgradeTests {
    @Test(arguments: [true, false])
    func currentStoreUpgradeLeavesFileUnchanged(controlTablePresent: Bool) async throws {
        let url = try upgradeTestURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let store = try StatsStore(url: url)
        try await store.open()
        await store.close()
        try prepareCurrentUpgradeFixture(at: url, controlTablePresent: controlTablePresent)
        let before = try Data(contentsOf: url)

        let result = try await upgradeStatsStore(at: url, admission: mintSchemaUpgradeAdmission())

        #expect(result == StatsStoreUpgrade(fromVersion: 7, toVersion: 7))
        #expect(try Data(contentsOf: url) == before)
    }

    @Test(arguments: 1...6)
    func oldStoreOpenRefusesWithoutChangingFile(storedVersion: Int) async throws {
        let url = try upgradeTestURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        switch storedVersion {
        case 1: try seedV1Database(at: url)
        case 2: try seedV2Database(at: url)
        case 3: try seedV3Database(at: url)
        case 4: try seedV4Database(at: url)
        case 5: try seedV5Database(at: url)
        default: try seedV6Database(at: url, monitoring: "0", source: nil)
        }
        let before = try Data(contentsOf: url)
        let store = try StatsStore(url: url)

        await #expect(throws: ObserverSinkError.migrationRequired(stored: storedVersion, required: 7)) {
            try await store.open()
        }
        await store.close()
        #expect(try Data(contentsOf: url) == before)
    }

    @Test
    func reopeningCurrentStoreDoesNotRunMonitoringMigration() async throws {
        let url = try upgradeTestURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let first = try StatsStore(url: url)
        try await first.open()
        await first.close()
        try prepareCurrentUpgradeFixture(at: url, controlTablePresent: true)
        let reopened = try StatsStore(url: url)
        let before = try Data(contentsOf: url)

        try await reopened.open()
        await reopened.close()

        #expect(try Data(contentsOf: url) == before)
        let rows = try migrationRows(at: url)
        #expect(rows["monitoring"] == "0")
        #expect(rows["monitoring_source"] == "default")
    }

    @Test
    func upgradeStampFailureRollsBackMonitoringStep() async throws {
        let url = try upgradeTestURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        try seedV6Database(at: url, monitoring: "0", source: "default")
        try refuseLedgerStamp(at: url)

        do {
            _ = try await upgradeStatsStore(at: url, admission: mintSchemaUpgradeAdmission())
            Issue.record("Expected the ledger stamp to be refused")
        } catch {
            #expect(String(describing: error).contains("stamp refused"))
        }

        #expect(try readStoredSchemaVersion(at: url) == 6)
        let rows = try migrationRows(at: url)
        #expect(rows["monitoring"] == "0")
        #expect(rows["monitoring_source"] == "default")
    }

    @Test
    func upgradeWithoutAdmissionRefusesWithoutChangingFile() async throws {
        let url = try upgradeTestURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        try seedV6Database(at: url, monitoring: "0", source: nil)
        let before = try Data(contentsOf: url)

        do {
            _ = try await upgradeStatsStore(at: url, admission: nil)
            Issue.record("Expected schema upgrade admission refusal")
        } catch let error as SchemaUpgradeNotAdmitted {
            #expect(String(describing: error).contains("run mootx01 upgrade"))
        } catch {
            Issue.record("Unexpected error: \(error)")
        }
        #expect(try Data(contentsOf: url) == before)
    }

    @Test(arguments: [
        ("0", "default", "1", "default"),
        ("0", nil, "0", "unknown"),
        ("1", nil, "1", "default"),
        (nil, nil, nil, "default"),
        ("0", "user", "0", "user"),
        ("0", "unknown", "0", "unknown"),
        ("1", "default", "1", "default"),
        ("1", "user", "1", "user"),
    ] as [(String?, String?, String?, String?)])
    func upgradeMonitoringArms(
        monitoring: String?, source: String?, expectedMonitoring: String?, expectedSource: String?
    ) async throws {
        let url = try upgradeTestURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        try seedV6Database(at: url, monitoring: monitoring, source: source)

        let result = try await upgradeStatsStore(at: url, admission: mintSchemaUpgradeAdmission())

        #expect(result == StatsStoreUpgrade(fromVersion: 6, toVersion: 7))
        #expect(try readStoredSchemaVersion(at: url) == 7)
        #expect(try readStoredSchemaVersion(at: url, kitID: "persistence-kit-layout") == 1)
        let rows = try migrationRows(at: url)
        #expect(rows["monitoring"] == expectedMonitoring)
        #expect(rows["monitoring_source"] == expectedSource)
        let store = try StatsStore(url: url)
        try await store.open()
        await store.close()
    }

    @Test(arguments: [
        (3, StatsStoreUpgrade(fromVersion: 3, toVersion: 7)),
        (4, StatsStoreUpgrade(fromVersion: 4, toVersion: 7)),
        (5, StatsStoreUpgrade(fromVersion: 5, toVersion: 7)),
    ])
    func upgradeEarlierSchemasPreservesIndicesAndRows(version: Int, expected: StatsStoreUpgrade) async throws {
        let url = try upgradeTestURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        switch version {
        case 3:
            try seedV3Database(at: url)
        case 4:
            try seedV4Database(at: url)
        default:
            try seedV5Database(at: url)
            #expect(try readMetricSampleIndexNames(at: url) == [
                "idx_metric_samples_ts", "idx_metric_samples_dropbox_name_ts",
            ])
            try seedMetricRow(at: url, rowID: "6F1B6A2E-0C1D-4E5F-8A9B-0C1D2E3F4A5B",
                              name: "metric.alpha", value: 1.5,
                              ts: "2026-01-01T00:00:00.000Z", dropboxID: "dropbox-a")
        }

        let result = try await upgradeStatsStore(at: url, admission: mintSchemaUpgradeAdmission())

        #expect(result == expected)
        #expect(try readStoredSchemaVersion(at: url) == 7)
        #expect(try readMetricSampleIndexNames(at: url) == [
            "idx_metric_samples_ts", "idx_metric_samples_dropbox_name_ts", "idx_metric_samples_name_ts",
        ])
        if version == 5 {
            let store = try StatsStore(url: url)
            try await store.open()
            #expect(try await store.countMetrics() == 1)
            let rows = try await store.queryMetricsByNames(["metric.alpha"])
            #expect(rows.count == 1)
            #expect(rows.first?.value == 1.5)
            await store.close()
        }
    }
}
