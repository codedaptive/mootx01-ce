import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

extension AriaMCPMain {
    static func openEstate(
        kit: GeniusLocusKit,
        storage: any Storage,
        owner: OwnerCredentials,
        identityKeyStore: (any EstateIdentityKeyStore)?,
        registered: Bool,
        frozen: Bool,
        now: Date
    ) async throws -> EstateHandle {
        // Estate.create opens the schema idempotently (manifest defaults are
        // inserted only when absent), so calling it on an existing SQLite
        // or PostgreSQL estate is safe: it re-stamps owner_identifier and
        // leaves all other manifest values intact. The subsequent kit.open
        // validates the bitmap layout version and issues the EstateHandle.
        if !frozen { _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now) }
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: identityKeyStore,
                                        federate: registered, frozen: frozen, now: now)
        // This entry point creates on every open (Estate.create above is an
        // idempotent re-stamp), so the create-time default belongs here too:
        // the span encoder becomes the recall stage of an estate that names
        // no provider; an estate that already names one is left alone.
        if !frozen { try await kit.provisionDefaultEncoderIfAbsent(for: handle) }
        return handle
    }
}
