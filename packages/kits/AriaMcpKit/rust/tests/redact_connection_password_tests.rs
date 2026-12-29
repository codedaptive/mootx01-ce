// codechi:test zit
//! The shared redaction vectors of `runtime::redact_connection_password`, numbered as
//! the Swift twin numbers them. Pure string tests, so they run in the unit group.

use aria_mcp::runtime::redact_connection_password;

// MARK: - Redaction

// The shared redaction vectors, numbered as the Swift twin numbers them. One test
// per vector, so a failure names the vector. The rule: the text is kept up to and
// including the first `=` or `://`, whichever comes first, and `***` follows; text
// with neither is returned unchanged. A libpq password can only follow a `=` (the
// key-value form, any key) or a `://` (the URL form), so nothing a password could
// sit in survives. Over-masking is accepted.

#[test]
fn redact_connection_password_vector_01_url_userinfo_password() {
    assert_eq!(redact_connection_password("postgres://u:s3cret@h/db"), "postgres://***");
}

#[test]
fn redact_connection_password_vector_02_url_without_a_password() {
    assert_eq!(redact_connection_password("postgres://u@h/db"), "postgres://***");
}

#[test]
fn redact_connection_password_vector_03_keyword_form_masked_after_the_first_equals() {
    assert_eq!(redact_connection_password("host=x password=s3cret user=y"), "host=***");
}

#[test]
fn redact_connection_password_vector_04_key_case_kept() {
    assert_eq!(redact_connection_password("Password=abc;Host=z"), "Password=***");
}

#[test]
fn redact_connection_password_vector_05_plain_name_unchanged() {
    assert_eq!(redact_connection_password("alpha"), "alpha");
}

#[test]
fn redact_connection_password_vector_06_quoted_value_with_a_space() {
    assert_eq!(redact_connection_password("host=h password='ab cd' dbname=x"), "host=***");
}

#[test]
fn redact_connection_password_vector_07_jdbc_url() {
    assert_eq!(redact_connection_password("jdbc:postgresql://u:pw@h/db"), "jdbc:postgresql://***");
}

#[test]
fn redact_connection_password_vector_08_no_break_space_before_the_key() {
    assert_eq!(redact_connection_password("host=h\u{00A0}password=s3cret"), "host=***");
}

#[test]
fn redact_connection_password_vector_09_percent_encoded_url_query_key() {
    assert_eq!(redact_connection_password("postgres://h/db?pass%77ord=s3cret"), "postgres://***");
}

#[test]
fn redact_connection_password_vector_10_equals_after_the_scheme_marker() {
    assert_eq!(redact_connection_password("a://b=c"), "a://***");
}

#[test]
fn redact_connection_password_vector_11_scheme_marker_after_the_equals() {
    assert_eq!(redact_connection_password("x=y://z"), "x=***");
}

#[test]
fn redact_connection_password_vector_12_name_with_dash_and_underscore_unchanged() {
    assert_eq!(redact_connection_password("name-with-dash_1"), "name-with-dash_1");
}

#[test]
fn redact_connection_password_vector_13_empty_value_masked() {
    assert_eq!(redact_connection_password("password="), "password=***");
}

#[test]
fn redact_connection_password_vector_14_sslpassword_key() {
    assert_eq!(redact_connection_password("host=h sslpassword=s3cret"), "host=***");
}

#[test]
fn redact_connection_password_vector_15_path_with_an_equals() {
    assert_eq!(redact_connection_password("/tmp/password=secret"), "/tmp/password=***");
}

#[test]
fn redact_connection_password_vector_16_non_ascii_key() {
    assert_eq!(redact_connection_password("pa\u{17f}\u{17f}word=x"), "pa\u{17f}\u{17f}word=***");
}

#[test]
fn redact_connection_password_vector_17_scheme_marker_inside_a_keyword_value() {
    assert_eq!(redact_connection_password("host=h password=ab://cd"), "host=***");
}

#[test]
fn redact_connection_password_vector_18_at_sign_in_a_url_query() {
    assert_eq!(redact_connection_password("postgres://h/db?password=s3cret@x"), "postgres://***");
}
