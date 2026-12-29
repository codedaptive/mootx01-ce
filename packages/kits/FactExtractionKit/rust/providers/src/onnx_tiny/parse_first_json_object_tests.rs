// codechi:test zit
use super::parse_first_json_object;
use crate::onnx_tiny::raw_batch::RawBatch;

#[test]
fn parser_accepts_one_complete_object_and_ignores_trailing_tokens() {
    let batch: RawBatch =
        parse_first_json_object("prefix {\"facts\":[]} trailing model chatter").unwrap();
    assert_eq!(batch.facts.unwrap().len(), 0);
}
