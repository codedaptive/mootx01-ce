// codechi:test rit
use std::collections::HashMap;
use std::sync::Arc;

use crate::serial::global_lock;

use cognition_kit::run_grounded_synthesis;
use intellectus_lib::{Intellectus, NoOpSink, StatSample};
use neuron_kit::RecallFrameTuning;

use super::support::{coord_with_rows, unconfirmed, CapturingSink, METRIC_RECIPE_RUN, NOW};

// MARK: - GroundedSynthesis emissions

/// One run call emits exactly two cognitionkit.recipe.run metrics:
/// one with status "start" and one with status "complete".
#[test]
fn grounded_synthesis_emits_start_and_complete() {
    let _guard = global_lock();
    // Build estate BEFORE enabling monitoring so setup emissions don't leak.
    let (coord, h) = coord_with_rows(&["hello world"]);

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let _ = run_grounded_synthesis(
        &coord,
        &h,
        unconfirmed(),
        RecallFrameTuning::default(),
        NOW,
        &HashMap::new(),
        &[],
        None,
        None,
    );

    let metrics = sink.all_named(METRIC_RECIPE_RUN);
    assert_eq!(
        metrics.len(),
        2,
        "run_grounded_synthesis must emit exactly 2 metrics; got {}",
        metrics.len()
    );

    let start = metrics.iter().find(|s| {
        if let StatSample::Metric { tags, .. } = s {
            tags.get("status").map(|v| v.as_str()) == Some("start")
                && tags.get("recipe").map(|v| v.as_str()) == Some("grounded_synthesis")
        } else {
            false
        }
    });
    let complete = metrics.iter().find(|s| {
        if let StatSample::Metric { tags, .. } = s {
            tags.get("status").map(|v| v.as_str()) == Some("complete")
                && tags.get("recipe").map(|v| v.as_str()) == Some("grounded_synthesis")
        } else {
            false
        }
    });

    assert!(start.is_some(), "must emit a 'start' metric tagged recipe=grounded_synthesis");
    assert!(complete.is_some(), "must emit a 'complete' metric tagged recipe=grounded_synthesis");

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// Two run calls emit exactly four cognitionkit.recipe.run metrics.
#[test]
fn two_grounded_synthesis_runs_emit_four_metrics() {
    let _guard = global_lock();
    let (coord, h) = coord_with_rows(&["hello world"]);

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let _ = run_grounded_synthesis(&coord, &h, unconfirmed(), RecallFrameTuning::default(), NOW, &HashMap::new(), &[], None, None);
    let _ = run_grounded_synthesis(&coord, &h, unconfirmed(), RecallFrameTuning::default(), NOW, &HashMap::new(), &[], None, None);

    assert_eq!(
        sink.count_named(METRIC_RECIPE_RUN),
        4,
        "two run calls must emit 4 cognitionkit.recipe.run metrics; got {}",
        sink.count_named(METRIC_RECIPE_RUN)
    );

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// The step_count tag on the complete metric equals the number of recalled
/// drawers (the drawer_count in the returned GroundedOutput).
#[test]
fn grounded_synthesis_step_count_tag_matches_drawer_count() {
    let _guard = global_lock();
    let (coord, h) = coord_with_rows(&["item-one", "item-two", "item-three"]);

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let out = run_grounded_synthesis(
        &coord,
        &h,
        unconfirmed(),
        RecallFrameTuning::default(),
        NOW,
        &HashMap::new(),
        &[],
        None,
        None,
    )
    .expect("run");

    // The complete metric's step_count tag must equal the returned drawer_count.
    let complete = sink.all_named(METRIC_RECIPE_RUN).into_iter().find(|s| {
        if let StatSample::Metric { tags, .. } = s {
            tags.get("status").map(|v| v.as_str()) == Some("complete")
        } else {
            false
        }
    });
    assert!(complete.is_some(), "must emit a complete metric");
    if let Some(StatSample::Metric { tags, value, .. }) = complete {
        let expected = out.drawer_count.to_string();
        assert_eq!(
            tags.get("step_count").map(|v| v.as_str()),
            Some(expected.as_str()),
            "step_count tag must equal drawer_count"
        );
        assert_eq!(
            value,
            out.drawer_count as f64,
            "metric value must equal drawer_count"
        );
    }

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}
