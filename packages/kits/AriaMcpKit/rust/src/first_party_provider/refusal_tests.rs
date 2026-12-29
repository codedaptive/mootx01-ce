// codechi:test zit
use super::refusal::refusal;
use crate::v2::{operation::V2OperationEffect, render::V2ResultMeta};

#[test]
fn provider_refusal_is_a_nonretryable_v2_error() {
    let result = refusal("moot_memory_get", &V2ResultMeta::incomplete("1.3.0", "digest", V2OperationEffect::Read), "caller_mismatch", "wrong caller");
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["surface_version"], "v2");
    assert_eq!(result["structuredContent"]["tool"], "moot_memory_get");
    assert_eq!(result["structuredContent"]["error"]["retryable"], false);
}
