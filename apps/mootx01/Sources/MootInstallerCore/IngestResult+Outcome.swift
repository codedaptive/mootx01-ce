// IngestResult+Outcome.swift
//
// Harness Memory Mode: ingest outcome cases. Overview: HarnessMemoryPaths.swift.

import Foundation

extension IngestResult {
    public enum Outcome: Sendable {
        /// Posted to estate AND source file removed.
        case filed
        /// The file's `moot_memory_id` row already holds this content: source
        /// file removed, row untouched, nothing written to the estate.
        case matched
        /// A `MEMORY.md` written by `HarnessMemoryRestore` (marked
        /// `moot_generated_index: true`, no memory id): source file removed,
        /// nothing written to the estate. The index is a client artifact; the
        /// estate is the inventory.
        case discardedIndex
        /// Not ingested (reason given); source file untouched.
        case skipped(String)
        /// Estate write or source removal failed; source file untouched.
        case failed(String)
    }
}
