// Corpus+ProviderSlot.swift
//
// The `Corpus.ProviderSlot` struct: one held embedding provider plus its fresh-basis blob.

import ConvergenceKit
import ConvergenceKitFederation
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import Synchronization
import QueueKit
import SubstrateLib
import SubstrateML
import SubstrateTypes
import SynapseKit

extension Corpus {
    /// One held embedding provider plus its fresh-basis blob.
    ///
    /// A slot is the per-provider unit the N-provider corpus fans operations
    /// over. `provider` is the serving provider (replaced in place by training
    /// or by load-on-open reconstruction — hence `var`); `freshBasisBlob` is
    /// the EMPTY (untrained) serialized basis captured ONLY for a fresh
    /// trainable provider with no persisted basis (see the field doc below).
    /// For N=1 the corpus holds exactly one slot, and every fan-out loop runs
    /// once — byte-identical to the single-provider path.
    package struct ProviderSlot {
        /// The serving provider for this signal. `var` because the load-on-open
        /// path and each training pass install a replacement. Never exposed on
        /// the public surface (sealed-vector principle).
        package var provider: any EmbeddingProvider
        /// The serialized EMPTY (untrained) basis of a trainable provider — the
        /// from-scratch factory. Non-nil for EVERY trainable slot (RI/LSA),
        /// whether the slot was built fresh OR restored from a persisted
        /// basis on open; nil only for non-trainable slots (deterministic /
        /// NL).
        ///
        /// Each training pass (`reindex` and the first-ingest auto-train)
        /// reconstructs a FRESH provider from this empty-basis blob, trains it on
        /// the full corpus, and installs it as `provider`. This is the only
        /// correct retrain semantics: `trainOnCorpus` is ADDITIVE (it accumulates
        /// over calls), so retraining an already-trained provider would
        /// double-count the corpus. Reconstructing from the empty blob guarantees
        /// every train starts from scratch, so reindex is idempotent and produces
        /// the canonical from-scratch basis (the cross-port conformance contract).
        ///
        /// The factory is kept for a slot restored from a persisted basis, so a reopened corpus
        /// can retrain on `reindex` and fold new content into the basis. The first-ingest
        /// auto-train still gates on "no basis persisted yet", so a reopened corpus does not
        /// auto-train on ingest; only explicit `reindex` retrains.
        let freshBasisBlob: Data?
        /// The dedicated maintained-counts accumulator for a trainable slot,
        /// a fresh trainable provider held SEPARATELY from `provider`. The counts
        /// table is grown by folding each written chunk into this accumulator
        /// (`addToCounts`) and persisted at batch boundaries. It must NOT be the
        /// serving `provider`: for LSA, growing the maintained vocabulary
        /// would desync the serving provider's basis-aligned vocab from its
        /// frozen SVD factors. nil for non-trainable slots. `var` because the
        /// on-open path restores persisted counts into it.
        var countsAccumulator: (any TrainableEmbeddingBasis)?
        /// Documents (chunks) folded into `countsAccumulator` — the doc-count
        /// growth anchor persisted alongside the counts blob. Tracked here (not
        /// read off the provider) so it is uniform across RI/LSA whose
        /// providers track document count inconsistently. Restored from the
        /// persisted anchor on open, incremented per folded chunk.
        var countsDocumentCount: Int
    }
}
