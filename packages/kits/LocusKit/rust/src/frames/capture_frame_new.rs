use super::CaptureFrame;
use crate::adjectives::{AdjectiveExportability, AdjectiveSensitivity};
use crate::drawer_operational::{CaptureChannel, ContentKind};
use crate::estate_types::LatticeAnchor;
use crate::provenance::{Channel, Confidence, Confirmation, Sensitivity, SourceType};

impl CaptureFrame {
    /// Construct a `CaptureFrame`. `content`, `channel`, `room`,
    /// `lattice_anchor`, `added_by` and `embedding_model_id` are required;
    /// the other slots take the spec defaults: `Normal` sensitivity,
    /// `Prose` kind, `Private` exportability, no lineage or prior id, no feature flags.
    pub fn new(
        content: impl Into<String>,
        channel: CaptureChannel,
        room: impl Into<String>,
        lattice_anchor: LatticeAnchor,
        added_by: impl Into<String>,
        embedding_model_id: impl Into<String>,
    ) -> Self {
        Self {
            content: content.into(),
            channel,
            sensitivity: AdjectiveSensitivity::Normal,
            kind: ContentKind::Prose,
            provenance_channel: Channel::UiTyped,
            source_type: SourceType::User,
            provenance_sensitivity: Sensitivity::Normal,
            confirmation: Confirmation::Unconfirmed,
            confidence: Confidence::Null,
            lineage_id: None,
            prior_id: None,
            room: room.into(),
            lattice_anchor,
            added_by: added_by.into(),
            embedding_model_id: embedding_model_id.into(),
            feature_flags: 0,
            event_time: None,
            // Privacy-preserving default: drawers are born private.
            // Use AdjectiveExportability::Public to produce a born-public
            // drawer, or apply MutationKind::CorrectExportability after capture.
            exportability: AdjectiveExportability::Private,
            // default None → estate_verbs/capture.rs falls through to
            // DEFAULT_WING_NAME.
            wing: None,
            // default None → born as subject debt (B-21); the ARIA
            // file_memory boundary supplies a real subject.
            subject: None,
            // default None → capture_batch's caller-supplied now is used for
            // filed_at. Import paths set this from the record's capture_date.
            capture_date: None,
        }
    }
}
