extension NuExtractQwenTokenizer {
    func decode(_ ids: [Int32]) -> String {
        var bytes: [UInt8] = []
        for id in ids {
            guard let token = idToToken[id] else { continue }
            if let added = specials.first(where: { $0.id == id }) {
                if added.special { continue }
                bytes.append(contentsOf: token.utf8)
            } else {
                for character in token {
                    if let byte = characterToByte[character] { bytes.append(byte) }
                }
            }
        }
        return String(decoding: bytes, as: UTF8.self)
    }

    func specialID(_ token: String) -> Int32? {
        specials.first(where: { $0.token == token })?.id
    }
}
