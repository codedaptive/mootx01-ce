package struct PostgresSecretForms: Sendable, CustomStringConvertible, CustomDebugStringConvertible, CustomReflectable {
    private let forms: [[UInt8]]

    package init(connectionString: String?) {
        guard let connectionString, !connectionString.isEmpty else {
            forms = []
            return
        }
        var forms = Set<[UInt8]>()
        func add(_ spelling: String) {
            guard !spelling.isEmpty else { return }
            let once = redactionDebugInner(spelling)
            forms.insert(Array(spelling.utf8))
            forms.insert(Array(once.utf8))
            forms.insert(Array(redactionDebugInner(once).utf8))
        }
        add(connectionString)
        for password in redactionConnectionPasswords(connectionString) where !password.isEmpty {
            add(password)
            let decoded = redactionPercentDecode(password)
            add(percentEncoded(decoded ?? password))
            if let decoded { add(decoded) }
            if password.utf8.contains(37) { add(lowercasePercentHex(password)) }
        }
        self.forms = forms.sorted {
            $0.count == $1.count ? $0.lexicographicallyPrecedes($1) : $0.count > $1.count
        }
    }

    package func redact(_ text: String) -> String {
        guard !forms.isEmpty else { return text }
        var result = ""
        result.reserveCapacity(text.utf8.count)
        var index = text.startIndex
        while index < text.endIndex {
            if let match = forms.first(where: { text.utf8[index...].starts(with: $0) }) {
                result += "[REDACTED]"
                index = text.utf8.index(index, offsetBy: match.count)
            } else {
                result.unicodeScalars.append(text.unicodeScalars[index])
                text.unicodeScalars.formIndex(after: &index)
            }
        }
        return result
    }

    package var description: String { "PostgresSecretForms" }

    package var debugDescription: String { "PostgresSecretForms" }

    package var customMirror: Mirror { Mirror(self, children: [:], displayStyle: .struct) }
}

private func percentEncoded(_ text: String) -> String {
    let hex = Array("0123456789ABCDEF".utf8)
    var bytes: [UInt8] = []
    for byte in text.utf8 {
        switch byte {
        case 65...90, 97...122, 48...57, 45, 46, 95, 126: bytes.append(byte)
        default: bytes.append(contentsOf: [37, hex[Int(byte >> 4)], hex[Int(byte & 15)]])
        }
    }
    return String(decoding: bytes, as: UTF8.self)
}

private func lowercasePercentHex(_ text: String) -> String {
    let hex = Array("0123456789abcdef".utf8)
    var bytes = Array(text.utf8)
    var index = 0
    while index < bytes.count {
        if let byte = redactionEscapeAt(bytes, index) {
            bytes[index + 1] = hex[Int(byte >> 4)]
            bytes[index + 2] = hex[Int(byte & 15)]
            index += 3
        } else {
            index += 1
        }
    }
    return String(decoding: bytes, as: UTF8.self)
}
