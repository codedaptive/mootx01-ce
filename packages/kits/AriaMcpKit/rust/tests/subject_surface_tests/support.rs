macro_rules! args {
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}

use crate::test_support;
use test_support::SelectedV2Session;

use serving_lib::JSONRPCError;

pub(super) fn is_success(result: &serde_json::Value) -> bool {
    result["isError"] == serde_json::json!(false)
}

pub(super) fn error_detail(error: &JSONRPCError) -> String {
    error.data.as_ref()
        .and_then(|data| serde_json::to_value(data).ok())
        .and_then(|data| data["message"].as_str().map(str::to_owned))
        .unwrap_or_else(|| error.message.clone())
}

pub(super) fn error_path(error: &JSONRPCError) -> String {
    error.data.as_ref()
        .and_then(|data| data["path"].as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// Capture a subject-less drawer through the direct GLK seam — the
/// intake-verb shape (frame without subject → born as debt). Returns id.
pub(super) fn capture_without_subject(session: &SelectedV2Session, content: &str, room: &str) -> String {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::default_wings::DEFAULT_WING_NAME;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Actuator,
        room,
        LatticeAnchor::udc("000"),
        "subject-surface-tests",
        "default",
    );
    frame.wing = Some(DEFAULT_WING_NAME.to_string());
    let now = aria_mcp::dispatch::wall_now();
    let coord = session.coord.lock().unwrap();
    let drawer = coord
        .capture(&session.default.handle, frame, now)
        .expect("direct capture must succeed");
    drawer.id
}
