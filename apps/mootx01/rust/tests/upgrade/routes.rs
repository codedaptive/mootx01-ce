// codechi:test rit
//! The order of the two estate route constants, read from `commands/upgrade.rs`,
//! and the estate-only runner that dispatches them.

// Every estate route runs one of two shipped order constants, `ESTATE_ONLY_STEPS`
// (`--backfill-only`, a transient estate) and `CONVERGENCE_STEPS` (every converging
// path), through one dispatcher (`execute_estate_step`). The gates below that read
// `estate_routes` pin the order of those constants, not call sites: no step is
// called by name anywhere else. The constants are private to the binary crate, so
// this integration test reads them from the source text with `str::find` and
// `split` (no regex); the in-crate test `route_order_and_membership_remain_pinned`
// pins the same order against the constants themselves.

fn estate_routes() -> [Vec<&'static str>; 2] {
    let src = include_str!("../../src/commands/upgrade.rs");
    ["const ESTATE_ONLY_STEPS:", "const CONVERGENCE_STEPS:"].map(|marker| {
        let rest = &src[src.find(marker).expect("route constant")..];
        let array = &rest[..rest.find("\n];").expect("route array end")];
        array.split("EstateStep::").skip(1).map(|part| part.split(',').next().unwrap().trim()).collect()
    })
}

#[test]
fn convergence_runs_ssc_facts_after_the_fact_source_repair_before_projection() {
    let [_, convergence] = estate_routes();
    let position = |name| convergence.iter().position(|step| *step == name).expect("step in route");
    assert!(position("FactSourceRegradeRepair") < position("SscFactsBackfill"));
    assert!(position("SscFactsBackfill") < position("SearchProjectionBackfill"));
}

/// Ruling 2: every upgrade step the fact-finder line adds runs after all of the
/// 1.1.x line's steps. In both route constants (the estate-only sequence, and the
/// convergence the re-executed pass, its fallback and the up-to-date path run)
/// template-fact re-projection is last, and the last 1.1.x step before it is the
/// vector reclaim, the line's last data step. The fact-finder line's other steps,
/// the derivation quality rank backfill and the canonical payload convergence, sit
/// between the two (gated by
/// `payload_convergence_and_model_install_run_directly_before_the_reprojection`).
#[test]
fn template_fact_reprojection_runs_after_the_vector_reclaim_in_every_route() {
    for route in estate_routes() {
        let reclaim = route.iter().position(|step| *step == "VectorReclaim").unwrap();
        let reprojection = route.iter().position(|step| *step == "TemplateFactReprojection").unwrap();
        assert!(reclaim < reprojection);
        assert_eq!(reprojection, route.len() - 1);
    }
}

/// The fact-finder line's steps close both route constants in this exact order,
/// with no other step between them: the vector reclaim (the
/// 1.1.x line's last step), the derivation quality rank backfill, the canonical
/// payload convergence, the model package install (which places the finder
/// package whose library the re-projection reads), and the re-projection
/// (which decodes the payloads the convergence rewrites, so it stays last).
#[test]
fn payload_convergence_and_model_install_run_directly_before_the_reprojection() {
    for route in estate_routes() {
        assert_eq!(&route[route.len() - 5..], &["VectorReclaim", "DerivationQualityRankBackfill",
            "CanonicalPayloadConvergence", "ModelPackagesInstall", "TemplateFactReprojection"]);
    }
}

/// Every estate-only step's result decides the exit: the hold returns the
/// typed failure of the first failed step, so a failed step exits non-zero (INSTALLER
/// INTERFACE § Canonical payload convergence).
#[test]
fn every_estate_only_step_decides_the_exit() {
    let src = include_str!("../../src/commands/upgrade.rs");
    let start = src.find("fn run_estate_route(").unwrap();
    let end = start + src[start..].find("fn execute_estate_step(").unwrap();
    let runner = &src[start..end];
    assert!(runner.contains("EstateRoute::EstateOnly => ESTATE_ONLY_STEPS"));
    assert!(runner.contains("for &step in ordered"));
    assert!(runner.contains("result.map_err(|cause| UpgradeFailure::EstateStep { step, cause })?"));
    assert!(runner.contains("EstateStep::EstateQuiesce"));
}

/// The recall time convergence sits in both route constants (the estate-only
/// sequence and the convergence) directly after the shared-content reclaim,
/// so it follows the whole-record vacuum (the first estate open) and stays out
/// of the fact-finder line's pinned run.
#[test]
fn recall_time_convergence_runs_directly_after_the_shared_content_reclaim() {
    for route in estate_routes() {
        let recall = route.iter().position(|step| *step == "RecallTimeConvergence").unwrap();
        assert_eq!(route[recall - 1], "SharedContentReclaim");
        assert_eq!(route[recall - 2], "WholeRecordVacuum");
    }
}

#[test]
fn the_fact_source_regrade_repair_runs_directly_after_the_vault_class_backfill_in_every_route() {
    for route in estate_routes() {
        let repair = route.iter().position(|step| *step == "FactSourceRegradeRepair").unwrap();
        assert_eq!(route[repair - 1], "VaultClassBackfill");
    }
}
