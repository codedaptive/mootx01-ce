// codechi:test zut
use crate::community::contract::invalid_params;

#[test]
fn invalid_params_is_code_32602_with_the_message_and_no_data() {
    let error = invalid_params("tool: bad argument".into());
    assert_eq!((error.code, error.message.as_str(), error.data), (-32602, "tool: bad argument", None));
}
