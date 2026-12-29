// codechi:test rit
use corpus_kit::corpus_provider_counts_store::{
    CorpusProviderCountsStore, PersistedCountsReference,
};
use corpus_kit_providers::ScopedLsaIndex;
use std::collections::BTreeSet;

use super::support::*;

// ── T4: wing build resume ──────────────────────────────────────────────────

/// T4. A completed wing build resumes the orphan it found. It publishes the
/// orphan's generation G (serving G, not G + 1), ends the building shadow, and
/// leaves exactly the cohort under the `<model>@G` reference key, because the
/// build deletes its own stale rows for G before it writes.
#[test]
fn t4_wing_build_resumes_orphan() {
    let model = ScopedLsaIndex::model_id(WING).expect("wing model id");
    let (config, _scratch) = scratch_configuration();

    let (storage, vectors) = open(&config);
    publish_first_generation(&storage, &vectors);
    assert_eq!(
        serving_generation(storage.as_ref(), &model),
        1,
        "setup: the first wing build publishes generation 1"
    );
    let orphan = seed_orphan(&vectors, &model);
    assert_eq!(orphan, 2, "setup: the orphan is at the serving generation + 1");
    // A reference row a stopped build wrote under the orphan's key, for a
    // content ID that is no longer in the cohort.
    CorpusProviderCountsStore::new(storage.clone())
        .upsert_reference_into(
            &PersistedCountsReference {
                model_id: format!("{model}@{orphan}"),
                model_version: MODEL_VERSION.to_string(),
                content_id: GHOST_CONTENT.to_string(),
                revision: 1,
                digest: "ghost-digest".to_string(),
                updated_at_millis: NOW_MILLIS,
                flags: 0,
                growth_term_digests: Vec::new(),
            },
            &storage.row_store(),
        )
        .expect("write stale reference row");
    drop(vectors);
    drop(storage);

    let (storage, vectors) = open(&config);
    let documents = cohort();
    let index = ScopedLsaIndex::new(storage.clone(), vectors.clone());
    let report = index
        .build_wing_lsa(&request(documents.len()), &documents, || Ok(true))
        .expect("resumed wing build");
    assert!(report.completed, "setup: the resumed wing build completes: {report:?}");

    let building = vectors
        .building_shadow_generations()
        .expect("list building shadows");
    assert!(
        !building.contains_key(&model),
        "B-30: a completed wing build ends the building shadow of its model; building = {building:?}"
    );
    assert_eq!(
        serving_generation(storage.as_ref(), &model),
        orphan,
        "B-30: a completed wing build that found the orphan at G publishes G, not G + 1"
    );
    let cohort_ids: BTreeSet<String> = documents.iter().map(|d| d.id.clone()).collect();
    assert_eq!(
        reference_content_ids(&storage, &format!("{model}@{orphan}")),
        cohort_ids,
        "B-30: the resumed build re-derives every row, so the references under <model>@G \
         are exactly the cohort"
    );
}

// ── T5: wing build abandon ─────────────────────────────────────────────────

/// T5. A wing build refused by the document budget ends without publishing. It
/// abandons the orphan it found, and the serving generation stays where it was.
#[test]
fn t5_refused_wing_build_abandons_orphan() {
    let model = ScopedLsaIndex::model_id(WING).expect("wing model id");
    let (config, _scratch) = scratch_configuration();

    let (storage, vectors) = open(&config);
    publish_first_generation(&storage, &vectors);
    assert_eq!(
        serving_generation(storage.as_ref(), &model),
        1,
        "setup: the first wing build publishes generation 1"
    );
    let orphan = seed_orphan(&vectors, &model);
    assert_eq!(orphan, 2, "setup: the orphan is at the serving generation + 1");
    drop(vectors);
    drop(storage);

    let (storage, vectors) = open(&config);
    let documents = cohort();
    let index = ScopedLsaIndex::new(storage.clone(), vectors.clone());
    // One document fewer than the cohort: the budget refuses the build.
    let report = index
        .build_wing_lsa(&request(documents.len() - 1), &documents, || Ok(true))
        .expect("refused wing build reports");
    assert_eq!(
        report.reason.as_deref(),
        Some("work_budget"),
        "setup: the document budget refuses the build; report = {report:?}"
    );

    let building = vectors
        .building_shadow_generations()
        .expect("list building shadows");
    assert!(
        !building.contains_key(&model),
        "B-30: a refused wing build abandons the orphan it owns; building = {building:?}"
    );
    assert_eq!(
        serving_generation(storage.as_ref(), &model),
        1,
        "B-30: an unfinished wing build leaves the serving generation where it was (S = 1)"
    );
}

// ── T9: wing build error after resume ──────────────────────────────────────

/// T9. A wing build that resumes the orphan and then fails ends the orphan. The
/// first two `still_current` checks pass, so the build resumes G and writes its
/// rows under it. The third check, the pre-publish recheck, returns an error. The
/// error reaches the caller, the orphan is abandoned, and the serving generation
/// stays at S.
#[test]
fn t9_wing_build_throw_after_resume_leaves_no_building_shadow() {
    let model = ScopedLsaIndex::model_id(WING).expect("wing model id");
    let (config, _scratch) = scratch_configuration();

    let (storage, vectors) = open(&config);
    publish_first_generation(&storage, &vectors);
    assert_eq!(
        serving_generation(storage.as_ref(), &model),
        1,
        "setup: the first wing build publishes generation 1"
    );
    let orphan = seed_orphan(&vectors, &model);
    assert_eq!(orphan, 2, "setup: the orphan is at the serving generation + 1");
    drop(vectors);
    drop(storage);

    let (storage, vectors) = open(&config);
    let documents = cohort();
    let index = ScopedLsaIndex::new(storage.clone(), vectors.clone());
    // Check 1 runs before the shadow is resumed and check 2 just before it, so the
    // build has resumed G when check 3 (the pre-publish recheck) errors.
    let mut checks = 0;
    let result = index.build_wing_lsa(&request(documents.len()), &documents, || {
        checks += 1;
        if checks <= 2 {
            Ok(true)
        } else {
            Err("forced pre-publish recheck failure".to_string())
        }
    });
    assert!(
        result.is_err(),
        "setup: the pre-publish recheck error reaches the caller; result = {result:?}"
    );

    let building = vectors
        .building_shadow_generations()
        .expect("list building shadows");
    assert!(
        !building.contains_key(&model),
        "B-30: a wing build that fails after it resumes its orphan ends that shadow; \
         building = {building:?}"
    );
    assert_eq!(
        serving_generation(storage.as_ref(), &model),
        1,
        "B-30: a failed wing build leaves the serving generation where it was (S = 1)"
    );
}
