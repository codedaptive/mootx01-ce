use std::sync::Mutex;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, Pooling, SpanEncoder};
use locus_kit::kg_fact::KGFact;

use super::encode_fact_halves::encode_fact_halves;
use crate::{ForegroundGate, ForegroundTicket};

enum Reply {
    Vectors(usize),
    Fail(EncoderError),
}

#[derive(Clone, Copy)]
enum Gate {
    Absent,
    Busy,
    EnterOnCall(usize),
}

struct ScriptedEncoder {
    spec: EncoderModelSpec,
    replies: Mutex<Vec<Reply>>,
    calls: Mutex<usize>,
    gate: ForegroundGate,
    enter_on_call: usize,
    held: Mutex<Vec<ForegroundTicket>>,
}

impl ScriptedEncoder {
    fn new(mut replies: Vec<Reply>, gate: ForegroundGate, enter_on_call: usize) -> Self {
        replies.reverse();
        let spec = EncoderModelSpec { model_id: "m".into(), model_version: "v1".into(), dim: 2, query_prefix: String::new(),
            doc_prefix: String::new(), pooling: Pooling::Mean, tokenizer_hash: "h".into(), window_words: 3, overlap_divisor: 2,
            max_spans: 4, max_sequence: 512 };
        Self { spec, replies: Mutex::new(replies), calls: Mutex::new(0), gate, enter_on_call, held: Mutex::new(Vec::new()) }
    }
}

impl SpanEncoder for ScriptedEncoder {
    fn spec(&self) -> &EncoderModelSpec { &self.spec }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, EncoderError> { Ok(vec![1.0, 0.0]) }
    fn encode_spans(&self, _spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        let mut calls = self.calls.lock().unwrap();
        *calls += 1;
        if *calls == self.enter_on_call {
            self.held.lock().unwrap().push(self.gate.enter());
        }
        match self.replies.lock().unwrap().pop().expect("a scripted reply") {
            Reply::Vectors(count) => Ok(vec![vec![1.0, 0.0]; count]),
            Reply::Fail(error) => Err(error),
        }
    }
}

fn facts(count: usize) -> Vec<KGFact> {
    (0..count).map(|i| KGFact::new(format!("fact-{i}"), "Ada".into(), "lives_in".into(), "Paris".into(), "source".into(), 0)).collect()
}

#[test]
fn encode_fact_halves_rows() {
    let inference = || Reply::Fail(EncoderError::InferenceFailed("bad".into()));
    let per_fact = |count: usize| -> Vec<Reply> { std::iter::once(Reply::Vectors(3)).chain((0..count).map(|_| Reply::Vectors(2))).collect() };
    let rows: Vec<(&str, usize, Gate, Vec<Reply>, Vec<&str>, usize, bool)> = vec![
        ("no facts makes no call", 0, Gate::Absent, vec![], vec![], 0, false),
        ("one batch call carries every half", 2, Gate::Absent, vec![Reply::Vectors(4)], vec!["ok", "ok"], 1, false),
        ("a wrong batch count encodes per fact", 2, Gate::Absent, per_fact(2), vec!["ok", "ok"], 3, false),
        ("a lane-fatal batch leaves every fact owed", 2, Gate::Absent,
            vec![Reply::Fail(EncoderError::ModelDead("off".into()))], vec![], 1, false),
        ("a per-fact lane-fatal error ends the list", 3, Gate::Absent,
            vec![inference(), Reply::Vectors(2), Reply::Fail(EncoderError::DeadlineExceeded("run".into()))], vec!["ok"], 3, false),
        ("a per-fact wrong count or error is that fact's failure", 3, Gate::Absent,
            vec![inference(), Reply::Vectors(1), inference(), Reply::Vectors(2)], vec!["err", "err", "ok"], 4, false),
        ("no facts under a busy gate makes no call and does not give way", 0, Gate::Busy, vec![], vec![], 0, false),
        ("a busy gate before the batch makes no call and gives way", 2, Gate::Busy, vec![], vec![], 0, true),
        ("a gate busy after the batch call gives way before fact 0", 2, Gate::EnterOnCall(1), per_fact(0), vec![], 1, true),
        ("a gate busy during fact 7 gives way before fact 8", 10, Gate::EnterOnCall(9),
            per_fact(8), vec!["ok", "ok", "ok", "ok", "ok", "ok", "ok", "ok"], 9, true),
    ];
    for (name, count, gate, replies, expected, calls, gave_way) in rows {
        let shared = ForegroundGate::default();
        let held = matches!(gate, Gate::Busy).then(|| shared.enter());
        let enter_on_call = if let Gate::EnterOnCall(call) = gate { call } else { 0 };
        let encoder = ScriptedEncoder::new(replies, shared.clone(), enter_on_call);
        let given = (!matches!(gate, Gate::Absent)).then_some(&shared);
        let (halves, gave) = encode_fact_halves(&facts(count), &encoder, given);
        drop(held);
        let shape: Vec<&str> = halves.iter().map(|half| match half {
            Ok(vectors) if vectors.len() == 2 => "ok",
            Ok(_) => "wrong",
            Err(_) => "err",
        }).collect();
        assert_eq!((shape, *encoder.calls.lock().unwrap(), gave), (expected, calls, gave_way), "{name}");
    }
}
