func redactionConnectionPasswords(_ connection: String) -> [String] {
    guard let scheme = ["postgres://", "postgresql://"].first(where: { connection.utf8.starts(with: $0.utf8) }) else {
        return redactionKeyValuePasswords(connection)
    }
    let rest = connection.unicodeScalars.dropFirst(scheme.utf8.count)
    let authority = rest.prefix(while: { $0 != "/" && $0 != "?" })
    var passwords: [String] = []
    for end in [rest.firstIndex(of: "@"), authority.lastIndex(of: "@")].compactMap({ $0 }) {
        if let colon = rest[..<end].firstIndex(of: ":") {
            passwords.append(String(rest[rest.index(after: colon)..<end]))
        }
    }
    guard let query = rest.firstIndex(of: "?") else { return passwords }
    for pair in rest[rest.index(after: query)...].split(separator: "&") {
        guard let equals = pair.firstIndex(of: "=") else { continue }
        let key = String(pair[..<equals])
        if (redactionPercentDecode(key) ?? key).utf8.elementsEqual("password".utf8) {
            passwords.append(String(pair[pair.index(after: equals)...]))
        }
    }
    return passwords
}
