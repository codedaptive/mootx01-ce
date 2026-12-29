use std::sync::Arc;

use intellectus_lib::{Intellectus, NoOpSink, StatSample};

use genius_locus_kit::EstateCoordinator;

use super::{coord_with_rows, CapturingSink, NOW};

// MARK: - Keystones and Constellation: VizGraph estate tag

/// Seed a three-node chain of drawer-to-drawer tunnels in wing "study", the
/// graph the structure lenses read. Built before monitoring is enabled.
fn seed_chain(coord: &EstateCoordinator, h: &genius_locus_kit::handle::EstateHandle) {
    for (id, src, tgt) in [("t1", "a", "b"), ("t2", "b", "c")] {
        let mut t = locus_kit::tunnel::Tunnel::new(
            id.to_string(),
            "study".to_string(),
            "r".to_string(),
            "study".to_string(),
            "r".to_string(),
            "relates".to_string(),
            "user".to_string(),
            NOW,
        );
        t.source_drawer_id = Some(src.to_string());
        t.target_drawer_id = Some(tgt.to_string());
        coord.estate_for(h).unwrap().add_tunnel(&t).unwrap();
    }
}

/// The `estate` tag of every sample named `metric`, from a run over a fresh
/// estate whose id is returned alongside.
pub(crate) fn estate_tags_of(
    run: impl FnOnce(&EstateCoordinator, &genius_locus_kit::handle::EstateHandle),
    metric: &str,
) -> (String, Vec<String>) {
    let (coord, h) = coord_with_rows(&[]);
    seed_chain(&coord, &h);
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    run(&coord, &h);
    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
    let tags = sink
        .all_named(metric)
        .into_iter()
        .filter_map(|s| match s {
            StatSample::Metric { tags, .. } => tags.get("estate").cloned(),
            _ => None,
        })
        .collect();
    (
        uuid::Uuid::from_bytes(h.estate_uuid).to_string().to_uppercase(),
        tags,
    )
}
