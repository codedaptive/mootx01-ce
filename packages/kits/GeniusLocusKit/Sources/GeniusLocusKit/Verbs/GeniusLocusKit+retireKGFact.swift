import Foundation
import IntellectusLib
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    // MARK: - retireKGFact

    /// Retire a KGFact by transitioning its state to withdrawn.
    ///
    /// Retirement is a state transition (not a delete): the row remains in the
    /// estate for audit purposes. `State.withdrawn` (rawValue 18) is a declared
    /// Cluster-B state, not Cluster A, so it exits the active-recall filter in
    /// `allKGFacts`. Routes through
    /// `DrawerStore.withdrawKGFact` directly —
    /// `Estate.withdraw` is Drawer-specific and does not handle KGFact rowIDs.
    ///
    /// After the withdrawal commits, the fact's span vectors are deleted
    /// under every encoder lane and its bit 14 (`factVectorsIndexed`)
    /// cleared (`deleteFactVectors`). A failed delete does not fail the
    /// retirement, which has already committed: the bit stays set and the
    /// span-encode duty's retired-fact sweep deletes the rows.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen`, or
    ///   `VerbError.underlyingEstateFailure` if the row is not found, or
    ///   `VerbError.underlyingStorageFailure` if the store cannot be read.
    func retireKGFact(
        _ handle: EstateHandle,
        rowID: String,
        changedBy: String,
        reason: String? = nil,
        now: Date
    ) async throws {
        let store = try await ensureKGStore(for: handle, now: now)

        // Sensitivity ceiling: refuse .restricted/.secret targets
        // by producing the same error the absent-fact path produces through
        // remap. Explicit switch (not isBulkExportable) so a future change to
        // the bulk-export tier cannot silently shift this security boundary.
        // The ceiling check precedes the do-catch block so the VerbError is
        // thrown directly without double-wrapping. A genuine read ERROR from the
        // store must propagate (fail-closed) rather than being swallowed; only
        // a nil return (absent row) is tolerated.
        let existingFactForCeiling: KGFact?
        do {
            existingFactForCeiling = try await store.getKGFact(id: rowID)
        } catch {
            throw remap(verb: "retireKGFact", estateID: handle.estateUUID.uuidString, error: error)
        }
        if let existingFact = existingFactForCeiling {
            switch existingFact.adjectiveSensitivity {
            case .restricted, .secret:
                throw remap(
                    verb: "retireKGFact",
                    estateID: handle.estateUUID.uuidString,
                    error: LocusKitError.invalidContent("kgFact not found: \(rowID)")
                )
            case .normal, .elevated:
                break
            }
        }

        do {
            try await store.withdrawKGFact(id: rowID, changedBy: changedBy, reason: reason, now: now)
        } catch {
            throw remap(verb: "retireKGFact", estateID: handle.estateUUID.uuidString, error: error)
        }

        if let vectorStore = vectorStores[handle] {
            do {
                try await deleteFactVectors(handle, store: vectorStore, factID: rowID)
            } catch {
                GLKLog.kit.warning(
                    "retireKGFact: span vector delete for fact \(rowID, privacy: .public) failed (\(error, privacy: .public)) — the span-encode duty's retired-fact sweep retries")
            }
        }
    }
}
