use super::*;

#[test]
fn key_hex_message_states_the_length_and_both_cases() {
    assert!(KEY_HEX_MESSAGE.contains("64"), "{KEY_HEX_MESSAGE}");
    assert!(KEY_HEX_MESSAGE.contains("a-f, A-F"), "{KEY_HEX_MESSAGE}");
}
