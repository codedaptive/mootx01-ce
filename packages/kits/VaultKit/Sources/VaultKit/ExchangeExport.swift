import Foundation

/// A decoded external memory-tool export: the corpus name plus its
/// entries as canonical notes.
///
/// The name is corpus-level metadata (it identifies the source palace,
/// not any one note), so it rides beside the notes rather than being
/// duplicated into each `NoteIR`. `CorpusProjection` consumes both
/// halves to rebuild an `ExternalCorpus` for migration verification
/// and the NeuronKit benchmark.
public struct ExchangeExport: Sendable, Equatable {

    /// Human-readable corpus name, verbatim from the export's `name`.
    public let name: String

    /// One `NoteIR` per export entry, sorted by `stableSourceKey`
    /// (the `VaultAdapter` deterministic-order contract).
    public let notes: [NoteIR]

    public init(name: String, notes: [NoteIR]) {
        self.name = name
        self.notes = notes
    }
}
