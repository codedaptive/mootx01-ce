// PostgresJSONB.swift
//
// The `.json` bind: JSON text as a binary JSONB parameter.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

/// A `.json` bind (PERSISTENCEKIT_SPEC B-21): the JSON text sent as a
/// binary JSONB parameter, version byte 1 then the UTF-8 text, the JSONB
/// binary layout.
///
/// Why not bind the `String`: PostgresNIO types a `String` parameter TEXT in
/// the Parse message, and PostgreSQL has no assignment cast from text to
/// jsonb, so every JSON write into a JSONB column failed (42804). A JSONB
/// parameter assigns to JSONB directly and to TEXT through the I/O cast.
/// The server parses the text, so JSON that is not valid JSON is refused
/// there; text that is not UTF-8 is refused here, never replaced.
struct PostgresJSONB: PostgresNonThrowingEncodable {
    /// The bytes sent: version byte 1, then the UTF-8 JSON text.
    let wireBytes: Data

    /// Throws `backendError` when `json` is not UTF-8.
    init(_ json: Data) throws {
        guard String(data: json, encoding: .utf8) != nil else {
            throw StorageError.backendError(underlying: "json value is not UTF-8 text (\(json.count) bytes)")
        }
        var bytes = Data([1])
        bytes.append(json)
        self.wireBytes = bytes
    }

    static var psqlType: PostgresDataType { .jsonb }
    static var psqlFormat: PostgresFormat { .binary }

    func encode<JSONEncoder: PostgresJSONEncoder>(
        into byteBuffer: inout ByteBuffer,
        context: PostgresEncodingContext<JSONEncoder>
    ) {
        byteBuffer.writeBytes(wireBytes)
    }
}
