use super::redact_estate_secret::redact_estate_secret;

#[test]
fn redacts_estate_connection_and_password_only_with_a_secret() {
    let secret = Some("postgres://u:s3cret@h/db");
    for (detail, connection, expected) in [
        (
            "connection to postgres://u:s3cret@h/db refused",
            secret,
            Some("connection to [REDACTED] refused"),
        ),
        ("password authentication failed: s3cret", secret, None),
        (
            "password authentication failed: s3cret",
            None,
            Some("password authentication failed: s3cret"),
        ),
    ] {
        let output = redact_estate_secret(detail, connection);
        if connection.is_some() {
            assert!(!output.contains("s3cret"), "{detail}");
            assert!(output.contains("[REDACTED]"), "{detail}");
        }
        if let Some(expected) = expected {
            assert_eq!(output, expected, "{detail}");
        }
    }
}
