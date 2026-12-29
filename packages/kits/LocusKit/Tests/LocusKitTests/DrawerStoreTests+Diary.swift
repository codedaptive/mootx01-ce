import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerStoreTests {
    // MARK: - Diary CRUD

    private func sampleDiaryEntry(
        id: String = "e1",
        agentName: String = "skippy",
        wing: String? = nil,
        filedAt: Date? = nil
    ) -> DiaryEntry {
        DiaryEntry(
            id: id,
            agentName: agentName,
            entry: "entry-\(id)",
            topic: "loci-1",
            wing: wing ?? "wing_\(agentName)",
            room: "diary",
            filedAt: filedAt ?? t(1_700_000_000),
            embeddingModelID: "minilm-v6"
        )
    }

    @Test("addDiaryEntry + getDiaryEntry round-trip")
    func addGetDiaryEntry() async throws {
        let (store, url) = try await makeStore()
        let entry = sampleDiaryEntry()
        try await store.addDiaryEntry(entry)
        let loaded = try await store.getDiaryEntry(id: entry.id)
        #expect(loaded == entry)
    }

    @Test("readDiary(agentName:lastN:) returns most-recent N, sorted DESC")
    func readDiaryRecentDesc() async throws {
        let (store, url) = try await makeStore()
        try await store.addDiaryEntry(sampleDiaryEntry(id: "a", filedAt: t(1)))
        try await store.addDiaryEntry(sampleDiaryEntry(id: "b", filedAt: t(3)))
        try await store.addDiaryEntry(sampleDiaryEntry(id: "c", filedAt: t(2)))
        let result = try await store.readDiary(agentName: "skippy", lastN: 2)
        #expect(result.map(\.id) == ["b", "c"])
    }

    @Test("readDiary(agentName:in:lastN:) filters by wing")
    func readDiaryFilteredByWing() async throws {
        let (store, url) = try await makeStore()
        try await store.addDiaryEntry(sampleDiaryEntry(id: "a",
                                                 wing: "wing_skippy",
                                                 filedAt: t(1)))
        try await store.addDiaryEntry(sampleDiaryEntry(id: "b",
                                                 wing: "wing_other",
                                                 filedAt: t(2)))
        let result = try await store.readDiary(agentName: "skippy",
                                         in: "wing_skippy",
                                         lastN: 10)
        #expect(result.map(\.id) == ["a"])
    }

    @Test("addDiaryEntry rejects empty entry text with invalidContent")
    func emptyDiaryEntryRejected() async throws {
        let (store, url) = try await makeStore()
        let e = DiaryEntry(id: "e", agentName: "s", entry: "", topic: "t",
                           wing: "w", room: "r", filedAt: t(1), embeddingModelID: "m")
        do {
            try await store.addDiaryEntry(e)
            Issue.record("expected invalidContent for empty entry")
        } catch let LocusKitError.invalidContent(message) {
            #expect(message == "entry must not be empty")
        }
    }

    @Test("addDiaryEntry rejects empty agentName with invalidContent")
    func emptyAgentNameRejected() async throws {
        let (store, url) = try await makeStore()
        let e = DiaryEntry(id: "e", agentName: "", entry: "x", topic: "t",
                           wing: "w", room: "r", filedAt: t(1), embeddingModelID: "m")
        do {
            try await store.addDiaryEntry(e)
            Issue.record("expected invalidContent for empty agentName")
        } catch let LocusKitError.invalidContent(message) {
            #expect(message == "agentName must not be empty")
        }
    }
}
