func postgresConfigurationHost(_ connectionString: String) -> String {
    guard let scheme = ["postgres://", "postgresql://"].first(where: { connectionString.utf8.starts(with: $0.utf8) })
    else { return "[REDACTED]" }
    let rest = connectionString.unicodeScalars.dropFirst(scheme.utf8.count)
    let authority = rest.prefix(while: { $0 != "/" && $0 != "?" })
    let hostPort = authority.lastIndex(of: "@").map { authority[authority.index(after: $0)...] } ?? authority
    let host = hostPort.first == "["
        ? hostPort.firstIndex(of: "]").map { hostPort[...$0] } ?? hostPort
        : hostPort.prefix(while: { $0 != ":" })
    let name = host.isEmpty ? "localhost" : String(host)
    return PostgresSecretForms(connectionString: connectionString).redact(name) == name ? name : "[REDACTED]"
}
