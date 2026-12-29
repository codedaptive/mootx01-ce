import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    // MARK: - acceptKGFact / declineKGFact (contract 2.0.0 C17)

    /// Accept a provisional extracted fact: clear `isProvisional` through
    /// `DrawerStore.acceptKGFact`, which records the accept in the audit log.
    /// The fact stays in recall exactly as before; only its review state
    /// changes.
    ///
    /// Shares `retireKGFact`'s sensitivity ceiling: a restricted or secret
    /// fact is refused with the absent-fact error.
    ///
    /// - Throws: `GeniusLocusKitError.factNotProvisional` when the fact is
    ///   not provisional; `VerbError.underlyingEstateFailure` when it is
    ///   absent, retired, or above the ceiling;
    ///   `VerbError.underlyingStorageFailure` when the store fails.
    func acceptKGFact(_ handle: EstateHandle, rowID: String, changedBy: String, now: Date) async throws {
        let store = try await reviewableFact(handle, rowID: rowID, verb: "acceptKGFact", now: now)
        do {
            try await store.acceptKGFact(id: rowID, changedBy: changedBy, now: now)
        } catch {
            throw remap(verb: "acceptKGFact", estateID: handle.estateUUID.uuidString, error: error)
        }
    }

    /// Decline a provisional extracted fact: retire it through the retire
    /// path (`DrawerStore.withdrawKGFact`, state withdrawn), recording the
    /// decline as the audit reason `"declined"`, or `"declined: <note>"`
    /// when the reviewer gave a note. The provisional bit stays set, so the
    /// retired row still shows it was never accepted.
    ///
    /// - Throws: as `acceptKGFact`.
    func declineKGFact(_ handle: EstateHandle, rowID: String, changedBy: String, note: String? = nil, now: Date) async throws {
        let store = try await reviewableFact(handle, rowID: rowID, verb: "declineKGFact", now: now)
        do {
            try await store.withdrawKGFact(id: rowID, changedBy: changedBy,
                                           reason: Self.declineReason(note: note), now: now)
        } catch {
            throw remap(verb: "declineKGFact", estateID: handle.estateUUID.uuidString, error: error)
        }
    }

    /// The audit reason a decline records.
    static func declineReason(note: String?) -> String {
        note.map { "declined: " + $0 } ?? "declined"
    }

    /// The store, once `rowID` names a provisional fact within the
    /// sensitivity ceiling. A read error propagates (fail-closed).
    private func reviewableFact(_ handle: EstateHandle, rowID: String, verb: String, now: Date) async throws -> DrawerStore {
        let store = try await ensureKGStore(for: handle, now: now)
        let fact: KGFact?
        do { fact = try await store.getKGFact(id: rowID) }
        catch { throw remap(verb: verb, estateID: handle.estateUUID.uuidString, error: error) }
        guard let fact, fact.adjectiveSensitivity == .normal || fact.adjectiveSensitivity == .elevated else {
            throw remap(verb: verb, estateID: handle.estateUUID.uuidString,
                        error: LocusKitError.invalidContent("kgFact not found: \(rowID)"))
        }
        guard fact.isProvisional else { throw GeniusLocusKitError.factNotProvisional(factID: rowID) }
        return store
    }
}
