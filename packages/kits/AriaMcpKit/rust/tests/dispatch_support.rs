//! Dispatch-test helpers shared by the unit program (dispatch_tests.rs,
//! surface_selection_tests.rs) and the integration program
//! (integration/moot_reclassify_fdc_dry_run_tests.rs, integration/surface_selection_tests.rs).

use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc,
};

use aria_mcp::{
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
    monitoring_control::MonitoringControl,
};
use serving_lib::JSONRPCRequest;

use crate::test_support::SelectedV2Session;

pub(crate) const FDC_FLOOR_KEY: &str = "aria.fdc.recalced_data_version";

/// Builds tool arguments; the caller imports `BTreeMap` and `JsonValue`.
macro_rules! args {
    () => { BTreeMap::new() };
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}
pub(crate) use args;

pub(crate) fn is_success(result: &serde_json::Value) -> bool {
    result["isError"] == serde_json::json!(false)
}

pub(crate) fn selected_data(result: &serde_json::Value) -> &serde_json::Value {
    let data = &result["structuredContent"]["data"];
    assert!(data.is_object(), "selected-v2 result must carry structured data: {result:?}");
    data
}

pub(crate) fn seed_memory_with_anchor(
    registry: &EstateRegistry,
    content: &str,
    code: &str,
    qid: Option<&str>,
) -> String {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;

    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "fdc-reclassify",
        LatticeAnchor::new(code, None, qid.map(ToOwned::to_owned), None),
        "aria-mcp-tests",
        "default",
    );
    let now = aria_mcp::dispatch::wall_now();
    let coord = registry.coord.lock().unwrap();
    let drawer = coord
        .capture(&registry.default.handle, frame, now)
        .expect("seed_memory_with_anchor capture must succeed");
    drawer.id
}

pub(crate) fn session_stored_drawer(session: &SelectedV2Session, id: &str) -> locus_kit::drawer::Drawer {
    let coord = session.coord.lock().unwrap();
    coord
        .all_drawers(&session.default.handle)
        .expect("all_drawers must succeed")
        .into_iter()
        .find(|d| d.id == id)
        .expect("seeded drawer must exist")
}

pub(crate) fn session_stored_fdc_code(session: &SelectedV2Session, id: &str) -> String {
    session_stored_drawer(session, id).udc_code
}

pub(crate) fn session_fdc_floor(session: &SelectedV2Session) -> Option<String> {
    session
        .default
        .store
        .get_meta(FDC_FLOOR_KEY)
        .expect("FDC floor metadata read must succeed")
}

pub(crate) fn tool_list(dispatcher: &Dispatcher) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/list"
    })).unwrap())
    .expect("test request must decode");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("response must serialize")
}

pub(crate) struct MonitoringProbe {
    enabled: AtomicBool,
    pub(crate) reads: AtomicUsize,
    pub(crate) writes: AtomicUsize,
}

impl MonitoringProbe {
    pub(crate) fn enabled() -> Self {
        Self {
            enabled: AtomicBool::new(true),
            reads: AtomicUsize::new(0),
            writes: AtomicUsize::new(0),
        }
    }
}

impl MonitoringControl for MonitoringProbe {
    fn read(&self) -> Option<bool> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        Some(self.enabled.load(Ordering::SeqCst))
    }

    fn set(&self, enabled: bool) {
        self.writes.fetch_add(1, Ordering::SeqCst);
        self.enabled.store(enabled, Ordering::SeqCst);
    }
}

pub(crate) fn v2_dispatcher(probe: Arc<MonitoringProbe>) -> Dispatcher {
    Dispatcher::new(
        EstateRegistry::new_inmemory(),
        "ARIA_MCP_Rust",
        "test",
        "test-serial",
        Some(probe),
    )
}
