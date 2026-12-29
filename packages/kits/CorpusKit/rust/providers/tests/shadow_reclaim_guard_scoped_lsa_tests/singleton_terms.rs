// codechi:test rit
use corpus_kit_providers::{ScopedBuildRequest, ScopedLsaDocument, ScopedLsaIndex};

use super::support::*;

/// SPEC I-7 scoped LSA full vocabulary; Swift covers rare-term retention at the
/// provider level in ScopedLSAWingProviderTests.wingProviderKeepsSingletonTermsBeyondLegacyColumns.
#[test]
fn scoped_lsa_keeps_singleton_query_terms_beyond_the_legacy_512_columns() {
    let (config, _scratch) = scratch_configuration();
    let (storage, vectors) = open(&config);
    let index = ScopedLsaIndex::new(storage, vectors);
    let common = (0..600).map(|i| format!("common{i}")).collect::<Vec<_>>().join(" ");
    let cohort: Vec<_> = ["birthday march12th jordan", "orchard apples planting", "compiler memory crash"]
        .into_iter().enumerate().map(|(i, rare)| {
            let text = format!("{common} {rare}");
            ScopedLsaDocument { id: format!("rare-{i}"), revision: 1,
                digest: corpus_kit::content::content_digest(&text), text }
        }).collect();
    let report = index.build_wing_lsa(&ScopedBuildRequest { wing_id: WING.into(),
        membership_revision: "rare-terms".into(), max_documents: 3, now_millis: NOW_MILLIS },
        &cohort, || Ok(true)).unwrap();
    assert!(report.completed);
    let read = index.query_wing_lsa("birthday march12th jordan", WING, 3, &cohort, None).unwrap().unwrap();
    assert_eq!(read.matches.len(), 3);
    assert_eq!(read.matches[0].item_id, "rare-0");
    let mut edited = cohort.clone();
    edited[0].revision += 1;
    let read = index.query_wing_lsa("birthday", WING, 3, &edited, None).unwrap().unwrap();
    assert!(read.matches.iter().all(|hit| hit.item_id != "rare-0"));
}
