use corpus_kit::encoder::SpanEncoder;

use crate::span_encoder_lane_fault::is_lane_fatal;

pub(super) enum BatchCall {
    Vectors(Vec<Vec<f32>>),
    PerDrawer,
    LaneOff,
}

pub(super) fn batch_call(encoder: &dyn SpanEncoder, all_texts: &[String]) -> BatchCall {
    if all_texts.is_empty() {
        return BatchCall::PerDrawer;
    }
    let refs: Vec<&str> = all_texts.iter().map(String::as_str).collect();
    match encoder.encode_spans(&refs) {
        Ok(vectors) if vectors.len() == all_texts.len() => BatchCall::Vectors(vectors),
        Ok(vectors) => {
            eprintln!(
                "mootx01 span encode: batch encoder returned {} vectors for {} spans; encoding per drawer",
                vectors.len(),
                all_texts.len()
            );
            BatchCall::PerDrawer
        }
        Err(error) if is_lane_fatal(&error) => {
            eprintln!("mootx01 span encode: batch encode failed ({error}); lane off, drawers left owed");
            BatchCall::LaneOff
        }
        Err(error) => {
            eprintln!("mootx01 span encode: batch encode failed ({error}); encoding per drawer");
            BatchCall::PerDrawer
        }
    }
}
