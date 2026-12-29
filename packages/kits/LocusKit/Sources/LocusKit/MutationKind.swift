import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

// MARK: - MutationKind

/// Named mutation operations for the `mutate` verb. Per spec § 7.8.3.
///
/// Callers express intent in named cases; the evaluator translates
/// each case into the appropriate bitmap mutation (state field,
/// confirmation axis, sensitivity tier, trust axis). No caller-facing
/// raw bit value participates in this enum.
public enum MutationKind: Sendable {
    /// Move the row's confirmation axis to `.userConfirmed`.
    case confirm
    /// Move the row's state to `.rejected` (terminal cluster).
    case reject
    /// Move the row's state to `.contested` (still currently-believed
    /// cluster, but flagged for resolution).
    case contest
    /// Resolve a contested row back to `.active` once the contest is
    /// settled.
    case resolve
    /// Explicit supersession (used when the caller knows the new
    /// version's lineageID does not match, but the semantic
    /// supersession relationship should still be recorded).
    case supersede
    /// Restore a historical (Cluster-B) row to `.active`. Legal from
    /// `.decayed`, `.withdrawn`, and `.expired` unconditionally; legal
    /// from `.superseded` only when no living successor holds the
    /// lineage head (otherwise it raises `disciplineViolation` naming
    /// the lineage conflict). Refused from live (Cluster-A) and terminal
    /// (`.rejected` / `.tombstoned`) states. See `Estate.mutate`.
    case revive
    /// Move the row's state to `.accepted` (Cluster A, audit-grade: the
    /// row can still be contested, superseded, withdrawn or decayed, never
    /// tombstoned or rejected; cookbook §9.3, S-3).
    case accept
    /// Set the row's sensitivity axis to the supplied tier.
    case correctSensitivity(AdjectiveSensitivity)
    /// Set the row's trust axis to the supplied value.
    case correctTrust(Trust)
    /// Set the row's exportability axis to the supplied value.
    ///
    /// Exportability lives in adjectiveBitmap bits 12–17 (cookbook §2.3,
    /// 6-bit scale-gapped field; raw 0 = private_, raw 32 = public_).
    /// Default is `.private_` (non-exportable). This mutation is the only
    /// path to mark a drawer public after capture.
    case correctExportability(AdjectiveExportability)
    /// Set (or replace) the row's subject line — the backfill/correction
    /// write path for the progressive-recall dense row (SPEC § 14). The
    /// payload is the subject text itself (1–120 chars, AI-facing
    /// register); `Estate.mutate` routes it to
    /// `setSubjectRepresentation` with pipeline version
    /// `DrawerStore.subjectPipelineAIV1`. Unlike the state mutations
    /// above this touches no bitmap — it writes only the subject trio.
    case setSubject(String)
}
