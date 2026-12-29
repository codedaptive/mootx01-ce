import Foundation
import SubstrateTypes

enum WholeNumberField {
    static func decode<K: CodingKey>(
        _ container: KeyedDecodingContainer<K>,
        forKey key: K,
        in range: ClosedRange<Int64>,
        from decoder: Decoder
    ) throws -> Int64 {
        let path = container.codingPath + [key]
        guard container.contains(key) else {
            throw DecodingError.keyNotFound(key, .init(
                codingPath: container.codingPath, debugDescription: "\(key.stringValue) is missing"))
        }
        guard let forms = decoder.userInfo[WireNumberForms.userInfoKey] as? WireNumberForms else {
            throw DecodingError.dataCorruptedError(
                forKey: key, in: container,
                debugDescription: "\(key.stringValue) is read through WireFormat.decoder")
        }
        guard let text = forms.numberText(at: path) else {
            throw DecodingError.typeMismatch(Int64.self, .init(
                codingPath: path, debugDescription: "\(key.stringValue) is not a number"))
        }
        do {
            let value = try JSONWholeNumber.decode(
                text.utf8, in: Int128(range.lowerBound)...Int128(range.upperBound))
            guard let narrowed = Int64(exactly: value) else { throw JSONWholeNumberError.outOfRange }
            return narrowed
        } catch {
            throw DecodingError.dataCorruptedError(
                forKey: key, in: container,
                debugDescription: "\(key.stringValue) is not a whole number in range: \(error)")
        }
    }
}
