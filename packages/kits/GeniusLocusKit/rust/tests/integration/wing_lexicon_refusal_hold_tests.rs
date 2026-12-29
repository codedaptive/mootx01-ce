use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::brain::duty_census::DutyDebtStatus;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

use crate::attached_corpus::{attached_corpus, register_attached};

const NOW: i64 = 1_790_000_100_000;
const TOKENS: usize = 130_000;

fn status(owed: usize, payable: usize) -> DutyDebtStatus {
    DutyDebtStatus { owed, payable, stop_reason: None }
}

fn dense_estate() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let estate: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(estate, OwnerCredentials::new("wing-refusal-hold"), 0, 100).unwrap();
    let backing = coord.inventory_snapshot_storage(&handle).unwrap();
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    backing.migrate(&corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration()).unwrap();
    register_attached(&mut coord, &handle, corpus);
    coord.set_wing_lexicon_budget_for_tests(8);
    let frames = (0..3).map(|i| {
        let mut frame = CaptureFrame::new(format!("dense{i} ").repeat(TOKENS), CaptureChannel::Typed, "notes",
            LatticeAnchor::udc("100"), "wing-refusal-hold", "deterministic");
        frame.wing = Some("Dense".into());
        frame
    }).collect();
    coord.estate_for(&handle).unwrap().capture_batch(frames, NOW).unwrap();
    (coord, handle)
}

#[test]
fn wing_lexicon_refusal_hold_survives_a_count_and_yields_to_a_budget_change() {
    let (mut coord, handle) = dense_estate();
    let kind = DutyKind::WingLexicon;
    assert_eq!(coord.duty_debt_at(&handle, kind, NOW).unwrap(), 1);
    assert!(coord.enqueue_duty(&handle, kind, NOW).unwrap());

    let first = coord.drain_duty(&handle, kind, NOW).map(|report| report.units_paid);
    let refused = coord.duty_debt_status(&handle, kind, NOW).unwrap();
    coord.duty_batch_ran(&handle, kind);
    coord.duty_debt_at(&handle, kind, NOW + 1_000).unwrap();
    let recounted = coord.duty_debt_status(&handle, kind, NOW + 1_000).unwrap();
    coord.enqueue_owed_duties(&handle, NOW + 1_000).unwrap();
    let resident = coord.drain_duty(&handle, kind, NOW + 1_000).unwrap().jobs_run;
    assert!(coord.enqueue_duty(&handle, kind, NOW + 60_000).unwrap());
    let refused_again = coord.drain_duty(&handle, kind, NOW + 60_000).map(|report| report.units_paid);
    let held_again = coord.duty_debt_status(&handle, kind, NOW + 60_000).unwrap();
    coord.set_wing_lexicon_budget_for_tests(16);
    let rebudgeted = coord.duty_debt_status(&handle, kind, NOW + 60_000).unwrap();
    assert!(coord.enqueue_duty(&handle, kind, NOW + 180_000).unwrap());
    let retried = coord.drain_duty(&handle, kind, NOW + 180_000).map(|report| report.units_paid);
    let reheld = coord.duty_debt_status(&handle, kind, NOW + 180_000).unwrap();

    let rows: [(&str, bool); 9] = [
        ("a work-limit wing does not fail the drain", matches!(first, Ok(0))),
        ("the refused wing is owed and not payable", refused == status(1, 0)),
        ("a fresh count keeps the hold", recounted == status(1, 0)),
        ("the resident queues no wing nothing can pay", resident == 0),
        ("a drain after the back-off refuses it again without failing", matches!(refused_again, Ok(0))),
        ("the second refusal keeps the hold", held_again == status(1, 0)),
        ("a budget change makes it payable", rebudgeted == status(1, 1)),
        ("the next drain tries it again without failing", matches!(retried, Ok(0))),
        ("the retry holds it at the new budget", reheld == status(1, 0)),
    ];
    for (row, holds) in rows {
        assert!(holds, "{row}");
    }
}

#[test]
fn wing_lexicon_refusal_hold_yields_to_a_content_change() {
    let (mut coord, handle) = dense_estate();
    let kind = DutyKind::WingLexicon;
    assert!(coord.enqueue_duty(&handle, kind, NOW).unwrap());
    assert!(matches!(coord.drain_duty(&handle, kind, NOW).map(|report| report.units_paid), Ok(0)));
    assert_eq!(coord.duty_debt_status(&handle, kind, NOW).unwrap(), status(1, 0));

    let mut frame = CaptureFrame::new("dense3 ".repeat(TOKENS), CaptureChannel::Typed, "notes",
        LatticeAnchor::udc("100"), "wing-refusal-hold", "deterministic");
    frame.wing = Some("Dense".into());
    coord.estate_for(&handle).unwrap().capture_batch(vec![frame], NOW + 1_000).unwrap();
    assert_eq!(coord.duty_debt_status(&handle, kind, NOW + 1_000).unwrap(), status(1, 1),
        "a content change makes the refused wing payable");

    assert!(coord.enqueue_duty(&handle, kind, NOW + 60_000).unwrap(),
        "the changed wing queues after the calm back-off");
    let retried = coord.drain_duty(&handle, kind, NOW + 60_000).map(|report| report.units_paid);
    let reheld = coord.duty_debt_status(&handle, kind, NOW + 60_000).unwrap();
    let rows: [(&str, bool); 2] = [
        ("the changed wing is retried without failing", matches!(retried, Ok(0))),
        ("the retry holds the changed wing", reheld == status(1, 0)),
    ];
    for (row, holds) in rows {
        assert!(holds, "{row}");
    }
}
