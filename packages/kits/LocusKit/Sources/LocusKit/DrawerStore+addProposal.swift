// DrawerStore+addProposal.swift
//
// `addProposal`: Insert a Proposal.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Insert a Proposal. The lattice anchor is required per cookbook
    /// §2.7 (I-16): an empty `udcCode` is rejected with
    /// `LocusKitError.invalidContent` before the insert, mirroring the
    /// capture-path guard in `Estate+capture.swift`. `targetRowID` is NOT
    /// validated non-empty — a brand-new-object proposal (target object
    /// type `.noneBrandNew`) legitimately has no existing target row.
    /// Conflicting ids surface as duplicateKey.
    public func addProposal(_ p: Proposal) async throws {
        try Self.validateNonEmpty(p.latticeAnchor.udcCode, label: "latticeAnchor.udcCode")
        _ = try await storage.rowStore.insert(
            table: "proposals", values: Self.proposalValues(p))
    }

    private static func proposalValues(_ p: Proposal) -> [String: TypedValue] {
        [
            "id": .text(p.id),
            "targetRowID": .text(p.targetRowID),
            "justification": p.justification.map { TypedValue.text($0) } ?? .null,
            "candidateState": .bitmap(p.candidateState),
            "adjectiveBitmap": .bitmap(p.adjectiveBitmap),
            "operationalBitmap": .bitmap(p.operationalBitmap),
            "provenanceBitmap": .bitmap(p.provenanceBitmap),
            "udcCode": .text(p.latticeAnchor.udcCode),
            "udcFacets": p.latticeAnchor.udcFacets.map { TypedValue.text($0) } ?? .null,
            "wikidataQID": p.latticeAnchor.wikidataQID.map { TypedValue.text($0) } ?? .null,
            "wikidataQidsSecondary": p.latticeAnchor.wikidataQidsSecondary.map { TypedValue.text($0) } ?? .null,
            "filedAt": .timestamp(p.filedAt)
        ]
    }
}
