use super::is_estate_id_schema_name;

const OLD_FORM_SIMPLE: &str = "pk_0123456789abcdef0123456789abcdef";
const OLD_FORM_HYPHENATED: &str = "pk_01234567-89AB-CDEF-0123-456789ABCDEF";

const ACCEPTED: [&str; 2] = [
    "pk_0123456789abcdef0123456789ABCDEF",
    "pk_01234567-89ab-cdef-0123-456789ABCDEF",
];

const REJECTED: [&str; 7] = [
    "pk_foo",
    "pk_0123456789abcdef0123456789abcde",
    "pk_0123456789abcdef0123456789abcdef0",
    "PK_0123456789abcdef0123456789abcdef",
    "moot",
    "moot_archive",
    "pk_01234567-89ab-cdef-0123-456789abcdeg",
];

#[test]
fn predicate_accepts_both_old_forms_and_refuses_every_other_name() {
    assert!(is_estate_id_schema_name(OLD_FORM_SIMPLE));
    assert!(is_estate_id_schema_name(OLD_FORM_HYPHENATED));
    for name in ACCEPTED {
        assert!(is_estate_id_schema_name(name), "{name} is an estate-ID schema");
    }
    for name in REJECTED {
        assert!(!is_estate_id_schema_name(name), "{name} is not an estate-ID schema");
    }
    assert_eq!(REJECTED[1].len() - "pk_".len(), 31, "the 31-digit vector");
    assert_eq!(REJECTED[2].len() - "pk_".len(), 33, "the 33-digit vector");
}
