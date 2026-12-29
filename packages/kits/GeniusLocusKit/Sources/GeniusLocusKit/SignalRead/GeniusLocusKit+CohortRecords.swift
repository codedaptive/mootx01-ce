// GeniusLocusKit+CohortRecords.swift
//
// The content records of a cohort of drawer rows the caller has already read.
//
// GLK INTERFACE requires an engine registered for an estate to be built over
// that estate's `LocusDrawerCorpusContentSource`, attached, with the
// `.wholeContent` index unit. An attached engine's records for these rows are
// therefore exactly the source's records of these rows, and building them
// from the rows in hand avoids reading the same drawers a second time. A
// standalone engine keeps its own documents, so its records come from its
// source.

import CorpusKit
import LocusKit

extension GeniusLocusKit {
    /// The content records of `rows`, keyed by content id; a row with no
    /// record (empty content, a dataset handle, or absent from a standalone
    /// engine's store) is left out. Attached: built from the rows, no read.
    nonisolated static func cohortRecords(
        _ rows: [Drawer], corpus: CorpusContentEngine
    ) async throws -> [CorpusContentID: CorpusContentRecord] {
        guard corpus.engineMode.mode == .attached else {
            return try await corpus.scopedLSAResources().source.records(for: rows.map(\.id))
        }
        var records: [CorpusContentID: CorpusContentRecord] = [:]
        for row in rows {
            if let record = LocusDrawerCorpusContentSource.contentRecord(of: row) { records[record.id] = record }
        }
        return records
    }
}
