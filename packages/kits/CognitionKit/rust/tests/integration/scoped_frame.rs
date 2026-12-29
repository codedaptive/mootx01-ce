//! Typed capture frame shared by the integration program's scoped-recall tests.

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

/// A typed capture frame for `content` in wing `w`, room `r`, shared by the scoped-recall tests.
pub fn frame(content: &str) -> CaptureFrame {
    let mut f = CaptureFrame::new(
        content, CaptureChannel::Typed, "r", LatticeAnchor::udc("0"), "scoped-recall-tests", "test-embed-v1");
    f.wing = Some("w".to_string());
    f
}
