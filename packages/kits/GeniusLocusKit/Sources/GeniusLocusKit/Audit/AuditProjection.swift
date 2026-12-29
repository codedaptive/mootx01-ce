// AuditProjection.swift
//
// Deterministic current-state and asOf projection over the unified
// audit log. The projection folds entries from both storage tiers in
// HLC order; the result is a per-(tier, rowID) state snapshot the
// substrate can compare to live storage for recovery and asOf reads.
//
// Cookbook references:
//   §5.1   G-Set CRDT semantics
//   §5.3   Projection rules — last-writer-wins per field-path, HLC ordered
//   §5.5   Reconstruction from audit log
//
// Cross-tier ordering: each row lives in exactly one tier (a LocusKit
// drawer UUID and a CorpusKit chunk UUID live in different namespaces).
// Projection therefore keys by `(tier, rowID)` so a UUID collision
// across tiers — pathologically possible — does not fold one tier's
// state on top of the other.

import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

// MARK: - The fold

public enum AuditProjectionFold {

    /// Project the live (current) state from a unified log.
    ///
    /// All entries participate. Convergence (cookbook §5.4) guarantees
    /// the result depends only on the set of entries, not the order
    /// they were added — internal HLC sort is what makes the fold
    /// deterministic across replicas.
    public static func project(_ log: UnifiedAuditLog) -> UnifiedProjection {
        return foldOrdered(log.orderedEntries)
    }

    /// Project the state AS OF a specific HLC. Entries strictly later
    /// than `asOf` are excluded; the result is the substrate's view at
    /// that point in time. asOf reconstruction is the recovery primitive
    /// across both tiers.
    public static func project(_ log: UnifiedAuditLog, asOf cutoff: HLC) -> UnifiedProjection {
        return foldOrdered(log.entries(asOf: cutoff))
    }

    /// Internal fold. The caller is responsible for HLC ordering;
    /// `UnifiedAuditLog.orderedEntries` and `entries(asOf:)` both
    /// produce that ordering.
    private static func foldOrdered(_ entries: [UnifiedAuditEntry]) -> UnifiedProjection {
        var rows: [UnifiedProjection.Key: UnifiedRowProjection] = [:]
        for entry in entries {
            let key = UnifiedProjection.Key(tier: entry.tier, rowID: entry.rowID)
            var state = rows[key] ?? UnifiedRowProjection(
                tier: entry.tier, rowID: entry.rowID
            )
            // Last-writer-wins per field-path per cookbook §5.3.
            // Entries arrive in HLC order, so the final assignment per
            // field-path is the latest one.
            state.fields[entry.fieldPath] = entry.afterValue
            state.lastHLC = entry.hlc
            state.lastVerb = entry.verb
            switch entry.verb {
            case .withdraw:
                state.withdrawn = true
            case .expunge:
                // Expunge is a sticky tombstone (cookbook §10.5). Once
                // an entry has expunged this row, no later mutation may
                // un-expunge it; mutation entries after an expunge are
                // historically interesting but do not revive the row.
                state.expunged = true
            case .capture:
                // Re-capture after expunge is treated as a new instance
                // in the substrate. The projection mirrors that by
                // clearing the tombstone flags only when no expunge
                // has fired yet. If an expunge has fired, the row stays
                // expunged — the substrate would issue a new UUID for
                // the new instance.
                if !state.expunged {
                    state.withdrawn = false
                }
            default:
                break
            }
            rows[key] = state
        }
        return UnifiedProjection(rows: rows)
    }
}
