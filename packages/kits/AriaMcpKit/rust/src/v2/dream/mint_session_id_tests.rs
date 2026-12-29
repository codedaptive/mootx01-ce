// codechi:test zit
use super::mint_session_id;
use super::test_support::assert_session_id_form;

/// V2 (form). `mint_session_id` returns a lowercase hyphenated UUID in the
/// 36-character form, and two calls return different ids. The form is what
/// lands in the bracket reason. Distinct ids are what keep one run's markers
/// apart from the next run's in the audit log.
#[test]
fn minted_session_id_has_canonical_form_and_varies() {
    let first = mint_session_id();
    let second = mint_session_id();
    assert_session_id_form(&first);
    assert_session_id_form(&second);
    assert_ne!(first, second, "two minted session ids must differ");
}
