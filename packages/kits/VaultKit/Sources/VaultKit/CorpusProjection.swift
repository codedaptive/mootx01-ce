import Foundation
import GeniusLocusKit

// Corpus projection for migration verification.
//
// GLK's flat import verb is retired, but the recall-based `verifyMigration` and
// NeuronKit's fidelity benchmark still consume the reference-corpus type
// `ExternalCorpus`. This projection feeds them from the adapter pipeline:
// adapter → `[NoteIR]` → projection → `ExternalCorpus`.

/// Projects canonical notes to the GLK reference-corpus type. No
/// instances — a pure function namespace.
public enum CorpusProjection {

    /// Build an `ExternalCorpus` from decoded notes.
    ///
    /// Per-entry mapping is the inverse of `ExchangeAdapter`'s read
    /// mapping: `stableSourceKey` → `id`, `flattenedBody` → `content`,
    /// `tags` → `tags`. Entry order follows `notes` order (the adapter
    /// emits stableSourceKey-sorted notes, so the projection is
    /// deterministic end to end).
    ///
    /// - Parameters:
    ///   - name: corpus name — typically `ExchangeExport.name`.
    ///   - notes: the notes to project, e.g. from `ExchangeAdapter.decode`.
    /// - Returns: the reference corpus `verifyMigration` and the
    ///   NeuronKit benchmark score against.
    public static func externalCorpus(name: String, notes: [NoteIR]) -> ExternalCorpus {
        ExternalCorpus(
            name: name,
            entries: notes.map { note in
                ExternalEntry(
                    id: note.stableSourceKey,
                    content: note.flattenedBody,
                    tags: note.tags
                )
            }
        )
    }
}
