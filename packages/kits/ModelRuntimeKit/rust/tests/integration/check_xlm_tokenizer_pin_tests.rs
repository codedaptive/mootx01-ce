// codechi:test zit
use crate::check_xlm_tokenizer_pin_rows::{pin_rows, row_failure};
use crate::xlm_pin_fixture::pinned_asset;
use model_runtime_kit::check_xlm_tokenizer_pin;
use std::path::PathBuf;

#[test]
fn check_xlm_tokenizer_pin_matches_swift_rows() {
    let base = pinned_asset();
    let failures: Vec<String> = pin_rows().iter()
        .filter_map(|(id, mutation, expect)| row_failure(&base, id, mutation, expect)).collect();
    assert!(failures.is_empty(), "failing rows:\n{}", failures.join("\n"));
}

#[test]
#[ignore = "requires MOOT_XLM_TOKENIZER_JSON (the deployed XLM-R tokenizer.json)"]
fn check_xlm_tokenizer_pin_accepts_the_deployed_asset() {
    let path = PathBuf::from(std::env::var_os("MOOT_XLM_TOKENIZER_JSON").expect("MOOT_XLM_TOKENIZER_JSON"));
    assert_eq!(check_xlm_tokenizer_pin(&path), Ok(()));
}
