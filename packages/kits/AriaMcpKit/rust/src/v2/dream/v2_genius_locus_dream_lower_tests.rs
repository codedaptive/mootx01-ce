// codechi:test rit
use crate::test_scratch::ScratchDir;

use super::test_doubles::AdmittingAuthority;
use super::test_support::FIXED_SESSION_ID;
use super::{V2DreamAdmission, V2DreamRequest, V2DreamService, V2DreamStatus, V2GeniusLocusDreamLower};

/// The two probe bounds the `associates` branch selects between. The mode
/// resolution lives inside `V2GeniusLocusDreamLower::run`, which reaches
/// `associate_sweep` through a concrete coordinator with no seam to
/// intercept the argument, so the value actually passed is not assertable.
/// Pinning the constants catches the bounds themselves drifting, which is
/// the part that would silently make a documented depth a lie.
#[test]
fn associates_mode_selects_the_documented_probe_bounds() {
    assert_eq!(
        crate::recipe_tools::DREAM_ASSOCIATE_ALL_MODE_MAX_PROBE_PUB, 10_000,
        "all-mode sweeps to v1's documented 10_000 probes"
    );
    assert_eq!(
        genius_locus_kit::brain::signals::vector_similarity::VectorSimilaritySignal::DEFAULT_PROBE_LIMIT,
        50,
        "the default cadence stays at 50 probes"
    );
}

/// V1 (pass-through). The session id on the admission is the id the dreaming
/// cycle writes into its `dreamStart` and `dreamEnd` markers, unchanged. The
/// run goes through `V2DreamService` with the production
/// `V2GeniusLocusDreamLower` on a fresh SQLite estate, the same pairing that
/// `execute_dream` builds in `surface.rs`. Afterwards the estate audit log
/// holds one start and one end, in that order, each with reason
/// `session=<id>`, and no other dream marker exists.
#[test]
fn admission_session_id_reaches_dream_markers() {
    let scratch = ScratchDir::new("aria-v2-dream-session");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    std::fs::create_dir_all(scratch.path()).expect("create private SQLite test directory");
    let path = scratch.join("estate.sqlite");
    let registry = crate::estate_registry::EstateRegistry::new_sqlite(
        path.to_str().expect("UTF-8 path"), "test-owner").expect("open SQLite estate");
    let handle = registry.default.handle.clone();
    let admission = V2DreamAdmission {
        estate_id: registry.default.estate_id,
        estate_handle: handle.clone(),
        caller_binding: "caller".to_owned(),
        authorization_generation: "generation".to_owned(),
        // 2026-10-05T17:22:30.700Z, the instant `alpha_reads_the_daemon_window` uses.
        now_millis: 1_791_220_950_700,
        session_id: FIXED_SESSION_ID.to_owned(),
    };
    let service = V2DreamService::new(
        AdmittingAuthority { admission },
        V2GeniusLocusDreamLower::new(std::sync::Arc::clone(&registry.default.coord)),
    );
    let result = service
        .execute(V2DreamRequest { estate_id: None, now_millis: None, associates: None })
        .expect("a dream run on a fresh estate must complete");
    assert_eq!(
        result.status, V2DreamStatus::Completed,
        "the run must reach the dreaming cycle, which is what writes the brackets"
    );

    let markers: Vec<(String, String)> = {
        let coord = registry.default.coord.lock().expect("coordinator lock");
        let events = coord.audit_events(&handle, None, 1_000).expect("audit_events read");
        events
            .iter()
            .filter(|e| matches!(e.verb.as_str(), "dreamStart" | "dreamEnd"))
            .map(|e| (e.verb.clone(), e.reason.clone().unwrap_or_default()))
            .collect()
    };
    let session_reason = format!("session={FIXED_SESSION_ID}");
    assert_eq!(
        markers,
        vec![
            ("dreamStart".to_owned(), session_reason.clone()),
            ("dreamEnd".to_owned(), session_reason),
        ],
        "the admission's session id must be the reason of both brackets, in start-then-end order"
    );
}
