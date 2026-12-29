// DrawerCorruptLineageIDReadBackTests+TextForms.swift

import Foundation
import Testing
import PersistenceKitSQLite
import SQLite3
@testable import LocusKit
import PersistenceKit
import PersistenceKitInMemory

extension DrawerCorruptLineageIDReadBackTests {
    @Test("lineageID decodes only the 36-byte hyphenated form, either case (LOCUSKIT_SPEC B-7c)")
    func lineageIDAcceptsOnlyHyphenatedUUIDText() async throws {
        let url = TestStorage.tempURL()

        let lineage = try #require(UUID(uuidString: "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D"))
        let drawerID = TestStorage.tid("lineage-forms-d1")
        do {
            let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
            try await store.addDrawer(sampleDrawer(id: "lineage-forms-d1", lineageID: lineage),
                                      now: corruptReadBackT(1_700_000_000))
        }
        // The Rust port writes the lowercase spelling. Neither port reads the other
        // forms, so both agree on which rows decode.
        let cases: [(String, Bool)] = [
            ("a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d", true),
            ("a1b2c3d4e5f64a7b8c9d0e1f2a3b4c5d", false),
            ("{a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d}", false),
            ("urn:uuid:a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d", false),
        ]
        for (text, accepted) in cases {
            try rawExec(url, """
                UPDATE "drawers" SET "lineageID" = '\(text)'
                WHERE "id" = '\(drawerID)'
                """)
            let store = try await TestStorage.openStore(url)
            if accepted {
                #expect(try await store.getDrawer(id: drawerID)?.lineageID == lineage, "\(text)")
            } else {
                await #expect(throws: LocusKitError.corruptStoredValue(
                    table: "drawers", column: "lineageID", storedText: text
                )) {
                    _ = try await store.getDrawer(id: drawerID)
                }
            }
        }
    }

    /// Foundation's `UUID(uuidString:)` alone accepts a hyphenated UUID followed
    /// by NUL and a tail; the lineage decode refuses it. SQLite stores and reads
    /// the whole text (PERSISTENCEKIT_SPEC 1.40.0).
    @Test("a NUL-tailed lineageID is corrupt on SQLite (LOCUSKIT_SPEC B-7c)")
    func nulTailedLineageIDThrowsOnSQLite() async throws {
        let url = TestStorage.tempURL()
        let drawerID = TestStorage.tid("lineage-nul-d1")
        do {
            let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
            try await store.addDrawer(sampleDrawer(id: "lineage-nul-d1"), now: corruptReadBackT(1_700_000_000))
        }
        try rawExec(url, """
            UPDATE "drawers" SET "lineageID" = 'A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D' || char(0) || 'x'
            WHERE "id" = '\(drawerID)'
            """)
        let store = try await TestStorage.openStore(url)
        await #expect(throws: LocusKitError.corruptStoredValue(
            table: "drawers", column: "lineageID",
            storedText: "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D\u{0}x"
        )) {
            _ = try await store.getDrawer(id: drawerID)
        }
    }

    @Test("a NUL-tailed lineageID is corrupt in memory (LOCUSKIT_SPEC B-7c)")
    func nulTailedLineageIDThrowsInMemory() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let drawerID = TestStorage.tid("lineage-nul-d2")
        try await store.addDrawer(sampleDrawer(id: "lineage-nul-d2"), now: corruptReadBackT(1_700_000_000))
        let text = "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D\u{0}x"
        _ = try await storage.rowStore.update(
            table: "drawers",
            values: ["lineageID": .text(text)],
            where: .eq(Column(table: "drawers", name: "id"), .text(drawerID)))
        await #expect(throws: LocusKitError.corruptStoredValue(
            table: "drawers", column: "lineageID", storedText: text
        )) {
            _ = try await store.getDrawer(id: drawerID)
        }
    }
}
