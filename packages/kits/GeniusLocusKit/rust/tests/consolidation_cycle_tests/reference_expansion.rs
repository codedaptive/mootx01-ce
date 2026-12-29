// codechi:test rit
// The reference-expansion limits: DutyLimits copies them from settings, and
// regeneration renders with the limits installed on the handle.

use context_distill_lib::complete_content::ReferenceExpansionLimits;
use genius_locus_kit::brain::duty_queue::DutyLimits;
use moot_product_identity::settings::ProductSettings;
use genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::DrawerFeatureFlags;

use super::support::{consolidated_estate_with, CLUSTER_BODIES, DAY};

#[test]
fn duty_limits_reference_expansion_copies_settings_and_default() {
    let settings = ProductSettings {
        context_distill_reference_expansion_max_bytes: 1234,
        context_distill_reference_expansion_max_ratio: 7,
        ..ProductSettings::default()
    };
    assert_eq!(DutyLimits::from_settings(&settings).reference_expansion_limits,
        ReferenceExpansionLimits::new(1234, 7));
    assert_eq!(DutyLimits::default().reference_expansion_limits,
        ReferenceExpansionLimits::new(8_388_608, 64));
    // Explicit values are already the caller's policy; DutyLimits must not clamp them.
    let explicit = ReferenceExpansionLimits::new(0, 0);
    assert_eq!(DutyLimits { reference_expansion_limits: explicit, ..DutyLimits::default() }
        .reference_expansion_limits, explicit);
}

#[test]
fn regeneration_uses_installed_reference_expansion_limits() {
    // Preserve the entity-rich Falcon cluster and its distinct source bodies.
    // One long review block appended to every body repeats across the four
    // constituents, which is all the reference compaction needs to make the
    // expansion limits observable. A longer repeated block proves nothing
    // more and only slows every regeneration the test performs.
    let line = "The quarterly review covered the reactor schedule, the uptime figures, and the staffing plan in detail for the whole group.\n";
    let review = format!("## Review\n{line}");
    let bodies: Vec<String> = CLUSTER_BODIES.iter().map(|body| format!("{body}\n\n{review}")).collect();
    let body_refs: Vec<&str> = bodies.iter().map(String::as_str).collect();
    // Four constituents exceed this bound, exercising both per-piece and
    // final rendering without a large cross-source sentence matrix.
    let config = ConsolidationConfig {
        large_cluster_fallback: 2,
        ..ConsolidationConfig::default()
    };
    let (mut coord, handle, cluster_ids, aged, produced) = consolidated_estate_with(&body_refs, &config);
    assert_eq!(produced, 1, "the Falcon fixture must cluster before testing rendering");
    let vague = |coord: &EstateCoordinator| {
        // Defrag retains a body-cleared expunged row in the store; only
        // the currently believed regeneration is eligible for comparison.
        let mut live: Vec<_> = coord.estate_for(&handle).expect("estate").all_drawers().expect("drawers").into_iter()
            .filter(|d| d.operational_bitmap & DrawerFeatureFlags::IS_VAGUE != 0 && d.is_currently_believed())
            .collect();
        assert_eq!(live.len(), 1, "exactly one live vague regeneration");
        live.remove(0)
    };
    let original = vague(&coord);
    let estate = coord.estate_for(&handle).expect("estate");
    let ids = estate.constituent_ids_for_vague_item(&original.id).expect("constituent ids");
    assert_eq!(cluster_ids.iter().collect::<std::collections::BTreeSet<_>>(),
        ids.iter().collect::<std::collections::BTreeSet<_>>());
    let id_refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut constituents = estate.get_drawers(&id_refs).expect("constituents");
    constituents.sort_by(|a, b| (a.filed_at, &a.id).cmp(&(b.filed_at, &b.id)));
    let uncompacted = constituents.iter().map(|d| d.content.as_str()).collect::<Vec<_>>().join("\n");
    // Match D7's capture-ordered pieces and final inline rendering, using
    // the public helper as an oracle independent of the estate's policy lookup.
    let expected_rendering = |limits| {
        let pieces: Vec<_> = constituents.iter().map(|d|
            genius_locus_kit::hydration_representation::distilled_rendering(&d.content, limits)).collect();
        genius_locus_kit::hydration_representation::distilled_rendering(&pieces.join("\n"), limits)
    };
    let tiny = ReferenceExpansionLimits::new(1, 1);
    let expected_tiny = expected_rendering(tiny);
    let expected_default = expected_rendering(DutyLimits::default().reference_expansion_limits);
    assert_eq!(expected_tiny, uncompacted);
    assert!(expected_default.len() < expected_tiny.len(), "the fixture must discriminate expansion limits");
    assert_eq!(original.content, expected_default);
    coord.configure_duty_limits(&handle, DutyLimits {
        reference_expansion_limits: tiny,
        ..DutyLimits::default()
    });
    let report = coord.defrag_vague_item(&handle, &original.id, aged + DAY, &config).expect("tiny defrag");
    assert_eq!(report.new_vague_items, 1);
    let rebuilt = vague(&coord);
    assert_eq!(rebuilt.content, expected_tiny, "tiny per-handle limits must preserve the entire combined source");
    coord.configure_duty_limits(&handle, DutyLimits::default());
    let report = coord.defrag_vague_item(&handle, &rebuilt.id, aged + 2 * DAY, &config).expect("default defrag");
    assert_eq!(report.new_vague_items, 1);
    let compact = vague(&coord);
    assert_eq!(compact.content, expected_default);
}
