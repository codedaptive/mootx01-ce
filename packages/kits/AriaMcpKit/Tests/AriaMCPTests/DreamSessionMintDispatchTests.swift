import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP

/// A fresh storage did not classify as new, so there is no token to create its
/// estate's current layout with.
private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

/// Pins the production dream session mint (rules R-139, R-149): the public v2
/// dispatcher's dream authority mints one session id per `moot_dream` call, in
/// lowercase hyphenated UUID form, and two calls get two different ids.
///
/// The calls go through `ToolDispatcher(kit:handle:)`, so the authority under
/// test is the production one, not a test stub. The ids are read back from the
/// `dreamStart` audit markers, whose reason is `session=<id>`.
@Suite("moot_dream mints a fresh lowercase session id per call", .serialized)
struct DreamSessionMintDispatchTests {

    @Test("two production moot_dream calls write two distinct lowercase hyphenated session ids")
    func productionDreamMintsDistinctLowercaseIDs() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "dream-session-mint-test")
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
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        for call in 1...2 {
            let result = try await dispatcher.dispatch(name: "moot_dream", arguments: .object([:]))
            #expect(result.objectValue?["isError"] == .bool(false), "moot_dream call \(call) must succeed: \(result)")
        }

        let events = try await kit.auditEvents(handle, after: nil, limit: 10_000)
        let prefix = "session="
        let ids = events
            .filter { $0.verb == "dreamStart" }
            .compactMap { $0.reason }
            .filter { $0.hasPrefix(prefix) }
            .map { String($0.dropFirst(prefix.count)) }

        #expect(ids.count == 2, "each moot_dream call must write one dreamStart marker with a session id; got \(ids)")
        let form = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/
        for id in ids {
            #expect(id.wholeMatch(of: form) != nil, "session id must be a lowercase hyphenated UUID; got \(id)")
        }
        #expect(Set(ids).count == ids.count, "each moot_dream call must mint its own session id; got \(ids)")
    }
}
