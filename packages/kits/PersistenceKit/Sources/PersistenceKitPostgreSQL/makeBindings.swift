// makeBindings.swift
//
// TypedValue to PostgresBindings.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

/// Build PostgresBindings from TypedValues. Throws when a value cannot be
/// bound as written: a `.json` value that is not UTF-8 raises `backendError`
/// rather than binding a substitute (PERSISTENCEKIT_SPEC B-21).
func makeBindings(_ values: [TypedValue]) throws -> PostgresBindings {
    var bindings = PostgresBindings(capacity: values.count)
    for v in values {
        switch v {
        case .null:
            bindings.appendNull()
        case .bool(let b):
            bindings.append(b)
        case .int(let i), .bitmap(let i):
            bindings.append(i)
        case .float(let f):
            bindings.append(f)
        case .text(let s):
            bindings.append(s)
        case .blob(let d):
            try bindings.append(d, context: .default)
        case .uuid(let u):
            bindings.append(u)
        case .timestamp(let date):
            bindings.append(PostgresTimestampMillis(date))
        case .json(let data):
            bindings.append(try PostgresJSONB(data))
        case .hlc(let hlc):
            bindings.append(Int64(bitPattern: hlc.packed))
        case .fingerprint(let fp):
            try bindings.append(postgresFingerprintBytes(fp), context: .default)
        case .array(let arr):
            bindings.append(postgresArrayJSONText(arr))
        }
    }
    return bindings
}
