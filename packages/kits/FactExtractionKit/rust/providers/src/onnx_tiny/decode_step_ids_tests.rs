use super::*;
use fact_extraction_kit::FactExtractionError;

#[test]
fn decode_step_ids_refuses_past_int32() {
    let cases = [
        (42, 17, Ok((42, 17))),
        (2_147_483_648, 17, Err(FactExtractionError::InferenceFailed("NuExtract decode_b input is past Int32".into()))),
        (42, 2_147_483_648, Err(FactExtractionError::InferenceFailed("NuExtract decode_b input is past Int32".into()))),
    ];
    for (token, position, expected) in cases {
        assert_eq!(decode_step_ids(token, position), expected);
    }
}
