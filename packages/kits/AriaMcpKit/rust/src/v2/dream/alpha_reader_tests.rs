// codechi:test rit
use uuid::Uuid;

use crate::test_scratch::ScratchDir;

use super::alpha_reader::alpha_reader;
use super::test_support::FIXED_SESSION_ID;
use super::V2DreamAdmission;

#[test]
fn alpha_reads_the_daemon_window() {
    use neuron_kit::DreamingSubstrateReader;
    for policy in [
        neuron_kit::DreamingPolicy::default(),
        neuron_kit::DreamingPolicy { tick_interval_ms: 120_000, ..neuron_kit::DreamingPolicy::default() },
    ] {
        let scratch = ScratchDir::new("aria-v2-dream-window");
        genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
        std::fs::create_dir_all(scratch.path()).expect("create private SQLite test directory");
        let path = scratch.join("estate.sqlite");
        let registry = crate::estate_registry::EstateRegistry::new_sqlite(
            path.to_str().expect("UTF-8 path"), "test-owner").expect("open SQLite estate");
        let handle = registry.default.handle.clone();
        let now_millis: i64 = 1_791_220_950_700;
        let lower = now_millis - policy.tick_interval_ms;
        let traces = [
            ("t-before", "drawer-before", lower - 1_000),
            ("t-edge-early", "drawer-edge-early", lower - 500),
            ("t-edge", "drawer-edge", lower),
            ("t-mid", "drawer-mid", lower + policy.tick_interval_ms / 2),
            ("t-now-early", "drawer-now-early", now_millis - 500),
            ("t-now", "drawer-now", now_millis),
            ("t-after", "drawer-after", now_millis + 200),
        ]
        .map(|(id, target, at)| locus_kit::recall_trace_item::RecallTraceItem::new(
            id, target, &persistence_kit::timestamp::format_iso8601(at), None, 0));
        let coordinator = registry.coord.lock().expect("coordinator");
        coordinator.insert_recall_traces_at(&handle, &traces, now_millis).expect("seed traces");
        let admission = V2DreamAdmission {
            estate_id: Uuid::nil(), estate_handle: handle, caller_binding: "caller".to_owned(),
            authorization_generation: "generation".to_owned(), now_millis,
            session_id: FIXED_SESSION_ID.to_owned(),
        };
        let reader = alpha_reader(&coordinator, &admission, &policy).expect("reader");
        let mut read: Vec<String> = reader.recent_recall_traces().into_iter().map(|t| t.target).collect();
        read.sort();
        assert_eq!(read, ["drawer-edge", "drawer-mid", "drawer-now", "drawer-now-early"],
            "tick_interval_ms={}", policy.tick_interval_ms);
    }
}
