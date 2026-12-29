// AriaV2DreamTests+SessionID.swift: the admission session id reaching the dream audit markers, and minted session ids.
import AriaMCPWire
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
// LocusKit declares a ProposeFrame too; the dream report carries this one.
import struct GeniusLocusKit.ProposeFrame
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP

/// A fresh storage did not classify as new, so there is no token to create its
/// estate's current layout with.
private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

extension AriaV2DreamTests {
    /// V1 (pass-through): the session id on the admission reaches the estate
    /// audit log unchanged. One real `moot_dream` run, driven through
    /// `AriaV2Dream.GeniusLocusLower` on a fresh estate, writes a `dreamStart`
    /// and a `dreamEnd` marker, and both carry `reason == "session=<id>"` with
    /// the admission's id. No dream marker carries any other session reason.
    ///
    /// The estate is opened as a new database:
    /// the new-database token minted before `Estate.create`, `kit.open`,
    /// `GLKMigrationCatalog.createCurrentLayout` with that token, then
    /// `wireGLKSubstores`. The lower rebuilds derived accelerators and runs the
    /// association sweep, so it needs that wiring. The suite's stub lowers
    /// never touch the estate and do not need it.
    @Test("admission sessionID reaches the dreamStart and dreamEnd audit markers unchanged")
    func admissionSessionIDReachesDreamMarkers() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "dream-session-test")
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(
            kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)

        let admission = AriaV2Dream.Admission(
            estateID: handle.estateUUID, handle: handle, callerBinding: "test-caller",
            authorizationGeneration: "test-generation",
            now: now,
            sessionID: dreamTestSessionID)
        let service = AriaV2Dream.Service(
            authority: DreamAuthority(admission: admission),
            lower: AriaV2Dream.GeniusLocusLower(kit: kit))
        let result = try await service.execute(arguments: .object([:]))
        // A refused run can still have written the dreamStart marker before it
        // failed, so the marker checks below would pass for the wrong reason.
        // Pin the run as completed first.
        #expect(result.objectValue?["isError"] == .bool(false))

        let events = try await kit.auditEvents(handle, after: nil, limit: 10_000)
        let dreamEvents = events.filter { $0.verb == "dreamStart" || $0.verb == "dreamEnd" }
        let expectedReason = "session=\(dreamTestSessionID)"
        #expect(dreamEvents.contains { $0.verb == "dreamStart" && $0.reason == expectedReason },
                "a dreamStart marker must carry reason \(expectedReason)")
        #expect(dreamEvents.contains { $0.verb == "dreamEnd" && $0.reason == expectedReason },
                "a dreamEnd marker must carry reason \(expectedReason)")
        #expect(dreamEvents.allSatisfy { $0.reason == expectedReason },
                "every dream marker must carry the admission session id; got \(dreamEvents.map(\.reason))")
    }

    /// V2 (form): `AriaV2Dream.mintSessionID()` returns a lowercase hyphenated
    /// UUID string. It is 36 characters long, has hyphens at offsets 8, 13, 18
    /// and 23, and every other character is a lowercase hexadecimal digit. The
    /// check walks the characters against fixed sets instead of matching a
    /// regular expression, so it depends only on the standard library. Two
    /// consecutive mints must also differ, because each dream run needs its own
    /// session id.
    @Test("mintSessionID returns a lowercase 8-4-4-4-12 hyphenated id, and two mints differ")
    func mintedSessionIDHasCanonicalFormAndVaries() {
        let id = AriaV2Dream.mintSessionID()
        let chars = Array(id)
        #expect(chars.count == 36, "session id must be 36 characters; got \(chars.count)")

        let hyphenOffsets: Set<Int> = [8, 13, 18, 23]
        let hexDigits = Set("0123456789abcdef")
        let offending = chars.enumerated().filter { entry in
            hyphenOffsets.contains(entry.offset)
                ? entry.element != "-"
                : !hexDigits.contains(entry.element)
        }.map { $0.offset }
        #expect(offending.isEmpty,
                "offsets that break the 8-4-4-4-12 lowercase hex form: \(offending); id was \(id)")

        let first = AriaV2Dream.mintSessionID()
        let second = AriaV2Dream.mintSessionID()
        #expect(first != second, "two mints must differ; both were \(first)")
    }
}
