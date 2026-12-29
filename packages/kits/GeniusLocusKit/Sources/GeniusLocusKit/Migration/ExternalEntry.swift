// ExternalEntry.swift
//
// The external reference corpus the migration benchmark scores a branch
// against (NEURONKIT_SPEC § 5 B-7). A corpus is any enumerable reference
// set flattened to a list of id/content/tags entries.
//
// Corpus construction paths (data-movement privacy tiers):
//   - VaultKit's CorpusProjection converts [NoteIR] → ExternalCorpus for
//     the adapter → bridge import pipeline.
//   - ARIA_MCP can construct a corpus inline from wire args.
//   - NeuronKit's benchmark algorithm constructs corpora programmatically
//     from captured drawer content.
//
// Decode knowledge for the external memory-tool JSON export format lives
// in VaultKit's ExchangeAdapter per data-movement privacy tiers; it is not
// reproduced here.
//
// Ownership: "external" means external to a GeniusLocus estate. The
// reference frame belongs to the consumer, not the substrate. The type
// lives in GeniusLocusKit because the migration API consumes it as an
// estate input. NeuronKit's benchmark (`BenchmarkAlgorithm.swift`) imports
// GeniusLocusKit and reaches the type through the GLK → NK
// dependency. Defining it in NeuronKit would create a GLK → NK import
// cycle, since the migration API would then have to import NeuronKit.

import Foundation
import LocusKit
import CorpusKit

/// A single entry in an external reference corpus used for migration
/// benchmarking. `id` is the stable identifier from the source system
/// (an external tool node ID, a reference key); it is compared against
/// `Drawer.id` values recalled from a branch. In a lossless migration
/// each entry's `id` equals the `id` of the drawer the migration
/// produced from it, so the benchmark's expected-vs-found set
/// comparison is an identity comparison.
public struct ExternalEntry: Sendable, Codable, Equatable {
    /// Stable identifier from the source system. The benchmark treats
    /// this as the expected rank-1 recall target for the entry's query.
    public let id: String
    /// Verbatim text — the basis for the derived `RecallFrame` query.
    public let content: String
    /// Classification tags carried from the source system. Advisory;
    /// the benchmark does not weight on them. VaultKit's CorpusProjection
    /// populates them from NoteIR.tags on the adapter → bridge import path.
    public let tags: [String]

    public init(id: String, content: String, tags: [String]) {
        self.id = id
        self.content = content
        self.tags = tags
    }
}
