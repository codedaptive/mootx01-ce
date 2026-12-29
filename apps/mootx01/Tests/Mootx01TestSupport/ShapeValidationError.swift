// ShapeValidationError.swift
//
// The errors ShapeValidator and semanticChecks throw for contract.json.

import Foundation
import CoreFoundation

// MARK: - ShapeValidationError

enum ShapeValidationError: Error, CustomStringConvertible {
    case typeMismatch(path: String, expected: String, found: String)
    case missingFields(path: String, fields: [String])
    case unknownFields(path: String, fields: [String])
    case invalidEnumValue(path: String, value: String, allowed: [String])
    case unknownDiscriminator(path: String, tag: String?)
    case unknownShape(path: String, shape: String)
    case invalidPrimitive(path: String, detail: String)

    var description: String {
        switch self {
        case .typeMismatch(let p, let e, let f):
            return "\(p): expected \(e), found \(f)"
        case .missingFields(let p, let fs):
            return "\(p): missing fields \(fs)"
        case .unknownFields(let p, let fs):
            return "\(p): unknown fields \(fs)"
        case .invalidEnumValue(let p, let v, let a):
            return "\(p): '\(v)' not in \(a)"
        case .unknownDiscriminator(let p, let t):
            return "\(p): unknown discriminator \(t ?? "nil")"
        case .unknownShape(let p, let s):
            return "\(p): unknown shape '\(s)'"
        case .invalidPrimitive(let p, let d):
            return "\(p): \(d)"
        }
    }
}
