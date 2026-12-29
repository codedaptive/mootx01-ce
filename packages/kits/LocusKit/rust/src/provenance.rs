//! Provenance bitmap axis types.
//!
//! Per cookbook §2.5 (v0.36 amendments) and §2.8 (verification table).
//!
//! The provenance bitmap is the third of three Int64 columns each drawer
//! row carries (the first being `adjective_bitmap` per §2.3, the second
//! `operational_bitmap` per §2.4, and this one per §2.5). Where adjective
//! is cross-noun and operational is per-noun-mechanical, provenance
//! records HOW the row came into being and HOW it has been reviewed since.
//!
//! ## Provenance bitmap layout (cookbook §2.5 v0.6, low-to-high)
//!
//! ```text
//! bits 0–5    source_type            (contiguous, 10 cases at raw 0..9)
//! bits 6–11   channel                (contiguous with gaps)
//! bits 12–17  capture_channel        (mirrors operational §2.4)
//! bits 18–23  confirmation           (contiguous, 5 cases at raw 0..4)
//! bits 24–29  confidence             (scale-gapped, 0/16/32/48/56)
//! bits 30–35  sensitivity_at_capture (scale-gapped, mirrors adjective sensitivity)
//! bits 36–41  enrichment_status      (contiguous, 5 cases at raw 0..4)
//! bits 42–63  reserved
//! ```
//!
//! `CaptureChannel` is re-exported from `drawer_operational` (cookbook
//! §2.5 says the bits 12–17 field "mirrors" the operational §2.4
//! capture_channel — same enum, same raws).

pub use crate::drawer_operational::CaptureChannel;

mod channel;
mod channel_raw;
mod confidence;
mod confidence_raw;
mod confirmation;
mod confirmation_raw;
mod enrichment_status;
mod enrichment_status_raw;
mod sensitivity;
mod sensitivity_fail_closed;
mod sensitivity_from_provenance_fail_closed;
mod sensitivity_raw;
mod source_type;
mod source_type_raw;
#[cfg(test)]
mod tests;

pub use self::channel::Channel;
pub use self::confidence::Confidence;
pub use self::confirmation::Confirmation;
pub use self::enrichment_status::EnrichmentStatus;
pub use self::sensitivity::Sensitivity;
pub use self::source_type::SourceType;
