use crate::duty_stream_support::{corpus, open, wall_now_ms, KIND, NOW};
use crate::scratch::ScratchDir;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

#[test]
fn retrain_census_race() {
    let mut failures = Vec::new();
    for (case, fold_during_retrain, expected_debt) in [
        ("a fold during the retrain keeps the recount", true, 1),
        ("no fold during the retrain settles at 0", false, 0),
    ] {
        let result = std::panic::catch_unwind(|| {
            let scratch = ScratchDir::new("retrain-census-race");
            let (mut coord, handle, _) = open(&scratch.file("estate.sqlite"));
            corpus(&mut coord, &handle, 8);
            assert!(coord.basis_retrain_owed(&handle).unwrap(), "{case}");
            assert_eq!(coord.duty_debt_at(&handle, KIND, wall_now_ms()).unwrap(), 1, "{case}");

            let before = coord.recall_generation(&handle);
            coord.basis_retrain_began(&handle);
            assert_eq!(coord.recall_generation(&handle) - before, 1, "{case}");
            if fold_during_retrain {
                let frame = CaptureFrame::new(
                    "a drawer captured during retraining",
                    CaptureChannel::Typed,
                    "retrain",
                    LatticeAnchor::udc("100"),
                    "duty-reclaim",
                    "test",
                );
                // Stamped after the wall clock, which the census cursor follows,
                // so the mid-retrain fold reads this write.
                let later = wall_now_ms().max(NOW) + 1_000;
                coord.capture(&handle, frame, later).unwrap();
                assert_eq!(coord.duty_debt_at(&handle, KIND, wall_now_ms()).unwrap(), 1, "{case}");
            }
            coord.record_retrain_outcome(&handle, true);
            let before_end = coord.recall_generation(&handle);
            coord.basis_retrain_ended(&handle);
            assert_eq!(coord.recall_generation(&handle) - before_end, 1, "{case}");
            assert_eq!(coord.duty_debt_at(&handle, KIND, wall_now_ms()).unwrap(), expected_debt, "{case}");
        });
        if result.is_err() {
            failures.push(case);
        }
    }
    let scratch = ScratchDir::new("reindex-recall-generation");
    let (coord, handle, _) = open(&scratch.file("estate.sqlite"));
    assert_eq!(coord.recall_generation(&handle), 0);
    coord.reindex_corpus(&handle, NOW).unwrap();
    assert_eq!(coord.recall_generation(&handle), 2);
    // With a corpus the retrain runs and returns through its Ok exit.
    let scratch = ScratchDir::new("reindex-recall-generation-corpus");
    let (mut coord, handle, _) = open(&scratch.file("estate.sqlite"));
    corpus(&mut coord, &handle, 8);
    let before = coord.recall_generation(&handle);
    coord.reindex_corpus(&handle, NOW).unwrap();
    assert_eq!(coord.recall_generation(&handle) - before, 2);
    assert!(failures.is_empty(), "retrain census rows failed: {failures:?}");
}
