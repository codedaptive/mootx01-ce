import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

extension JsonImportSubjectTests {

    // MARK: Subject write and report counts

    @Test("all subjects provided → subjectsProvided equals record count, debt zero")
    func allSubjectsProvided() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = JsonImportBridge(kit: kit)
        let url = try tempSeedFile("""
        {"format_version":1,"name":"subj-all","records":[
          {"id":"s1","content":"First record.","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "subject":"First."},
          {"id":"s2","content":"Second record.","event_time":"2026-01-01T00:00:01Z","room":"rm",
           "subject":"Second."}
        ]}
        """)
        defer { try? FileManager.default.removeItem(at: url) }
        let report = try await bridge.importSeed(
            at: url, into: handle, now: Date(timeIntervalSince1970: 1_790_000_000))
        #expect(report.subjectsProvided == 2)
        #expect(report.subjectsDebt == 0)
    }

    @Test("no subjects provided → subjectsDebt equals record count, provided zero")
    func noSubjectsProvided() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = JsonImportBridge(kit: kit)
        let url = try tempSeedFile("""
        {"format_version":1,"name":"subj-none","records":[
          {"id":"n1","content":"No subject here.","event_time":"2026-01-01T00:00:00Z","room":"rm"},
          {"id":"n2","content":"Nor here.","event_time":"2026-01-01T00:00:01Z","room":"rm"}
        ]}
        """)
        defer { try? FileManager.default.removeItem(at: url) }
        let report = try await bridge.importSeed(
            at: url, into: handle, now: Date(timeIntervalSince1970: 1_790_000_000))
        #expect(report.subjectsProvided == 0)
        #expect(report.subjectsDebt == 2)
    }

    @Test("mixed subjects: provided + debt sum to record count")
    func mixedSubjects() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = JsonImportBridge(kit: kit)
        let url = try tempSeedFile("""
        {"format_version":1,"name":"subj-mixed","records":[
          {"id":"m1","content":"Has a subject.","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "subject":"Has one."},
          {"id":"m2","content":"No subject.","event_time":"2026-01-01T00:00:01Z","room":"rm"},
          {"id":"m3","content":"Also a subject.","event_time":"2026-01-01T00:00:02Z","room":"rm",
           "subject":"Also one."}
        ]}
        """)
        defer { try? FileManager.default.removeItem(at: url) }
        let report = try await bridge.importSeed(
            at: url, into: handle, now: Date(timeIntervalSince1970: 1_790_000_000))
        #expect(report.subjectsProvided == 2)
        #expect(report.subjectsDebt == 1)
        #expect(report.subjectsProvided + report.subjectsDebt == report.drawersWritten)
    }

    @Test("provided subject is written with import-v1 pipeline tier")
    func subjectPipelineTier() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = JsonImportBridge(kit: kit)
        let url = try tempSeedFile("""
        {"format_version":1,"name":"subj-tier","records":[
          {"id":"t1","content":"Check the tier.","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "subject":"Tier check."}
        ]}
        """)
        defer { try? FileManager.default.removeItem(at: url) }
        // The import and recall instant, after openEstate's open instant.
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        _ = try await bridge.importSeed(at: url, into: handle, now: now)

        // Recall the drawer and confirm subject and pipeline version.
        let drawers = try await kit.recall(
            handle,
            RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full, limit: 10), now: now)
        let drawer = try #require(drawers.first { $0.content == "Check the tier." })
        #expect(drawer.subject == "Tier check.")
        #expect(drawer.subjectPipelineVersion == DrawerStore.subjectPipelineImportV1)
    }

    @Test("import is deterministic: two runs on identical seeds produce identical drawers")
    func importDeterminism() async throws {
        // Two separate estates, same seed — drawer subjects must match.
        let seedJSON = """
        {"format_version":1,"name":"det-subj","records":[
          {"id":"d1","content":"Determinism check.","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "subject":"Det check."},
          {"id":"d2","content":"Second record.","event_time":"2026-01-01T00:00:01Z","room":"rm",
           "subject":"Second det."}
        ]}
        """
        let url = try tempSeedFile(seedJSON)
        defer { try? FileManager.default.removeItem(at: url) }

        func importIntoFreshEstate() async throws -> [String?] {
            let importNow = Date(timeIntervalSince1970: 1_767_225_600)
            let kit = GeniusLocusKit()
            let owner = OwnerCredentials(ownerIdentifier: "det-\(UUID().uuidString)")
            let storage = InMemoryStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .inMemory))
            _ = try await LocusKit.Estate.create(
                storage: storage, owner: owner, now: importNow)
            let handle = try await kit.open(storage: storage, owner: owner, now: importNow)
            let bridge = JsonImportBridge(kit: kit)
            _ = try await bridge.importSeed(at: url, into: handle, now: importNow)
            let drawers = try await kit.recall(
                handle,
                RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full, limit: 10),
                now: importNow)
            return drawers.sorted { $0.lineageID < $1.lineageID }.map(\.subject)
        }

        let run1 = try await importIntoFreshEstate()
        let run2 = try await importIntoFreshEstate()
        #expect(run1 == run2, "subjects must match across deterministic re-runs")
    }

    @Test("receipt carries subjectsProvided and subjectsDebt")
    func receiptCarriesSubjectCounts() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = JsonImportBridge(kit: kit)
        let url = try tempSeedFile("""
        {"format_version":1,"name":"subj-receipt","records":[
          {"id":"rc1","content":"With subject.","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "subject":"With."},
          {"id":"rc2","content":"Without subject.","event_time":"2026-01-01T00:00:01Z","room":"rm"}
        ]}
        """)
        defer { try? FileManager.default.removeItem(at: url) }
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        _ = try await bridge.importSeed(at: url, into: handle, now: now)

        let receipts = try await kit.readDiaryEntries(
            in: handle, agentName: VaultBridge.receiptAgentName, now: now)
        let receipt = try #require(receipts.first)
        #expect(receipt.entry.contains(#""subjectsProvided":1"#),
                "receipt must carry subjectsProvided; got: \(receipt.entry)")
        #expect(receipt.entry.contains(#""subjectsDebt":1"#),
                "receipt must carry subjectsDebt; got: \(receipt.entry)")
    }
}
