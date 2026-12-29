// ShapeValidator+Scalars.swift
//
// ShapeValidator's checks for the string, boolean and integer primitives,
// and the type names its mismatch errors report.

import Foundation
import CoreFoundation

extension ShapeValidator {

    // MARK: - Primitives

    func validateString(_ value: Any, path: String, allowEmpty: Bool) throws {
        guard let str = value as? String else {
            throw ShapeValidationError.typeMismatch(
                path: path, expected: "string", found: typeName(value)
            )
        }
        if !allowEmpty && str.isEmpty {
            throw ShapeValidationError.invalidPrimitive(path: path, detail: "expected non-empty string")
        }
    }

    func validateBoolean(_ value: Any, path: String) throws {
        // Use CFGetTypeID to avoid false-negative on NSNumber(value: 0) which
        // satisfies `is Bool` even though it is an integer.
        guard let ns = value as? NSNumber,
              CFGetTypeID(ns as CFTypeRef) == CFBooleanGetTypeID() else {
            throw ShapeValidationError.typeMismatch(
                path: path, expected: "boolean", found: typeName(value)
            )
        }
    }

    func validateInteger(_ value: Any, path: String, nonNegative: Bool) throws {
        // `value is Bool` is unreliable for NSNumber values from JSONSerialization:
        // on Darwin, `__NSCFNumber(0)` satisfies `is Bool` even though it is an
        // integer.  Use CFGetTypeID to correctly distinguish __NSCFBoolean from
        // __NSCFNumber (the only reliable Foundation distinction for JSON-decoded
        // values on this platform).
        if let ns = value as? NSNumber, CFGetTypeID(ns as CFTypeRef) == CFBooleanGetTypeID() {
            throw ShapeValidationError.typeMismatch(
                path: path, expected: "integer", found: "boolean"
            )
        }
        guard let n = value as? Int else {
            throw ShapeValidationError.typeMismatch(
                path: path, expected: "integer", found: typeName(value)
            )
        }
        if nonNegative && n < 0 {
            throw ShapeValidationError.invalidPrimitive(path: path, detail: "expected non-negative integer")
        }
    }

    // MARK: - Helpers

    func typeName(_ value: Any) -> String {
        // CFGetTypeID distinguishes JSON booleans from numbers; `is Bool` is unreliable here.
        if let ns = value as? NSNumber {
            return CFGetTypeID(ns as CFTypeRef) == CFBooleanGetTypeID() ? "boolean" : "integer"
        }
        switch value {
        case is Double: return "number"
        case is String: return "string"
        case is [Any]:  return "array"
        case is [String: Any]: return "object"
        default: return "\(type(of: value))"
        }
    }
}
