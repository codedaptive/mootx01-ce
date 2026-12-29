// DrawerIDLookupSharedTests+NativeBatches.swift
// Over 150 lines: the three native-UUID batch tests and the fixture helpers only they use stay together.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerIDLookupSharedTests {

    // MARK: - 21. Native UUID batches keep both physical copies (InMemory)

    /// A batch read returns both physical copies of one UUID, a native UUID row and its lowercase text
    /// row, once each, for any mix of spellings and repeated requests, led by the first caller id's exact
    /// spelling whichever row was created first. The rows are left as stored.
    @Test("native_uuid_store_batches_preserve_physical_copies")
    func native_uuid_store_batches_preserve_physical_copies() async throws {
        let requests = [[vectorUpper, vectorLower, vectorUpper, vectorLower], [vectorUpper],
                        [vectorLower], [vectorLower, vectorLower, vectorUpper]]
        for nativeFirst in [true, false] {
            let h = try await lookupNativeFixture(nativeFirst: nativeFirst)
            let before = try await lookupRows(h.base, "drawers", "id", [vectorUpper, vectorLower])
            for request in requests {
                let label = "nativeFirst \(nativeFirst) request \(request)"
                let found = try await h.store.getDrawers(ids: request)
                #expect(found.count == 2, "\(label): each physical copy is returned once")
                #expect(Set(found.map(\.content)) == ["native copy", "text copy"],
                        "\(label): both copies keep their own content")
                #expect(Set(found.map(\.id)) == [vectorUpper, vectorLower],
                        "\(label): the native copy is returned as uppercase text, the text copy as stored")
                expectNativeCopyOrder(found, request, .full, label)
            }
            #expect(try await lookupRows(h.base, "drawers", "id", [vectorUpper, vectorLower]) == before,
                    "nativeFirst \(nativeFirst): the batch reads write nothing, both rows keep their stored identity")
        }
    }

    /// Full, structured and bitmap-only batch reads each return both physical copies in priority order for
    /// either request order and either row-creation order. Structured and bitmap-only reads carry no
    /// content, so their order is checked on the ids and subject markers.
    @Test("native_uuid_hydrated_batches_preserve_physical_priority")
    func native_uuid_hydrated_batches_preserve_physical_priority() async throws {
        let levels: [HydrationLevel] = [.full, .structured, .bitmapOnly]
        for level in levels {
            for nativeFirst in [true, false] {
                for request in [[vectorUpper, vectorLower], [vectorLower, vectorUpper]] {
                    let label = "\(level) nativeFirst \(nativeFirst) request \(request)"
                    let h = try await lookupNativeFixture(nativeFirst: nativeFirst)
                    let found = try await h.store.getDrawers(ids: request, hydrationLevel: level)
                    #expect(found.count == 2, "\(label): each physical copy is returned once")
                    #expect(Set(found.map(\.id)) == [vectorUpper, vectorLower],
                            "\(label): both physical identities are returned")
                    #expect(Set(found.map(\.subject)) == ["native subject", "text subject"],
                            "\(label): each copy's subject markers are returned")
                    if level == .full {
                        #expect(Set(found.map(\.content)) == ["native copy", "text copy"],
                                "\(label): full reads carry each copy's content")
                    }
                    expectNativeCopyOrder(found, request, level, label)
                }
            }
        }
    }

    /// An estate batch read, bare and at every hydration level, keeps both physical copies of one UUID in
    /// priority order whichever spelling the caller asks by and whichever row was created first. A one-id
    /// batch leads with the copy `getDrawer(id:)` selects for that id.
    @Test("native_uuid_estate_batch_preserves_priority")
    func native_uuid_estate_batch_preserves_priority() async throws {
        let levels: [HydrationLevel] = [.full, .structured, .bitmapOnly]
        let requests = [[vectorUpper, vectorLower], [vectorLower, vectorUpper, vectorUpper], [vectorUpper], [vectorLower]]
        for nativeFirst in [true, false] {
            let (estate, h) = try await lookupEstateFixture("InMemory")
            try await plantNativeCopies(h, nativeFirst: nativeFirst)
            for request in requests {
                let label = "nativeFirst \(nativeFirst) request \(request)"
                let found = try await estate.getDrawers(ids: request)
                #expect(found.count == 2, "\(label): the estate keeps each physical copy once")
                #expect(Set(found.map(\.content)) == ["native copy", "text copy"],
                        "\(label): each copy keeps its content through the estate")
                #expect(Set(found.map(\.id)) == [vectorUpper, vectorLower],
                        "\(label): the estate returns both stored identities")
                expectNativeCopyOrder(found, request, .full, label)
                let single = request.count == 1 ? try await h.store.getDrawer(id: request[0]) : nil
                if request.count == 1 {
                    #expect(single != nil, "\(label): getDrawer finds a copy")
                    #expect(found.first?.id == single?.id, "\(label): the batch leads with getDrawer's copy")
                    #expect(found.first?.content == single?.content, "\(label): the leading content is getDrawer's")
                }
                for level in levels {
                    let hydrated = try await estate.getDrawers(ids: request, hydrationLevel: level)
                    #expect(hydrated.count == 2, "\(label) \(level): the estate keeps each physical copy once")
                    expectNativeCopyOrder(hydrated, request, level, "\(label) \(level)")
                    if let single {
                        #expect(hydrated.first?.id == single.id, "\(label) \(level): the batch leads with getDrawer's copy")
                        #expect(hydrated.first?.subject == single.subject,
                                "\(label) \(level): the leading subject markers are getDrawer's")
                    }
                }
            }
        }
    }
}

/// An InMemory harness holding both physical copies of the stable UUID, created in the order `nativeFirst` names.
private func lookupNativeFixture(nativeFirst: Bool) async throws -> LookupHarness {
    let h = try await lookupHarness("InMemory")
    try await plantNativeCopies(h, nativeFirst: nativeFirst)
    return h
}

/// Plants the native UUID row (its uppercase id stored as a UUID value) and a separate lowercase text row,
/// each with its own content and subject markers. `nativeFirst` picks which row is created first, so the
/// priority guards cannot pass on storage order alone.
private func plantNativeCopies(_ h: LookupHarness, nativeFirst: Bool) async throws {
    if !nativeFirst {
        try await plantSubjectDrawer(h, id: vectorLower, content: "text copy", subject: "text subject")
    }
    try await plantSubjectDrawer(h, id: vectorUpper, content: "native copy", subject: "native subject")
    try await setNativeDrawerID(h.base, id: vectorUpper)
    if nativeFirst {
        try await plantSubjectDrawer(h, id: vectorLower, content: "text copy", subject: "text subject")
    }
}

/// The native-fixture copies a batch for `request` returns, in priority order: the first caller id's exact
/// spelling leads, so an uppercase first id puts the native copy (read back as uppercase text) first and a
/// lowercase first id puts the text copy first. Each copy appears once however often it is requested.
private func nativeCopyOrder(_ request: [String]) -> (ids: [String], contents: [String], subjects: [String?]) {
    let ids = request.first == vectorUpper ? [vectorUpper, vectorLower] : [vectorLower, vectorUpper]
    return (ids,
            ids.map { $0 == vectorUpper ? "native copy" : "text copy" },
            ids.map { $0 == vectorUpper ? "native subject" : "text subject" })
}

/// Checks `found` against `nativeCopyOrder(request)` at `level`: ordered ids and subjects always, ordered
/// content at `.full`, and empty content for the projections that leave the content column out.
private func expectNativeCopyOrder(_ found: [Drawer], _ request: [String], _ level: HydrationLevel, _ label: String) {
    let expected = nativeCopyOrder(request)
    #expect(found.map(\.id) == expected.ids, "\(label): the physical identities come in priority order")
    #expect(found.map(\.subject) == expected.subjects, "\(label): each copy's subject markers follow its identity")
    if level == .full {
        #expect(found.map(\.content) == expected.contents, "\(label): each copy's content follows its identity")
    } else {
        #expect(found.allSatisfy { $0.content.isEmpty }, "\(label): projected reads carry no content")
    }
}

/// A drawer carrying subject markers, which the structured projection returns with no content.
private func plantSubjectDrawer(_ h: LookupHarness, id: String, content: String, subject: String) async throws {
    let drawer = Drawer(id: id, content: content, parentNodeId: h.room, addedBy: "test",
                        filedAt: lookupEpoch, embeddingModelID: "test-model",
                        subject: subject, subjectPipelineVersion: "v1", subjectAt: lookupEpoch)
    try await h.store.addDrawer(drawer, now: lookupEpoch)
}
