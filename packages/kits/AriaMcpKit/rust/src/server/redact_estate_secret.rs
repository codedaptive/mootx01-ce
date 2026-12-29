use persistence_kit::redact_postgres_secrets;

pub(crate) fn redact_estate_secret(detail: &str, secret: Option<&str>) -> String {
    match secret {
        Some(connection_string) => redact_postgres_secrets(detail, connection_string),
        None => detail.to_owned(),
    }
}
