use crate::adjectives::{AdjectiveExportability, AdjectiveSensitivity, Trust};

/// Named mutation operations for the `mutate` verb. Per spec § 7.8.3.
///
/// Callers express intent in named cases; the evaluator translates each
/// case into the appropriate bitmap mutation. No caller-facing raw bit
/// value participates in this enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MutationKind {
    /// Move the row's confirmation axis to `Confirmation::UserConfirmed`.
    Confirm,
    /// Move the row's state to `Rejected` (terminal cluster).
    Reject,
    /// Move the row's state to `Contested` (still currently-believed
    /// cluster, but flagged for resolution).
    Contest,
    /// Resolve a contested row back to `Active` once the contest is settled.
    Resolve,
    /// Explicit supersession (used when the caller knows the new version's
    /// lineage id does not match but the semantic supersession relationship
    /// should still be recorded).
    Supersede,
    /// Restore a historical (Cluster-B) row to `Active`. Legal from
    /// `Decayed`, `Withdrawn`, and `Expired` unconditionally; legal from
    /// `Superseded` only when no living successor holds the lineage head
    /// (otherwise it raises `DisciplineViolation` naming the lineage
    /// conflict). Refused from live (Cluster-A) and terminal (`Rejected`
    /// / `Tombstoned`) states. See `Estate::mutate_at`.
    Revive,
    /// Move the row's state to `Accepted` (Cluster A, audit-grade: the row
    /// can still be contested, superseded, withdrawn or decayed, never
    /// tombstoned or rejected; cookbook §9.3, S-3).
    Accept,
    /// Set the row's sensitivity axis to the supplied tier.
    CorrectSensitivity(AdjectiveSensitivity),
    /// Set the row's trust axis to the supplied value.
    CorrectTrust(Trust),
    /// Set the row's exportability axis to the supplied value.
    ///
    /// Exportability lives in `adjective_bitmap` bits 12–17 (cookbook §2.3,
    /// 6-bit scale-gapped field; raw 0 = Private, raw 32 = Public).
    /// Default is `Private` (non-exportable). This mutation is the
    /// only path to mark a drawer public after capture.
    CorrectExportability(AdjectiveExportability),
    /// Set (or replace) the row's subject line — the backfill/correction
    /// write path for the progressive-recall dense row (SPEC § 14). The
    /// payload is the subject text itself (1–120 chars, AI-facing
    /// register); `Estate::mutate_at` routes it to
    /// `set_subject_representation` with pipeline version
    /// `SUBJECT_PIPELINE_AI_V1`. Unlike the state mutations above this
    /// touches no bitmap — it writes only the subject trio.
    SetSubject(String),
}
