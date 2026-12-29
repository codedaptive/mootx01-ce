// DrawerStore+addKGFact.swift
//
// `addKGFact`: Insert a KGFact.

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
    /// Insert a KGFact. Conflicting ids surface as duplicateKey.
    ///
    /// `sourceDrawerID` may be `""` as an "unanchored fact" sentinel — used by
    /// the MCP surface when the caller asserts a freestanding triple not
    /// extracted from a specific drawer. Non-empty values are validated as usual.
    ///
    /// The fact's `adjectiveBitmap` must be one a row may hold
    /// (`FactSourceRegrade.unfileableAccess`): a sensitivity field (bits 6-11)
    /// that is one of the four tiers, a trust field (bits 18-23) that is a
    /// declared trust raw 0-6, and never secret with public exportability,
    /// I-22 (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver, Refusals). Anything else
    /// throws `LocusKitError.invalidContent` naming the field, never the value,
    /// before any write: the inbound seam refuses the same bitmaps from a peer,
    /// so a fact filed here with one would be refused by every peer.
    ///
    /// Telemetry: emits `locuskit.kgfact.add_count` when monitoring is
    /// enabled. Off by default; the emit call short-circuits after a
    /// single Atomic<Bool> load when disabled.
    public func addKGFact(_ f: KGFact) async throws {
        try Self.validateNonEmpty(f.subject, label: "subject")
        try Self.validateNonEmpty(f.predicate, label: "predicate")
        try Self.validateNonEmpty(f.object, label: "object")
        if let detail = FactSourceRegrade.unfileableAccess(f.adjectiveBitmap) {
            throw LocusKitError.invalidContent(detail)
        }
        // sourceDrawerID = "" is the "not anchored to a specific drawer" sentinel;
        // non-empty values are admitted as-is (same leniency as the other fields'
        // validateNonEmpty checks, which accept non-empty strings without
        // additional whitespace trimming).
        _ = try await storage.rowStore.insert(
            table: "kg_facts", values: Self.kgFactValues(f))
        // Emit KGFact-add metric using the inserted noun's filedAt (S-92).
        // Tracks knowledge-graph growth rate per estate.
        emitKGFactAdd(
            now: f.filedAt.timeIntervalSince1970,
            estateTag: estateUuid.uuidString
        )
    }
}
