use aria_mcp::dream_runner::{
    run_one_dreaming_cycle_with_after_open, set_dream_hlc_for_testing, take_alpha_window_for_testing,
};
use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use locus_kit::recall_trace_item::RecallTraceItem;
use neuron_kit::dreaming_cycle::DreamingPolicyStore;
use neuron_kit::estate_manifest_policy_store::EstateManifestDreamingPolicyStore;
use neuron_kit::{DreamingPolicy, DreamingSubstrateReader, EstateDreamingReader};
use persistence_kit::timestamp::format_iso8601;
use substrate_types::hlc::HLCGenerator;

use crate::dream_refusal_support::{open_filed_estate, NOW};

#[test]
fn dream_alpha_window_uses_manifest_tick_interval() {
    let cases = [
        ("default", None, DreamingPolicy::default().tick_interval_ms),
        ("manifest 120 s", Some(DreamingPolicy {
            tick_interval_ms: 120_000,
            ..DreamingPolicy::default()
        }), 120_000),
    ];
    let mut failed = Vec::new();
    for (name, policy, tick) in cases {
        if std::panic::catch_unwind(|| {
            let (dir, registry) = open_filed_estate();
            let path = dir.join("estate.sqlite").to_string_lossy().into_owned();
            if let Some(policy) = policy {
                let coord = registry.coord.lock().unwrap();
                let mut store = EstateManifestDreamingPolicyStore::new(&*coord, registry.default.handle);
                store.save_policy(policy);
                assert_eq!(store.try_load_policy().unwrap().unwrap().tick_interval_ms, tick, "{name}: saved policy");
            }
            drop(registry);
            set_dream_hlc_for_testing(HLCGenerator::new(1));
            take_alpha_window_for_testing();
            run_one_dreaming_cycle_with_after_open(
                &path, "dream-duty-refusal", EstateOpening::TRANSIENT, persistence_kit::EstateEncryptionConfig::plaintext(),
                NOW as f64 / 1000.0,
                "0f1e2d3c-4b5a-4697-8877-665544332211", || Ok(()),
            ).unwrap();
            let (since, now) = take_alpha_window_for_testing().expect("ALPHA window");
            let registry = EstateRegistry::new_sqlite_with(
                &path, "dream-duty-refusal", EstateOpening::TRANSIENT,
                persistence_kit::EstateEncryptionConfig::plaintext(),
            ).unwrap();
            let handle = registry.default.handle;
            let coordinator = registry.coord.lock().unwrap();
            let lower = NOW - tick;
            let traces = [
                ("far-out", lower - 80_000),
                ("edge-out", lower - 1),
                ("edge-in", lower),
                ("mid", lower + tick / 2),
                ("now", NOW),
                ("after", NOW + 1),
            ].map(|(name, at)| RecallTraceItem::new(
                format!("trace-{name}"), format!("drawer-{name}"), format_iso8601(at), None, 0,
            ));
            coordinator.insert_recall_traces_at(&handle, &traces, NOW).unwrap();
            let reader = EstateDreamingReader::new(
                &coordinator, &handle, &since, &now, NOW as f64 / 1000.0,
            ).unwrap();
            let mut targets: Vec<_> = reader.recent_recall_traces().into_iter().map(|trace| trace.target).collect();
            targets.sort();
            assert_eq!(targets, ["drawer-edge-in", "drawer-mid", "drawer-now"], "{name}: targets");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
