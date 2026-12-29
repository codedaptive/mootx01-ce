// Over-length producer answers are cut to the 120-character subject contract.

use std::sync::Arc;

use genius_locus_kit::{SubjectProducer, SubjectProducerError};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use super::support::{open_estate, NOW};

/// Answers over the 120-character contract, the shapes the on-device model
/// returns for dense technical drawers. Twin of Swift `OverLengthProducer`.
struct OverLengthProducer;
impl OverLengthProducer {
    /// 40 four-character words ("w01 " .. "w40"): 159 characters.
    fn words() -> String {
        (1..=40).map(|i| format!("w{i:02}")).collect::<Vec<_>>().join(" ")
    }
}
impl SubjectProducer for OverLengthProducer {
    fn pipeline_version(&self) -> &str { "over-length-v1" }
    fn subject_for_content(&self, content: &str) -> Result<String, SubjectProducerError> {
        Ok(if content.starts_with("words") {
            Self::words()
        } else if content.starts_with("identifier") {
            "x".repeat(150)
        } else {
            // 130 two-scalar grapheme clusters (e + combining acute), no space.
            "e\u{301}".repeat(130)
        })
    }
}

/// A long answer becomes a subject of at most 120 characters (grapheme
/// clusters), cut at its last word boundary; an answer with no boundary is
/// cut at the limit, so the drawer never ends without a subject. Twin of
/// Swift `overLengthAnswersAreCutAtAWordBoundary`.
#[test]
fn over_length_answers_are_cut_at_a_word_boundary() {
    let (mut coord, handle) = open_estate();
    for content in ["words drawer", "identifier drawer", "accent drawer"] {
        let frame = CaptureFrame::new(
            content.to_string(),
            CaptureChannel::Typed,
            "backfill-tests",
            LatticeAnchor::udc("000"),
            "subject-backfill-tests",
            "test-model-v1",
        );
        coord.capture(&handle, frame, NOW).expect("capture must succeed");
    }
    coord
        .register_subject_producer(&handle, Arc::new(OverLengthProducer))
        .expect("register must succeed");
    let report = coord.subject_backfill_sweep(&handle, 10, NOW + 10).unwrap();
    assert_eq!((report.written, report.refused, report.skipped_inadmissible), (3, 0, 0));
    let drawers = coord.estate_for(&handle).unwrap().all_drawers().unwrap();
    let subject = |prefix: &str| {
        drawers
            .iter()
            .find(|d| d.content.starts_with(prefix))
            .and_then(|d| d.subject.clone())
            .expect("every drawer ends with a subject")
    };
    // The last space within the first 121 characters is at index 119, after w30.
    let words: Vec<String> = (1..=30).map(|i| format!("w{i:02}")).collect();
    assert_eq!(subject("words"), words.join(" "));
    assert_eq!(subject("identifier"), "x".repeat(120));
    let accent = subject("accent");
    assert_eq!(accent, "e\u{301}".repeat(120));
    assert_eq!(locus_kit::drawer_store::subject_length(&accent), 120);
}
