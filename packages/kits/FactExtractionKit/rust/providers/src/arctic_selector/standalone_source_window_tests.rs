// codechi:test rit
use super::*;

#[test]
fn check_standalone_source_window_refuses_more_than_512_ids() {
    let refused = Err(FactExtractionError::InvalidRequest("selector source exceeds 512 tokens".into()));
    let rows = [(511, Ok(())), (512, Ok(())), (513, refused)];
    for (count, expected) in rows {
        assert_eq!(check_standalone_source_window(count), expected, "{count}");
    }
}
