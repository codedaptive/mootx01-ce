import EngramLib
import Foundation
import IntellectusLib
import PersistenceKit
import SubstrateML
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

public extension Estate {
    // MARK: - learn

    /// Bring an external reference into the estate, grounded against its
    /// source. Per spec § 7.8.2 / cookbook §10.9.
    ///
    /// The reference's genuine lattice anchor is derived from
    /// `frame.source` — a `SourceCatalogEntry` carries the source's
    /// classified lattice position, which the learned reference inherits.
    /// No sentinel anchor is ever fabricated. The verb:
    ///
    /// 1. Validates `frame.handle` is non-empty — the only fail-loud path
    ///    on a normal beta call. An empty handle is genuinely invalid input
    ///    (`LocusKitError.invalidContent`).
    /// 2. Catalogs `frame.source` durably if no entry already holds its
    ///    handle (so the same source is cataloged once and reused), then
    ///    resolves the catalog entry whose anchor the reference inherits.
    /// 3. Writes a `LearnedReference` anchored to the catalog entry's
    ///    genuine anchor, with `sourceCatalogID` pointing at it and the
    ///    operational bitmap encoding `mode` (bit 12) and `refreshPolicy`
    ///    (bits 0–5) per cookbook § 2.4.
    ///
    /// - Parameters:
    ///   - frame: learn slots (source, handle, mode, refresh policy).
    ///   - now: deterministic write timestamp.
    /// - Returns: the persisted `LearnedReference`.
    /// - Throws: `LocusKitError.invalidContent` if `frame.handle` is empty;
    ///   substrate errors from the underlying writes.
    func learn(_ frame: LearnFrame, now: Date) async throws -> LearnedReference {
        // Fail loud only on genuinely invalid input. An empty reference
        // handle has nothing to point at — there is no reference to learn.
        guard !frame.handle.isEmpty else {
            throw LocusKitError.invalidContent("learn: handle must not be empty")
        }

        // Resolve (or catalog) the source. The source carries the genuine
        // anchor; cataloging is idempotent by source handle so repeated
        // learns from one source share a single catalog entry.
        let catalogEntry: SourceCatalogEntry
        if let existing = try await store.sourceCatalogEntry(forHandle: frame.source.handle) {
            catalogEntry = existing
        } else {
            try await store.addSourceCatalogEntry(frame.source)
            catalogEntry = frame.source
        }

        // Encode mode (bit 12) and refresh policy (bits 0–5) into the
        // operational bitmap per cookbook § 2.4. The source acquisition
        // axis (bits 13–18) maps from the catalog entry's kind so the
        // reference records the channel it arrived through.
        var operational: Int64 = 0
        operational = BitField.writeField(
            Int64(frame.refreshPolicy.rawValue), into: operational, shift: 0, width: 6)
        operational = BitField.writeFlag(
            frame.mode == .byIngestion, into: operational, bit: 12)
        operational = BitField.writeField(
            Int64(catalogEntry.kind.rawValue), into: operational, shift: 13, width: 6)

        let reference = LearnedReference(
            id: UUID().uuidString,
            sourceCatalogID: catalogEntry.id,
            handle: frame.handle,
            // Genuine anchor, inherited from the source's catalog entry —
            // never a sentinel.
            latticeAnchor: catalogEntry.latticeAnchor,
            operationalBitmap: operational,
            addedBy: "learn",
            filedAt: now
        )
        try await store.addLearnedReference(reference)
        return reference
    }
}
