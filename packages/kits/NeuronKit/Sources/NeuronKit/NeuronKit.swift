// NeuronKit.swift
//
// Module documentation and the public surface roll-up. The
// reasoning and autonomic functions land here as separate files;
// this file enumerates what NeuronKit ships and points readers at
// the specifications.
//
// Reasoning surface: the lattice-anchor inference path.
// NeuronKit imports EideticLib, calls its deterministic
// lookup(_:) function, and wraps the result in a substrate-shaped
// LatticeAnchorInference record that carries the provenance bit
// transition. The linguistic pipeline itself (tokenize, normalize,
// stem, resolve against the MDCC canon) is EideticLib's job;
// NeuronKit's job is the substrate-layer bookkeeping.

import Foundation
import EideticLib

/// NeuronKit module marker. Carries the module version and the
/// build configuration metadata callers may need for provenance
/// recording.
public enum NeuronKit {
    /// The NeuronKit module version. Pinned with the substrate
    /// schema version and incremented when reasoning or autonomic
    /// functions change in ways that affect output.
    public static let version: String = "0.1.0"

    /// The linguistic pipeline build configuration. Either
    /// `deterministicReference` (the always-available default,
    /// federation-compatible) or `appleNLAccel` (Apple
    /// NaturalLanguage path, federation-disabled). Determined at
    /// compile time.
    public static var linguisticPipelineMode: LinguisticPipelineMode {
        #if APPLE_NLP_ACCEL
        return .appleNLAccel
        #else
        return .deterministicReference
        #endif
    }

    /// Looks up the lattice anchor for the given drawer content
    /// and packages it as a substrate-shaped
    /// `LatticeAnchorInference` carrying the provenance bit
    /// transition the substrate should apply. Composes
    /// EideticLib's deterministic lookup.
    public static func inferLatticeAnchor(
        _ content: String
    ) -> LatticeAnchorInference {
        inferLatticeAnchor(content, anchorLookup: { EideticLib.lookup($0) })
    }

    /// Packages an injected lookup result with the same provenance mapping
    /// as the public entry point, without requiring the FDC artifacts.
    static func inferLatticeAnchor(
        _ content: String,
        anchorLookup: @Sendable (String) -> Anchor
    ) -> LatticeAnchorInference {
        let anchor = anchorLookup(content)
        let status: EnrichmentStatus = {
            if anchor.code.isEmpty {
                return .none
            } else if anchor.wikidataQID == nil {
                return .qidPending
            } else {
                return .qidCompleted
            }
        }()
        return LatticeAnchorInference(
            code: anchor.code,
            wikidataQID: anchor.wikidataQID,
            confidence: anchor.confidence,
            enrichmentStatusBits: status.rawValue,
            pipelineMode: linguisticPipelineMode
        )
    }
}

// MARK: - Autonomic surface: SolverBandit

// SolverBandit is a value type defined in SolverBandit.swift. It is
// exported as part of the NeuronKit public surface and referenced by
// DreamingDaemon. No facade method is required — callers construct it
// directly via SolverBandit() or restore it from Codable persistence.

// MARK: - Reasoning surface: branch ops + migration benchmark (I-15, B-7)

// The COW branch operations and the migration recall-fidelity benchmark
// roll up into the public `NeuronKit` enum through dedicated extension
// files rather than inline here, to keep this roll-up file declaration-
// free:
//
// - `BranchOps.swift` — `deriveBranch` / `promoteBranch` / `mergeDrawers`,
//   thin forwards over the GeniusLocusKit actor's COW branch verbs
//   (I-15). NeuronKit stores no branch state (B-1); GLK is the
//   mechanical layer.
// - `BenchmarkAlgorithm.swift` — `benchmark(branch:against:queries:now:)`
//   and `BenchmarkReport`, the recall-fidelity scoring (B-7) whose
//   `notFoundInBranch` is the zero-tolerance migration-loss signal
//   (C-13). The benchmark is read-only — it drives only
//   `BranchHandle.recall(_:now:)` and issues no estate write verb.
//   `ExternalCorpus` / `ExternalEntry` (the exchange-format reference
//   set the benchmark scores against) is defined in GeniusLocusKit and
//   imported here via the established GLK dependency.
