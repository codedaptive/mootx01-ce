use crate::adjectives::{AdjectiveExportability, AdjectiveSensitivity};
use crate::drawer_operational::{CaptureChannel, ContentKind};
use crate::estate_types::LatticeAnchor;
use crate::filter::LineageID;
use crate::provenance::{Channel, Confidence, Confirmation, Sensitivity, SourceType};

/// Slots for the `capture` verb. Per spec § 7.1 and § 7.8.3.
///
/// Every slot is named; no raw bitmap value crosses this boundary.
/// `estate_verbs/capture.rs` translates these slots into a storage `Drawer`
/// and writes it via `DrawerStore::add_drawer_with_metadata`.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct CaptureFrame {
    /// Verbatim content to store (rung 1 — exact bytes preserved).
    pub content: String,

    /// How this content was captured. Lands in bits 0–5 of the
    /// resulting drawer's `operational_bitmap` (6-bit field).
    pub channel: CaptureChannel,

    /// Adjective sensitivity tier. Defaults to `Normal`.
    ///
    /// Scale-gapped raw values (0/16/32/48) are packed into bits 6–11
    /// of the adjective bitmap via `bit_field::write_field`.
    pub sensitivity: AdjectiveSensitivity,

    /// Content kind. Defaults to `Prose`. Lands in bits 6–11 of the
    /// resulting drawer's `operational_bitmap`.
    pub kind: ContentKind,

    /// Provenance Channel (cookbook §2.5, provenance bitmap bits 6–11).
    /// The capture-time origin axis — UI vs MCP agent vs file import vs
    /// federation inbound, etc. Distinct from the operational
    /// `CaptureChannel` above; defaults to `UiTyped` (raw 0).
    pub provenance_channel: Channel,

    /// Provenance SourceType (cookbook §2.5, provenance bitmap bits 0–5).
    /// Who/what produced this content. Defaults to `User` (raw 0).
    pub source_type: SourceType,

    /// Provenance Sensitivity (cookbook §2.5, provenance bitmap bits
    /// 30–35). The estate-level access posture at capture time, distinct
    /// from the access-control `sensitivity` adjective above (which is
    /// mutable post-capture). Defaults to `Normal` (raw 0).
    pub provenance_sensitivity: Sensitivity,

    /// Provenance Confirmation (cookbook §2.5, provenance bitmap bits
    /// 18–23). Review status at capture time — a daemon or agent that
    /// captures already-confirmed content (e.g. `UserConfirmed`,
    /// `AutomatedConfirmed`) records it here rather than relying on a
    /// later `confirm` mutation. Defaults to `Unconfirmed` (raw 0).
    pub confirmation: Confirmation,

    /// Provenance Confidence (cookbook §2.5, provenance bitmap bits
    /// 24–29). System posterior at capture time — a daemon capturing with
    /// a known confidence band (e.g. `High`, `Verified`) records it at
    /// birth rather than leaving the field at `Null` for a later
    /// enrichment pass. Defaults to `Null` (raw 0).
    pub confidence: Confidence,

    /// Lineage identifier shared with any prior version of this content.
    /// Without `prior_id`, implicit selection matches a live predecessor
    /// (state < 3: active, pending or contested), skipping accepted. Active
    /// and contested supersede; pending refuses without a source write.
    /// With `prior_id`, `None` inherits the named predecessor's lineage;
    /// `Some` must match it. With neither, a fresh lineage UUID is stamped.
    pub lineage_id: Option<LineageID>,

    /// Exact predecessor for an atomic supersession capture, overriding
    /// implicit lineage selection. Active, contested and accepted supersede;
    /// pending and every other state refuse through the state gate. A missing
    /// predecessor returns `DrawerNotFound`; a lineage mismatch returns
    /// `InvalidContent`. Defaults to `None` in `CaptureFrame::new()`.
    pub prior_id: Option<String>,

    /// Room within the estate the drawer is filed under.
    pub room: String,

    /// Lattice anchor — `udc_code` required per invariant I-5.
    pub lattice_anchor: LatticeAnchor,

    /// Actor identifier written into the drawer's `added_by` field and
    /// into any bitmap-audit row this capture produces.
    pub added_by: String,

    /// Embedding model id for the modelID-tagging contract (I-4).
    /// Required even before vectors are generated so a future model bump
    /// cannot accidentally compare across versions.
    pub embedding_model_id: String,

    /// Feature flags to set on the resulting drawer at capture time.
    /// Encodes directly into bits 12–23 of the drawer's `operational_bitmap`
    /// (cookbook §2.4 feature_flags field) and the vault-class bit 30. The
    /// `DrawerFeatureFlags` constants are pre-shifted (e.g. `HAS_LINKS` is
    /// `1 << 15`), so the merge is a direct bitwise OR masked to
    /// `CAPTURE_MASK` (`FIELD_MASK` 0xFFF000 plus `IS_VAULT_CLASS`); any other
    /// bit a caller sets is dropped. Defaults to `0` (no flags set).
    pub feature_flags: i64,

    /// When the content happened or was authored in the world. For
    /// streaming capture leave as `None` — the substrate stamps it from
    /// `now`. For bulk historical ingestion supply the original
    /// authorship date as epoch milliseconds.
    pub event_time: Option<i64>,

    /// Exportability of the resulting drawer at capture time.
    /// Encodes into bits 12–17 of the drawer's `adjective_bitmap`
    /// (cookbook §2.3, 6-bit scale-gapped field; raw 0 = Private,
    /// raw 32 = Public). Defaults to `Private` (non-exportable), the
    /// privacy-preserving default. Supply `Public` to birth a drawer
    /// that is immediately visible to `Filter::Exportable` recall.
    pub exportability: AdjectiveExportability,
    /// Wing to file the drawer into. `None` falls through to
    /// `DEFAULT_WING_NAME` ("Agentic Memory") in `estate_verbs/capture.rs`.
    /// Supply `Some(name)` to route a drawer into a specific wing at
    /// capture time.
    pub wing: Option<String>,

    /// One-sentence AI-facing subject for the progressive-recall dense
    /// row (SPEC § 14). Optional at the frame level: intake/import paths
    /// deliberately leave it `None` so the row is born as subject debt
    /// (B-21); the ARIA `moot_file_memory` boundary REQUIRES it. When
    /// present, the capture verb writes the trio at insert with pipeline
    /// version `ai-v1` and `subject_at = filed_at`, enforcing the 120-char
    /// contract (B-18) before the row exists.
    pub subject: Option<String>,
    /// Per-record capture timestamp in epoch milliseconds (import seam).
    /// `capture_batch` uses `capture_date.unwrap_or(now)` for `filed_at`, the
    /// `event_time` fallback, `subject_at` when a subject is present, audit HLC
    /// seeds and gate-count timestamps, enabling distinct filing instants.
    /// HLC physical time never rewinds. Nodes, coverage, capture events and
    /// observer writes keep the batch `now`; single `capture` ignores this field.
    pub capture_date: Option<i64>,
}
