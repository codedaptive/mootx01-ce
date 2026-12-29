use crate::drawer::Drawer;
use crate::provenance::{
    CaptureChannel, Channel, Confidence, Confirmation, EnrichmentStatus, Sensitivity, SourceType,
};
use substrate_kernel::bit_field;

// MARK: - Provenance accessors (cookbook §2.5)

impl Drawer {
    /// Decode bits 0–5 of `provenance` as a `SourceType`. Returns
    /// `User` for unrecognised raw values (the default fallback per cookbook
    /// §2.5).
    pub fn source_type(&self) -> SourceType {
        SourceType::from_raw(bit_field::extract_field(self.provenance, 0, 6))
    }

    /// Decode bits 6–11 of `provenance` as a `Channel`. Returns
    /// `UiTyped` for unrecognised raw values (including reserved-gap
    /// raws 9–14 and 17–63).
    pub fn channel(&self) -> Channel {
        Channel::from_raw(bit_field::extract_field(self.provenance, 6, 6))
    }

    /// Decode bits 12–17 of `provenance` as a `CaptureChannel`.
    /// Same value set as the operational §2.4 capture_channel field (cookbook
    /// §2.5). Returns `Typed` for unrecognised raw values.
    pub fn provenance_capture_channel(&self) -> CaptureChannel {
        CaptureChannel::from_raw(bit_field::extract_field(self.provenance, 12, 6))
    }

    /// Decode bits 18–23 of `provenance` as a `Confirmation`.
    /// Returns `Unconfirmed` for unrecognised raw values so retrieval
    /// filters that exclude unconfirmed content fail closed rather than
    /// open.
    pub fn confirmation(&self) -> Confirmation {
        Confirmation::from_raw(bit_field::extract_field(self.provenance, 18, 6))
    }

    /// Decode bits 24–29 of `provenance` as a `Confidence`. Returns
    /// `Null` for unrecognised raw values (including the scale gaps
    /// between cookbook §2.5 raws 0/16/32/48/56).
    pub fn confidence(&self) -> Confidence {
        Confidence::from_raw(bit_field::extract_field(self.provenance, 24, 6))
    }

    /// Decode bits 30–35 of `provenance` as a `Sensitivity`. Returns
    /// `Normal` for unrecognised raw values, matching the estate-level
    /// default access posture. Raws follow the adjective sensitivity axis
    /// (cookbook §2.5).
    pub fn sensitivity(&self) -> Sensitivity {
        Sensitivity::from_raw(bit_field::extract_field(self.provenance, 30, 6))
    }

    /// Decode bits 36–41 of `provenance` as an `EnrichmentStatus`.
    /// Returns `None` for unrecognised raw values.
    pub fn enrichment_status(&self) -> EnrichmentStatus {
        EnrichmentStatus::from_raw(bit_field::extract_field(self.provenance, 36, 6))
    }

    /// True when the drawer has been reviewed and approved by the user
    /// (Confirmation::UserConfirmed exactly). Used by retrieval layers
    /// that only surface user-vetted content for agent action context.
    pub fn is_user_confirmed(&self) -> bool {
        self.confirmation() == Confirmation::UserConfirmed
    }
}
