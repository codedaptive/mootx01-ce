// Twins the Swift test by outcome: an interrupted fact pass leaves span-encode
// dirty. Rust interrupts with an encoder failure; Swift uses cancellation.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, SpanEncoder};
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::EstateCoordinator;
use locus_kit::kg_fact::KGFactOrigin;

use crate::span_encoder_lane_support::{EstateStores, ScriptedSpanEncoder, NOW};

struct FailOnSecondPage {
    live: ScriptedSpanEncoder,
    calls: Arc<AtomicUsize>,
}

impl SpanEncoder for FailOnSecondPage {
    fn spec(&self) -> &EncoderModelSpec {
        self.live.spec()
    }

    fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError> {
        self.live.encode_query(text)
    }

    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        if self.calls.fetch_add(1, Ordering::SeqCst) >= 1 {
            return Err(EncoderError::ModelDead("second page".into()));
        }
        self.live.encode_spans(spans)
    }
}

#[test]
fn an_interrupted_fact_pass_leaves_span_encode_dirty() {
    let stores = EstateStores::new();
    let mut coord = EstateCoordinator::new();
    let handle = stores.open(&mut coord);
    for id in ["fact-one", "fact-two", "fact-three"] {
        coord.add_kg_fact_with_id_and_origin(
            &handle, id, id, "is owned by", "the beta team", "", &KGFactOrigin::default(), NOW,
        ).expect("file fact");
    }
    coord.provision_encoder_batch(&handle, 1).expect("one fact per page");
    let calls = Arc::new(AtomicUsize::new(0));
    coord.install_span_encoder_for_testing(&handle, Arc::new(FailOnSecondPage {
        live: ScriptedSpanEncoder::live(),
        calls: Arc::clone(&calls),
    }));
    coord.duty_debt_at(&handle, DutyKind::SpanEncode, NOW).expect("initial census");
    assert!(!coord.duty_census(&handle).expect("census").dirty.contains(&DutyKind::SpanEncode));

    assert_eq!(coord.encode_owed_fact_vectors(&handle, NOW).expect("fact pass"), 1);

    assert_eq!(calls.load(Ordering::SeqCst), 2, "the second page reached the failing encoder");
    assert_eq!(coord.estate_for(&handle).unwrap().count_fact_vector_debt().unwrap(), 2);
    assert!(coord.duty_census(&handle).expect("census").dirty.contains(&DutyKind::SpanEncode));
    coord.close(&handle).expect("close");
}
