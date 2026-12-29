func vendoredDefine(_ name: String, in source: String, file: String) throws -> String {
    let directive = Array("#define".utf8)
    for line in source.utf8.split(separator: UInt8(ascii: "\n")) where line.starts(with: directive) {
        let tokens = String(decoding: line, as: UTF8.self).split(whereSeparator: \.isWhitespace)
        guard tokens.count > 2, tokens[0] == "#define", tokens[1] == name else { continue }
        return tokens.dropFirst(2).joined(separator: " ")
    }
    throw VendoredEngineVersion.LoadError.missingDefine(name: name, file: file)
}
