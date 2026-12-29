use corpus_kit::encoder::SpanEncoder;
use locus_kit::kg_fact::KGFact;

use crate::brain::foreground_gate::ForegroundGate;
use crate::brain::span_encode_duty::WRITE_CHUNK_DRAWERS;
use super::fact_vector_texts;

pub(crate) type FactHalves = Vec<Result<Vec<Vec<f32>>, String>>;

pub(crate) fn encode_fact_halves(facts: &[KGFact], encoder: &dyn SpanEncoder, gate: Option<&ForegroundGate>)
    -> (FactHalves, bool) {
    if facts.is_empty() {
        return (Vec::new(), false);
    }
    if gate.is_some_and(ForegroundGate::is_busy) {
        return (Vec::new(), true);
    }
    let all_texts: Vec<String> = facts.iter().flat_map(fact_vector_texts).collect();
    let refs: Vec<&str> = all_texts.iter().map(String::as_str).collect();
    match encoder.encode_spans(&refs) {
        Ok(vectors) if vectors.len() == all_texts.len() => {
            return (vectors.chunks(2).map(|pair| Ok(pair.to_vec())).collect(), false);
        }
        Ok(vectors) => eprintln!(
            "[glk] factVectors: batch encoder returned {} vectors for {} halves — encoding per fact",
            vectors.len(),
            all_texts.len()
        ),
        Err(error) if crate::span_encoder_lane_fault::is_lane_fatal(&error) => {
            eprintln!("[glk] factVectors: batch encode failed ({error:?}) — lane off, facts left owed");
            return (Vec::new(), false);
        }
        Err(error) => eprintln!("[glk] factVectors: batch encode failed ({error:?}) — encoding per fact"),
    }
    encode_each_fact(facts, encoder, gate)
}

fn encode_each_fact(facts: &[KGFact], encoder: &dyn SpanEncoder, gate: Option<&ForegroundGate>) -> (FactHalves, bool) {
    let mut halves = Vec::with_capacity(facts.len());
    for (index, fact) in facts.iter().enumerate() {
        if index % WRITE_CHUNK_DRAWERS == 0 && gate.is_some_and(ForegroundGate::is_busy) {
            return (halves, true);
        }
        let texts = fact_vector_texts(fact);
        let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
        halves.push(match encoder.encode_spans(&refs) {
            Ok(vectors) if vectors.len() == 2 => Ok(vectors),
            Ok(vectors) => Err(format!("encoder returned {} vectors for the 2 halves of fact {}", vectors.len(), fact.id)),
            Err(error) if crate::span_encoder_lane_fault::is_lane_fatal(&error) => break,
            Err(error) => Err(error.to_string()),
        });
    }
    (halves, false)
}
