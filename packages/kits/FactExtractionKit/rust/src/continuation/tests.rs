// codechi:test zit
use super::*;
use crate::FactExtractionError;
/// mootai answers a model the Neural Engine refused (`waiting`) or one it
/// does not host (`modelOff`) with those codes: both leave the work queued,
/// as `unavailable` does. Swift twin: `FactExtractionError.fromWire`.
#[test]
fn waiting_and_model_off_are_unavailable() {
    for code in ["waiting", "modelOff", "unavailable"] {
        assert_eq!(FactExtractionError::from_wire(Some(code), "m".into()), FactExtractionError::Unavailable("m".into()), "{code}");
    }
    assert_eq!(FactExtractionError::from_wire(None, "m".into()), FactExtractionError::InferenceFailed("m".into()));
}
#[test]
fn bounded_chunk_ends_at_a_word_boundary_before_a_long_line_cap() {
    let source="assistant: A shorter name is sexual compulsions. Other alternatives follow.";
    let cap=source.find("compulsions").unwrap()+4;
    let chunk=next_fact_source_chunk(source,0,0,cap).unwrap();
    assert_eq!(chunk.text,"assistant: A shorter name is sexual ");
    assert_eq!(chunk.span.end_utf8_byte,chunk.text.len());
    let next=next_fact_source_chunk(source,chunk.span.end,chunk.span.end_utf8_byte,100).unwrap();
    assert_eq!(format!("{}{}",chunk.text,next.text),source);
    assert!(next.text.starts_with("compulsions."));
}
#[test]
fn continuation_preserves_unicode_offsets() {
    let source = "é😀\nJack's birthday";
    let first = next_fact_source_chunk(source, 0, 0, 6).unwrap();
    assert_eq!(first.text, "é😀\n");
    assert_eq!((first.span.end, first.span.end_utf8_byte), (3, 7));
    let next = next_fact_source_chunk(source, 3, 7, 50).unwrap();
    assert_eq!(next.text, "Jack's birthday");
    assert_eq!(next.span.end_utf8_byte, source.len());
    assert!(next_fact_source_chunk(source, 1, 1, 6).is_none());
}
