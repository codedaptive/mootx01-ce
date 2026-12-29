import SubstrateTypes

enum DescriptorWholeNumber {
    static func read(_ text: some Collection<UInt8>) throws(JSONWholeNumberError) -> Int64 {
        guard let value = Int64(exactly: try JSONWholeNumber.decode(
            text, in: -9_007_199_254_740_992...9_007_199_254_740_992)) else { throw .outOfRange }
        return value
    }

    static func decode<Key: CodingKey>(
        from container: KeyedDecodingContainer<Key>, forKey key: Key
    ) throws -> Int64 {
        let value = try container.decode(Int64.self, forKey: key)
        do {
            return try read(String(value).utf8)
        } catch {
            throw DecodingError.dataCorruptedError(
                forKey: key, in: container, debugDescription: "\(key.stringValue) refused: \(error)")
        }
    }
}
