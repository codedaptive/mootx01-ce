// codechi:test rit
use crate::community::contract::parse_wire_uuid;
use uuid::Uuid;

#[test]
fn wire_uuid_accepts_lowercase_and_refuses_misshapen_forms() {
    assert_eq!(
        parse_wire_uuid("abcdefab-cdef-abcd-efab-cdefabcdefab").map(|id| id.as_u128()),
        Some(0xabcdefab_cdef_abcd_efab_cdefabcdefab)
    );
    for bad in [
        "abcdefabc-def-abcd-efab-cdefabcdefab",
        "abcdefab-cdef-abcd-efab-cdefabcdefag",
        "abcdefab-cdef-abcd-efab-cdefabcdefa",
        "abcdefab-cdef-abcd-efab-cdefabcdefab0",
        "",
    ] {
        assert_eq!(parse_wire_uuid(bad), None, "{bad}");
    }
}

#[test]
fn community_wire_uuid_requires_hyphenated_form() {
    assert_eq!(parse_wire_uuid("ABCDEFAB-CDEF-ABCD-EFAB-CDEFABCDEFAB"), Uuid::parse_str("abcdefab-cdef-abcd-efab-cdefabcdefab").ok());
    for bad in ["abcdefabcdefabcdefabcdefabcdefab", "{abcdefab-cdef-abcd-efab-cdefabcdefab}", "urn:uuid:abcdefab-cdef-abcd-efab-cdefabcdefab"] {
        assert!(parse_wire_uuid(bad).is_none(), "{bad}");
    }
}
