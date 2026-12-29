// TemplateMaskTests+RowCodec.swift
// The KGFact row codec stores template_bitmap and reads it back through DrawerStore.
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

extension TemplateMaskTests {
    @Test("the row codec stores and reads template_bitmap")
    func rowRoundTrip() async throws {
        let url = TestStorage.tempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        let fact = KGFact(id: TestStorage.tid("mask-fact"), subject: "Ann", predicate: "works_at",
            object: "Acme", sourceDrawerID: "", templateBitmap: (1 << 9) | (1 << 62), filedAt: Self.filedAt)
        try await store.addKGFact(fact)
        let loaded = try #require(try await store.getKGFact(id: fact.id))
        #expect(loaded.templateBitmap == fact.templateBitmap)
        #expect(loaded.templateBits == [9, 62])
    }
}
