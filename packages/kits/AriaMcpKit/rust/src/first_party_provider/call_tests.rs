// codechi:test zit
use super::call_test_support::with_call;

#[test]
fn call_refusal_uses_its_operation_name_and_is_not_retryable() {
    with_call("moot_memory_get", |call| {
        let result = call.refusal("caller_mismatch", "wrong caller");
        assert_eq!(result["structuredContent"]["tool"], "moot_memory_get");
        assert_eq!(result["structuredContent"]["error"]["retryable"], false);
        assert_eq!(result["isError"], true);
    });
}
