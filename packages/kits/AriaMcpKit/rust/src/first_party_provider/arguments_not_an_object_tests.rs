// codechi:test rit
use super::arguments_not_an_object::arguments_not_an_object;
use serving_lib::JSONRPCError;

#[test]
fn non_object_arguments_return_invalid_params() {
    assert_eq!(arguments_not_an_object(), JSONRPCError::new(-32602, "tools/call arguments must be an object"));
}
