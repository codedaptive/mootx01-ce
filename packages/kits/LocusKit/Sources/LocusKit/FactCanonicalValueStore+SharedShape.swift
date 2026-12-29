import Foundation
import CryptoKit
import PersistenceKit
import SubstrateTypes

extension FactCanonicalValueStore {
    /// The longest number token the shared shape accepts, in bytes. Every
    /// writer emits at most about 25.
    static let maximumNumberBytes = 1024
    /// The largest magnitude a number may have.
    static let maximumNumberMagnitude = 1e308

    /// The keys whose value is an integer in some canonical payload object
    /// (`Int`). Their value must be a plain integer literal that fits in
    /// Int64: every writer writes one, and both decoders read it exactly,
    /// whereas a fraction or exponent form is read differently by Foundation
    /// and by serde.
    static let integerKeys: Set<String> = ["assertionKind", "payloadVersion", "payload_version", "bit", "start", "end",
                                           "startUtf8Byte", "endUtf8Byte"]

    /// Whether JSON bytes fall inside the shape both ports decode identically.
    /// It accepts exactly RFC 8259 JSON (Foundation's decoder accepts more:
    /// trailing commas, and any text in a value it never reads), plus:
    /// - the bytes are valid UTF-8 and the top-level value is an object;
    /// - whitespace is space, tab, LF or CR only;
    /// - no `\u` escape is a lone surrogate (each decoder refuses one where it
    ///   reads it; refusing everywhere keeps them equal);
    /// - object keys, after unescaping, are ASCII and appear once per object
    ///   (Swift `String` equality is Unicode equivalence and Foundation looks
    ///   keys up by it; with ASCII keys both ports agree, and template field
    ///   names are ASCII by the template library's rule);
    /// - nesting is no deeper than `maximumPayloadNesting`;
    /// - an `integerKeys` value that is a number is a plain integer literal
    ///   that fits in Int64;
    /// - every number token is at most `maximumNumberBytes` long, has a
    ///   magnitude of at most `maximumNumberMagnitude`, does not round to zero
    ///   from a non-zero literal, and is not a zero written with an exponent or
    ///   a minus sign (the two decoders treat each of those differently).
    static func hasSharedShape(_ bytes: Data) -> Bool {
        guard String(data: bytes, encoding: .utf8) != nil else { return false }
        var recogniser = SharedShapeRecogniser(bytes: [UInt8](bytes))
        recogniser.whitespace()
        guard recogniser.peek == UInt8(ascii: "{"), recogniser.value(depth: 1, key: nil) else { return false }
        recogniser.whitespace()
        return recogniser.index == recogniser.bytes.count
    }
}
