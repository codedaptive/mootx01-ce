use std::path::PathBuf;
use std::sync::Arc;

use crate::scratch;
use scratch::ScratchDir;

#[test]
fn live_proof_scratch_directories_are_unique_and_private() {
    let first = ScratchDir::new("fact-extraction-security");
    let second = ScratchDir::new("fact-extraction-security");

    assert_ne!(first.path(), second.path(), "scratch paths must be unique");
    assert!(first.path().is_dir(), "scratch path must be a directory");
    assert!(second.path().is_dir(), "scratch path must be a directory");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(first.path())
                .expect("read scratch directory metadata")
                .permissions()
                .mode()
                & 0o777,
            0o700,
            "scratch directory must be owner-only",
        );
    }
}

use aria_mcp::process_model_runtime;
use aria_mcp::{build_fact_extraction_cycle, estate_registry::EstateRegistry};
use model_runtime_kit::mootai_child::{MootAIChild, MootAIChildLimits};
use genius_locus_kit::{EstatePreferenceKey, EstatePreferenceValue};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

#[test]
#[ignore = "requires the ONNX Tiny package named by MOOT_NUEXTRACT_ONNX_TINY and the built mootai binary"]
fn live_proof_cycle_from_build_fact_extraction_cycle_files_at_least_one_fact() {
    // Every process-model route reads the mootai OnceLock; every registry constructor reads the config fallback.
    if crate::reexec::run_in_child() {
        return;
    }

    let Some(onnx_asset) = std::env::var_os("MOOT_NUEXTRACT_ONNX_TINY")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
    else {
        println!("skip fact-extraction-live-proof: MOOT_NUEXTRACT_ONNX_TINY is unset or empty");
        return;
    };
    let tokenizer = onnx_asset.join("tokenizer.json");
    let worktree = std::env::var("CARGO_MANIFEST_DIR")
        .map(|m| PathBuf::from(&m).ancestors().nth(4).unwrap().to_path_buf())
        .unwrap_or_else(|_| PathBuf::from("."));
    let mootai_exe = worktree.join("cargo-target/debug/mootai");

    for (label, path) in [
        ("mootai", mootai_exe.as_path()),
        ("onnx_asset", onnx_asset.as_path()),
        ("tokenizer", tokenizer.as_path()),
    ] {
        assert!(path.exists(), "live proof requires {label} at {}", path.display());
    }

    let child = MootAIChild::new(
        &mootai_exe,
        vec!["serve".into()],
        MootAIChildLimits::new(0, 0),
        None,
    )
    .expect("the built mootai must be an executable file");
    process_model_runtime::set_mootai_child(child);

    let scratch_root = ScratchDir::new("mootx01-fact-extraction-live-proof");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch_root.path().to_path_buf()));
    let scratch_dir = scratch_root.path();

    let config_json = format!(
        r#"{{"fact_extraction":{{"onnx_asset":"{onnx_asset}","tokenizer":"{tok}"}}}}"#,
        onnx_asset = onnx_asset.display(),
        tok = tokenizer.display(),
    );
    let config_path = scratch_dir.join("config.json");
    std::fs::write(&config_path, &config_json).expect("write scratch config.json");

    // ----------------------------------------------------------------
    // 3. Create a SQLite estate at the scratch path.
    // ----------------------------------------------------------------
    let estate_dir = scratch_dir.join("estate");
    std::fs::create_dir_all(&estate_dir).expect("create estate dir");
    let db_path = estate_dir.join("live-proof.sqlite");
    let registry =
        EstateRegistry::new_sqlite(db_path.to_str().expect("UTF-8 path"), "live-proof-owner")
            .expect("open SQLite estate");

    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle;

    // ----------------------------------------------------------------
    // 4. Provision fact extraction On (absent, the setting reads off) and open
    //    the kit's test-only permit: the cycle skips while the setting is off,
    //    and GLK refuses fact extraction without the permit.
    // ----------------------------------------------------------------
    {
        let coord_guard = coord.lock().unwrap();
        coord_guard
            .provision_preference(
                &handle,
                EstatePreferenceKey::FactExtraction,
                EstatePreferenceValue::On,
                0,
            )
            .expect("provision fact extraction On");
        coord_guard
            .permit_fact_extraction_for_testing(&handle, 0)
            .expect("permit fact extraction for the live proof");
    }

    // ----------------------------------------------------------------
    // 5. Obtain the dreaming cycle from `build_fact_extraction_cycle`.
    //    This exercises the full wiring: config load → client build →
    //    activation → cycle closure. The same path `EstateHost::launch` in estate_host.rs takes.
    // ----------------------------------------------------------------
    let cycle = build_fact_extraction_cycle(&coord, handle, Some(scratch_dir), None)
        .expect("build_fact_extraction_cycle must return Some with valid config and On setting");

    // ----------------------------------------------------------------
    // 6. File one drawer with cued content.
    //
    //    Content format is calibrated for the NuExtract-tiny model (Qwen2 0.5B).
    //    The model reads the source text to fill the extraction schema:
    //
    //      - "Evidence: <sentence>" → model cites that sentence as
    //        evidenceQuote, which is then exact-matched against the source by
    //        FactGroundingValidator.
    //      - "Asserted:" → model maps the cue word to assertionKind="asserted".
    //
    //    Without these cues the model leaves assertionKind="" (template default,
    //    rejected by into_candidate at fact_extraction_kit/src/candidate.rs) and
    //    cites unrelated sentences as evidence (rejected by FactGroundingValidator
    //    at fact_extraction_kit/src/validator.rs because evidenceQuote must
    //    contain all grounding tokens from subject and object).
    //
    //    This is standard NuExtract usage (cue words guide schema filling).
    //    Both sentences are plainly factual about the Eiffel Tower.
    // ----------------------------------------------------------------
    let content = "Evidence: The Eiffel Tower stands in Paris, France. \
                   Asserted: The Eiffel Tower location is Paris, France.";

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;

    // File via the coordinator's capture path so the audit trail and bits
    // are set exactly as in production.
    let drawer = {
        let coord_guard = coord.lock().unwrap();
        let frame = CaptureFrame::new(
            content,
            CaptureChannel::Typed,
            "live-proof/eiffel",
            LatticeAnchor::udc("0"),
            "live-proof",
            "test-v1",
        );
        coord_guard
            .capture(&handle, frame, now)
            .expect("capture must succeed")
    };
    eprintln!("live proof: filed drawer uuid={}", drawer.id);

    // ----------------------------------------------------------------
    // 7. Invoke the cycle closure once and assert ≥1 fact filed.
    //    `cycle()` calls `run_fact_extraction_batch` via the closure
    //    that `build_fact_extraction_cycle` returned in step 5.
    // ----------------------------------------------------------------
    let facts_filed = cycle().expect("cycle closure must return Ok");

    eprintln!(
        "live proof: cycle returned facts_filed={facts_filed} for drawer {}",
        drawer.id
    );

    assert!(
        facts_filed >= 1,
        "at least one KG fact must be filed for the Eiffel Tower drawer; \
         got facts_filed={facts_filed}"
    );

    eprintln!(
        "live proof PASS: {} KG fact(s) filed via build_fact_extraction_cycle for drawer {}",
        facts_filed, drawer.id,
    );
}
