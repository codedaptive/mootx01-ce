// SubjectProducer.swift
//
// The subject-backfill rider seam: the drain-rider pattern's second product,
// targeting the subject trio the way the distillation sweep targets the
// distilled quad. SIBLING lane, not a distillation sub-stage: the two products
// have different producers, different pipeline-version families, and different
// regeneration levers.
//
// The seam is this protocol, `registerSubjectProducer` and `subjectBackfillSweep`
// (GeniusLocusKit+registerSubjectProducer.swift, GeniusLocusKit+subjectBackfillSweep.swift).
// No producer is registered by default;
// `registerSubjectProducer` installs one per estate. Everything deterministic
// — eligibility, ordering, batch bounds, validation, versioning, settled-skip —
// is conformance-covered; producer OUTPUT TEXT is never pinned.

import Foundation
import LocusKit

/// A subject producer: turns drawer content into a one-sentence AI-facing
/// subject. Implementations: the Apple miniLLM rider; test stubs. The
/// producer's `pipelineVersion` is stored as provenance on every subject it
/// writes (SPEC B-19) and is the regeneration lever.
public protocol SubjectProducer: Sendable {
    /// Provenance tier written to `subject_pipeline_version`
    /// (e.g. `DrawerStore.subjectPipelineMiniLLMV1`).
    var pipelineVersion: String { get }
    /// Produce a subject for `content`. The sweep cuts an answer over
    /// `DrawerStore.subjectLengthContract` at its last word boundary within
    /// the contract (`GeniusLocusKit.subjectCutToContract`), then validates
    /// it against `SubjectRegister` before writing; inadmissible output is
    /// never stored: the drawer is marked refused for the producer's
    /// pipeline with an `inadmissible: <violations>` reason, as a thrown
    /// `SubjectProducerError.refused` marks it, and the sweep continues;
    /// `.unavailable` stops the sweep and starts the lane's five-minute wait;
    /// any other error stops the sweep for this cadence.
    func subject(forContent content: String) async throws -> String

    /// The pipeline tiers this producer is allowed to REGENERATE, in
    /// addition to NULL rows. The trust ladder is enforced by
    /// construction: a producer lists only tiers BELOW itself — the
    /// Apple miniLLM rider lists the deterministic tiers
    /// (consolidation-v1, seed-v1) and never ai-v1, so filing-AI
    /// subjects are simply never enumerated for it. Default: empty
    /// (NULL-only).
    var regeneratesPipelines: [String] { get }
}
