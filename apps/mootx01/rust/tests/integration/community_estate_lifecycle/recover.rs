//! `moot_community_estate_recover`: refused without authority.
//!
//! Integration group: its dispatch is set up over a temporary layout directory.

use mootx01_cli::test_support::community::{call, setup};
use serde_json::json;

#[test]
fn a3_e8_recover_without_authority_is_refused() {
    let (_dir, _, d) = setup(false);
    assert_eq!(call(&d, "recover", json!({"choiceID":"restore-last-good"})), json!({"state":"blocked","reason":"authority-insufficient"}));
}
