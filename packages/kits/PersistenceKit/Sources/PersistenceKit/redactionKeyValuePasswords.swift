func redactionKeyValuePasswords(_ connection: String) -> [String] {
    var rest = connection.unicodeScalars[...]
    var passwords: [String] = []

    func skipWhitespace() {
        rest = rest.drop(while: { $0.properties.isWhitespace })
    }

    func readValue() -> (written: String, resolved: String) {
        let quoted = rest.first == "'"
        if quoted { rest.removeFirst() }
        let start = rest.startIndex
        var resolved = ""
        while let scalar = rest.first {
            if quoted ? scalar == "'" : scalar.properties.isWhitespace { break }
            rest.removeFirst()
            if scalar == "\\" {
                if let escaped = rest.popFirst() { resolved.unicodeScalars.append(escaped) }
            } else {
                resolved.unicodeScalars.append(scalar)
            }
        }
        let written = String(connection.unicodeScalars[start..<rest.startIndex])
        if quoted && !rest.isEmpty { rest.removeFirst() }
        return (written, resolved)
    }

    skipWhitespace()
    while !rest.isEmpty {
        defer { skipWhitespace() }
        let key = rest.prefix(while: { !$0.properties.isWhitespace && $0 != "=" })
        rest = rest[key.endIndex...]
        skipWhitespace()
        guard rest.first == "=" else { continue }
        rest.removeFirst()
        guard !key.isEmpty else { continue }
        skipWhitespace()
        let value = readValue()
        guard key.elementsEqual("password".unicodeScalars) else { continue }
        if !value.resolved.utf8.elementsEqual(value.written.utf8) { passwords.append(value.resolved) }
        passwords.append(value.written)
    }
    return passwords
}
