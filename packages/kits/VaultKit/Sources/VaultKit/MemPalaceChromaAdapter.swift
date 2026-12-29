import Foundation

// MemPalaceChromaAdapter — the direct MemPalace → MOOTx01 importer
// (read side of the MemPalace migration lane).
//
// MemPalace persists THREE stores under one palace root (`~/.mempalace`):
//
//   1. `palace/chroma.sqlite3` — a standard ChromaDB SQLite file. Two
//      collections: `mempalace_drawers` (drawer chunks, including
//      `type=diary_entry` rows) and `mempalace_closets` (closet
//      summaries). Per-row metadata lives in `embedding_metadata`
//      (key / string_value / int_value / float_value / bool_value,
//      joined to `embeddings` by rowid); the full text rides the
//      metadata key `chroma:document`.
//   2. `tunnels.json` — explicit cross-wing links, an atomic-replace
//      JSON list (MemPalace `palace_graph.py`).
//   3. `knowledge_graph.sqlite3` — KG facts: tables `entities` and
//      `triples` (MemPalace `knowledge_graph.py`).
//
// This adapter reads all three READ-ONLY (`SQLITE_OPEN_READONLY`; the
// palace is never written) and maps every field of every store into
// `NoteIR` — the full-fidelity contract: nothing is dropped; anything
// without a native `NoteIR` home rides `frontmatter` verbatim.
//
// The per-store field tables live in the files of the functions that map
// each store: MemPalaceChromaAdapter+ChromaNote.swift,
// MemPalaceChromaAdapter+TunnelNotes.swift,
// MemPalaceChromaAdapter+KGEntityNote.swift and
// MemPalaceChromaAdapter+KGTripleNote.swift.

public struct MemPalaceChromaAdapter: VaultAdapter {

    /// Name of the ChromaDB collection holding drawer chunks.
    public var drawersCollection: String

    /// Name of the ChromaDB collection holding closet summaries.
    public var closetsCollection: String

    /// The ceilings this adapter enforces on an untrusted palace root.
    /// Configurable so a caller with a known-good oversized palace can
    /// raise them deliberately, and so the limits are testable without
    /// building a twenty-million-row fixture.
    public var limits: MemPalaceImportLimits

    public init(
        drawersCollection: String = "mempalace_drawers",
        closetsCollection: String = "mempalace_closets",
        limits: MemPalaceImportLimits = .default
    ) {
        self.drawersCollection = drawersCollection
        self.closetsCollection = closetsCollection
        self.limits = limits
    }

    // MARK: - Palace layout (relative to the palace root)

    /// `chroma.sqlite3` location under the palace root. Required.
    static let chromaRelativePath = "palace/chroma.sqlite3"

    /// `tunnels.json` location under the palace root. Optional — a palace
    /// with no explicit tunnels has no file (MemPalace `_load_tunnels`
    /// treats absence as the empty list; so does this adapter).
    static let tunnelsRelativePath = "tunnels.json"

    /// `knowledge_graph.sqlite3` location under the palace root. Optional —
    /// a palace whose KG was never populated has no file.
    static let knowledgeGraphRelativePath = "knowledge_graph.sqlite3"

    // MARK: - VaultAdapter

    /// Read one whole palace into canonical notes.
    ///
    /// - Parameter vaultURL: the PALACE ROOT directory (e.g. `~/.mempalace`),
    ///   containing `palace/chroma.sqlite3` (required), `tunnels.json`
    ///   (optional), and `knowledge_graph.sqlite3` (optional).
    /// - Returns: one `NoteIR` per chroma row, tunnel, KG entity, and KG
    ///   triple — sorted by `stableSourceKey` UTF-8 bytes (the
    ///   `VaultAdapter` deterministic-order contract; byte order matches
    ///   Rust's `str` ordering so both ports emit the same sequence).
    public func toIR(vaultURL: URL) throws -> [NoteIR] {
        let chromaURL = vaultURL.appendingPathComponent(Self.chromaRelativePath)
        guard FileManager.default.fileExists(atPath: chromaURL.path) else {
            throw VaultKitError.adapterError(
                "MemPalace chroma store not found at \(chromaURL.path)")
        }

        // ONE budget for the whole palace: the row and byte ceilings are
        // totals for this import, not a fresh allowance per store.
        let budget = MemPalaceImportBudget(limits: limits)

        var notes = try chromaNotes(dbPath: chromaURL.path, budget: budget)
        notes += try Self.tunnelNotes(
            jsonURL: vaultURL.appendingPathComponent(Self.tunnelsRelativePath),
            budget: budget)
        notes += try Self.knowledgeGraphNotes(
            dbPath: vaultURL.appendingPathComponent(Self.knowledgeGraphRelativePath).path,
            budget: budget)

        // Deterministic order by stableSourceKey UTF-8 bytes, not Swift's
        // localized String `<`, so every port produces the same sequence.
        notes.sort {
            $0.stableSourceKey.utf8.lexicographicallyPrecedes($1.stableSourceKey.utf8)
        }
        return notes
    }

    /// MemPalace is an external SOURCE store: this adapter is import-only.
    /// Writing notes back into a live ChromaDB file would bypass MemPalace's
    /// own write path (embeddings, dedup, sweeper) and corrupt the palace,
    /// so the write direction is rejected loudly rather than half-done.
    public func fromIR(_ notes: [NoteIR], to vaultURL: URL) throws {
        throw VaultKitError.adapterError(
            "MemPalaceChromaAdapter is read-only: MemPalace is an external source; writes go through MemPalace itself")
    }
}
