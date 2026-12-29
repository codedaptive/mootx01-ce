// AuditRecoveryResult.swift
//
// Rebuild-from-audit across both storage tiers.
// Recovery is the inverse-of-corruption primitive: given only the
// unified audit log, the substrate must be able to reproduce the
// live projection bit-for-bit. The CRDT properties of the log
// (cookbook §5.1, §5.4) guarantee the rebuild is deterministic and
// independent of recovery order.
//
// This module is intentionally thin. Recovery is the same fold as
// `AuditProjectionFold.project`; what `AuditRecovery` adds is:
//
//   • a verification helper that compares the rebuilt projection
//     against a held reference projection and reports divergence by row,
//   • a streaming-recovery API that folds an entry sequence into a
//     fresh log one entry at a time (the whole log is held in memory;
//     this is not a bounded-memory replay of the on-disk log),
//   • a recovery result type that summarises what was rebuilt.
//
// Cookbook references:
//   §5.5   Reconstruction from audit log
//   §10    Verbs — recovery emits no new audit entries; it only
//          reads.

import Foundation
import SubstrateTypes

// MARK: - Result

/// Summary of a recovery pass. The substrate consumes the rebuilt
/// projection; the counts are reported for diagnostics and the
/// dispatch event log.
public struct AuditRecoveryResult: Sendable, Equatable {
    public let projection: UnifiedProjection
    public let entriesReplayed: Int
    public let rowsRebuilt: Int
    public let locusRows: Int
    public let ragRows: Int

    public init(projection: UnifiedProjection,
                entriesReplayed: Int) {
        self.projection = projection
        self.entriesReplayed = entriesReplayed
        self.rowsRebuilt = projection.count
        self.locusRows = projection.rows(in: .locus).count
        self.ragRows = projection.rows(in: .rag).count
    }
}
