// CorpusContentStore.swift
//
// The full canonical-content authority (standalone mode).

import Foundation

/// The full canonical-content authority — the standalone-mode surface.
/// In attached mode content mutation flows through GLK/LocusKit verbs and
/// source changes; nothing conforms to this protocol on the attached path
/// (`CorpusContentConfiguration` rejects it structurally).
public protocol CorpusContentStore: CorpusContentSource {
    /// Insert or update canonical content. Computes the digest, bumps the
    /// revision iff the text changed, and journals an upsert change.
    /// Re-putting identical text is a no-op (same record back, no new
    /// change entry) — the idempotence anchor.
    @discardableResult
    func put(_ text: String, id: CorpusContentID, now: Date) async throws -> CorpusContentRecord

    /// Remove canonical content and journal a remove change carrying the
    /// removed revision. Removing an absent ID is a no-op.
    func remove(id: CorpusContentID, now: Date) async throws
}
