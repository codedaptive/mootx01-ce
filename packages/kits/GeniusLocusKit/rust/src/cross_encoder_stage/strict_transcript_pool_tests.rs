// codechi:test rit
// strict_transcript_pool_tests.rs — unit tests of the strict transcript pool's
// provenance gate. Swift twin: `strictTranscriptPoolProvenance`.

use crate::recall::{RecallHit, RecallScoreVector};
use locus_kit::drawer::Drawer;

const TRANSCRIPT: &str = "user: when does it open\nassistant: at nine";

/// A hit whose drawer carries `content` and the raw provenance sensitivity
/// `raw` in provenance bits 30-35.
fn hit(id: &str, content: &str, raw: i64) -> RecallHit {
    let mut drawer = Drawer::new(id, content, "room", "test", 0, "e");
    drawer.provenance = raw << 30;
    RecallHit {
        id: id.into(),
        drawer: Some(drawer),
        sources: vec![],
        score: RecallScoreVector::ZERO,
        explanation: vec![],
        span_hit: None,
    }
}

/// Only Normal (0) and Elevated (16) transcripts enter the pool, in input
/// order; Restricted, Secret and every undeclared raw decode fail-closed and
/// are refused, and so is a drawer that is not a transcript.
#[test]
fn strict_transcript_pool_provenance() {
    let hits = [
        hit("raw-32", TRANSCRIPT, 32),
        hit("raw-16", TRANSCRIPT, 16),
        hit("raw-48", TRANSCRIPT, 48),
        hit("raw-8", TRANSCRIPT, 8),
        hit("raw-0", TRANSCRIPT, 0),
        hit("raw-63", TRANSCRIPT, 63),
        hit("prose", "a plain note about opening hours", 0),
    ];
    let pool: Vec<String> = super::strict_transcript_pool(&hits).into_iter().map(|h| h.id).collect();
    assert_eq!(pool, ["raw-16", "raw-0"]);
}
