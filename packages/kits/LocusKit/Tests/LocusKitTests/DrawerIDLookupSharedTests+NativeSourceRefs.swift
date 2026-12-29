// DrawerIDLookupSharedTests+NativeSourceRefs.swift

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerIDLookupSharedTests {

    // MARK: - 17. Native UUID source references (InMemory)

    /// Source tightening regrades a fact whose `sourceDrawerID` is a native UUID value.
    @Test("native_uuid_source_refs_regrade")
    func native_uuid_source_refs_regrade() async throws {
        let h = try await lookupHarness("InMemory")
        try await plantLookupDrawer(h, id: vectorUpper)
        let fact = TestStorage.tid("native-regrade-fact")
        try await h.store.addKGFact(KGFact(id: fact, subject: "s", predicate: "p", object: "o",
                                           sourceDrawerID: vectorUpper, filedAt: lookupEpoch))
        try await setNativeSourceDrawerID(h.base, fact: fact, text: vectorUpper)
        try await h.store.mutateAdjective(drawerId: vectorUpper,
                                          newAdjective: Int64(AdjectiveSensitivity.restricted.rawValue) << 6,
                                          changedBy: "test", now: lookupEpoch.addingTimeInterval(200))
        let rows = try await lookupRows(h.base, "kg_facts", "id", [fact])
        #expect((lookupBits(rows.first?["adjectiveBitmap"]) >> 6) & 0x3f
                == Int64(AdjectiveSensitivity.restricted.rawValue),
                "the tightened native-UUID source raises the fact's tier")
    }

    /// Deleting a source's canonical values finds a fact whose `sourceDrawerID` is a native UUID value.
    @Test("native_uuid_source_refs_delete_canonical_values")
    func native_uuid_source_refs_delete_canonical_values() async throws {
        let h = try await lookupHarness("InMemory")
        try await h.base.open(schema: FactCanonicalValueStore.schemaDeclaration)
        let fact = TestStorage.tid("native-canonical-fact")
        try await h.store.addKGFact(KGFact(id: fact, subject: "s", predicate: "p", object: "o",
                                           sourceDrawerID: vectorUpper, filedAt: lookupEpoch))
        try await setNativeSourceDrawerID(h.base, fact: fact, text: vectorUpper)
        try await plantCanonicalValue(h.base, fact: fact)
        try await FactCanonicalValueStore.deleteForSource(vectorUpper, rowStore: h.base.rowStore)
        let left = try await lookupRows(h.base, "kg_fact_canonical_values", "fact_id", [fact])
        #expect(left.isEmpty, "the canonical values of the native-UUID source's fact are deleted")
    }

    /// A write requested in uppercase lands on the native UUID row and leaves its lowercase text copy alone.
    @Test("native_uuid_writes_use_storage_comparison_spelling")
    func native_uuid_writes_use_storage_comparison_spelling() async throws {
        for op in LookupDrawerWrite.allCases {
            let h = try await lookupHarness("InMemory")
            try await plantLookupDrawer(h, id: vectorUpper, content: "native copy")
            try await setNativeDrawerID(h.base, id: vectorUpper)
            try await plantLookupDrawer(h, id: vectorLower, content: "text copy")
            let before = try await lookupRows(h.base, "drawers", "id", [vectorUpper, vectorLower])
            let changed = try await op.run(h.store, vectorUpper)
            let after = try await lookupRows(h.base, "drawers", "id", [vectorUpper, vectorLower])
            #expect(changed == 1, "\(op): the uppercase request finds the native UUID row")
            #expect(after.filter(isNativeRow) != before.filter(isNativeRow), "\(op): the native UUID row is written")
            #expect(after.filter { !isNativeRow($0) } == before.filter { !isNativeRow($0) },
                    "\(op): the lowercase text copy is untouched")
        }
    }
}

/// Rewrites a fact's `sourceDrawerID` to a native UUID value, the InMemory shape of a UUID bind.
private func setNativeSourceDrawerID(_ base: any Storage, fact: String, text: String) async throws {
    try await setLookupColumn(base, "kg_facts", idColumn: "id", id: fact, "sourceDrawerID", .uuid(nativeUUID(text)))
}

/// Whether a stored row's `id` is a native UUID value rather than text.
private func isNativeRow(_ row: [String: TypedValue]) -> Bool {
    if case .uuid? = row["id"] { return true }
    return false
}

/// One canonical-value row for `fact`, as the fact extraction writes it.
private func plantCanonicalValue(_ base: any Storage, fact: String) async throws {
    _ = try await base.rowStore.insert(table: "kg_fact_canonical_values", values: [
        "fact_id": .text(fact), "catalog_id": .text("catalog"), "shape_id": .text("shape"),
        "value_type": .text("text"), "normalized_value": .text("value"),
        "payload_version": .int(1), "canonical_payload": .json(Data("{}".utf8)),
    ])
}
