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
    // MARK: - mutate

    /// Apply a named mutation to a drawer in the estate addressed by
    /// `handle`.
    ///
    /// Dispatches to `LocusKit.Estate.mutate(rowID:kind:payload:now:)`, which
    /// implements every `MutationKind` as a real transition through the
    /// established mutate machinery (bitmap mutation + one sealed audit row):
    ///   - `.confirm` moves the confirmation axis (provenance bits 18–23)
    ///     to `.userConfirmed`.
    ///   - `.reject` / `.contest` / `.resolve` / `.supersede` / `.revive`
    ///     (and `.accept`) move the row's `State` axis through the canonical
    ///     lifecycle automaton (cookbook §9.2), each guarded by its legal
    ///     source state.
    ///
    /// An illegal source state fails loud: the GLK boundary maps a
    /// `LocusKitError.disciplineViolation` from a lifecycle guard or the
    /// automaton to `VerbError.disciplineViolation` with raw belief states
    /// unchanged. A guard's `LocusKitError.invalidContent` remains
    /// `VerbError.underlyingEstateFailure(verb: "mutate", …)`.
    ///
    /// `.revive` accepts a decayed, withdrawn or expired source, and a
    /// superseded source only when no living successor holds its lineage
    /// head. A live, rejected or tombstoned source, or a superseded source
    /// whose successor still lives, fails loud per the validator (see
    /// `LocusKit.Estate.mutate`).
    ///
    /// - Parameter now: the caller's instant (SPEC I-8). LocusKit's audit
    ///   row and GLK's derived-source fold carry it.
    func mutate(_ handle: EstateHandle, _ frame: MutateFrame, now: Date) async throws {
        try requireMounted(handle, verb: "mutate")
        let estate = try estate(for: handle)
        let previous = try await estate.drawerById(rowID: frame.rowID)
        let current: Drawer?
        do {
            try await estate.mutate(rowID: frame.rowID, kind: frame.kind, payload: frame.payload, now: now)
            current = try await estate.drawerById(rowID: frame.rowID)
        } catch {
            throw remap(verb: "mutate", estateID: handle.estateUUID.uuidString, error: error)
        }
        try await foldDerivedSourceMutation(handle, previous: previous, current: current, now: now)
    }
}
