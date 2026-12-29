// codechi:test zut
use crate::engine_refusal::canary_token::canary_token;

#[test]
fn canary_token_differs_between_calls() {
    assert_ne!(canary_token(), canary_token());
}
