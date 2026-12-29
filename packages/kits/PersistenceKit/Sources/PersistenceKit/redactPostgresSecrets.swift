public func redactPostgresSecrets(_ text: String, connectionString: String?) -> String {
    PostgresSecretForms(connectionString: connectionString).redact(text)
}
