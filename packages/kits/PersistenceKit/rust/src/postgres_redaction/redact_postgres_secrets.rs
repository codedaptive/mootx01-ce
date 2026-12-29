use super::PostgresSecretForms;

pub fn redact_postgres_secrets(text: &str, connection_string: &str) -> String {
    PostgresSecretForms::new(connection_string).redact(text)
}
