use corpus_kit::encoder::SpanEncoder;

use super::SpanEncodeFailureKind;

pub(super) enum DrawerFailure {
    Kind(SpanEncodeFailureKind),
    LaneFatal,
}

pub(super) fn encode_drawer(
    encoder: &dyn SpanEncoder,
    drawer_id: &str,
    texts: &[String],
    span_count: usize,
) -> Result<Vec<Vec<f32>>, DrawerFailure> {
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    match encoder.encode_spans(&refs) {
        Ok(vectors) if vectors.len() == span_count => Ok(vectors),
        Ok(vectors) => {
            eprintln!(
                "mootx01 span encode: drawer={drawer_id} error: encoder returned {} vectors for {span_count} spans",
                vectors.len()
            );
            Err(DrawerFailure::Kind(SpanEncodeFailureKind::WrongVectorCount))
        }
        Err(error) => {
            eprintln!("mootx01 span encode: drawer={drawer_id} error: {error}");
            Err(SpanEncodeFailureKind::of_error(&error).map_or(DrawerFailure::LaneFatal, DrawerFailure::Kind))
        }
    }
}
