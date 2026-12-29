import Foundation
import Testing
@testable import LocusKit

/// Persistence coverage for the diary `operationalBitmap` column
/// per spec § 5.6.
///
/// Bit layout under test (per spec § 5.6, low-to-high):
///   bits 0–3   DiaryEventClass      (4 bits, contiguous, 12 cases)
///   bits 4–6   DiarySeverity        (3 bits, scale-gapped 0/2/4/6)
///   bits 7–9   DiaryActorClass      (3 bits, contiguous, 5 cases)
///   bits 10–12 DiaryBatchMembership (3 bits, contiguous, 4 cases)
///   bit  13    requiresFollowup     (1 bit, exclusive)
///
/// Mirrors `TunnelBitmapTests.swift`: SQLite-backed tests round-trip through
/// `DrawerStore.addDiaryEntry` / `getDiaryEntry`.
@Suite("DiaryBitmapTests", .scratchDirectory)
struct DiaryBitmapTests {

    private func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    private func freshStoreURL() -> URL {
        let base = TestScratch.directory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        return base.appendingPathComponent("store.sqlite")
    }

    /// Composite fixture per spec § 5.6:
    ///   eventClass = .learn        (raw 6,  bits 0–3)   = 0x0006
    ///   severity   = .warning      (raw 4,  bits 4–6)   = 0x0040
    ///   actorClass = .mcpAgent     (raw 2,  bits 7–9)   = 0x0100
    ///   batch      = .batchMember  (raw 2,  bits 10–12) = 0x0800
    ///   followup   = true          (bit 13)             = 0x2000
    ///   operationalBitmap                               = 0x2946
    @Test("addDiaryEntry + getDiaryEntry round-trips operationalBitmap 0x2946 and all five accessors")
    func compositeBitmapSQLiteRoundTrip() async throws {
        let store = try await DrawerStore(storage: TestStorage.sqlite(freshStoreURL()), now: TestInstant.now)
        let original = DiaryEntry(
            id: "d-composite",
            agentName: "bilby",
            entry: "fixture",
            topic: "test",
            wing: "wing_bilby",
            room: "diary",
            filedAt: t(1_700_000_000),
            embeddingModelID: "test-model",
            operationalBitmap: 0x2946
        )
        try await store.addDiaryEntry(original)
        let loaded = try #require(try await store.getDiaryEntry(id: original.id))
        #expect(loaded.operationalBitmap == 0x2946)
        #expect(loaded.eventClass == .learn)
        #expect(loaded.severity == .warning)
        #expect(loaded.actorClass == .mcpAgent)
        #expect(loaded.batchMembership == .batchMember)
        #expect(loaded.requiresFollowup == true)
    }

    @Test("addDiaryEntry without operationalBitmap defaults to 0 and zero-case accessors")
    func defaultZeroPersistence() async throws {
        let store = try await DrawerStore(storage: TestStorage.sqlite(freshStoreURL()), now: TestInstant.now)
        let original = DiaryEntry(
            id: "d-default",
            agentName: "bilby",
            entry: "fixture",
            topic: "test",
            wing: "wing_bilby",
            room: "diary",
            filedAt: t(1_700_000_000),
            embeddingModelID: "test-model"
        )
        try await store.addDiaryEntry(original)
        let loaded = try #require(try await store.getDiaryEntry(id: original.id))
        #expect(loaded.operationalBitmap == 0)
        #expect(loaded.eventClass == .capture)
        #expect(loaded.severity == .trace)
        #expect(loaded.actorClass == .user)
        #expect(loaded.batchMembership == .standalone)
        #expect(loaded.requiresFollowup == false)
    }

    @Test("DiarySeverity is Comparable for retrieval filters")
    func severityComparable() {
        // Retrieval filters use >= on severity: .warning excludes .trace and
        // .info, and includes .warning and .error.
        #expect(DiarySeverity.warning > DiarySeverity.info)
        #expect(DiarySeverity.error >= DiarySeverity.warning)
        #expect(DiarySeverity.trace < DiarySeverity.warning)
    }
}
