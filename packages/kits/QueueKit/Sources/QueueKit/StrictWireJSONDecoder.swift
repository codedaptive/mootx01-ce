// StrictWireJSONDecoder.swift
//
// The JSONDecoder behind WireFormat.decoder: the strict pre-scan, then the decode.

import Foundation

/// The JSONDecoder behind `WireFormat.decoder`: every `decode(_:from:)` runs
/// the strict pre-scan first, then a JSONDecoder of its own that carries the
/// scan's number forms in `userInfo` (a per-call decoder, because the shared
/// `WireFormat.decoder` is used from many tasks at once). Only `userInfo` is
/// carried to that decoder, and only `decode(_:from:)` is strict: the
/// `configuration:` variants and any decoding strategy set on the shared
/// instance are not, and no queue reader uses them.
final class StrictWireJSONDecoder: JSONDecoder, @unchecked Sendable {
    // @unchecked: no stored state of its own; JSONDecoder is Sendable.
    override func decode<T: Decodable>(_ type: T.Type, from data: Data) throws -> T {
        let forms = try WireJSONScan.scan(data)
        let decoder = JSONDecoder()
        decoder.userInfo = userInfo.merging([WireNumberForms.userInfoKey: forms]) { _, scan in scan }
        return try decoder.decode(type, from: data)
    }
}
