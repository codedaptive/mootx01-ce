//! `new_frame`: the capture frame for a drawer filed into the adapter wing.

use super::adapter_paths::ADAPTER_WING;
use locus_kit::{
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    frames::CaptureFrame,
    provenance::{Channel, SourceType},
};

/// Build a capture frame for the adapter wing. `sensitivity` is the
/// adjective-sensitivity tier the new drawer is filed at: creates pass
/// Normal; edit and rename re-captures pass the SOURCE drawer's tier (a
/// hardcoded Normal here would downgrade elevated drawers on edit).
///
/// Provenance: the drawer arrives over MCP from an agent (channel McpAgent)
/// and its content is supplied by the caller rather than typed by the user
/// (source type Imported); confirmation stays the frame default, Unconfirmed.
pub(super) fn new_frame(
    content: &str,
    room: &str,
    identity: &str,
    sensitivity: locus_kit::adjectives::AdjectiveSensitivity,
) -> CaptureFrame {
    let mut frame = CaptureFrame::new(
        content, CaptureChannel::Actuator, room,
        LatticeAnchor::udc("000"), identity, "default",
    );
    frame.wing = Some(ADAPTER_WING.to_string());
    frame.sensitivity = sensitivity;
    frame.provenance_channel = Channel::McpAgent;
    frame.source_type = SourceType::Imported;
    frame
}
