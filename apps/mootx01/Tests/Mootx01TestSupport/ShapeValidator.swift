// ShapeValidator.swift
//
// ShapeValidator for contract.json: this file holds the shape dispatch and the
// array check; the primitive and named-type checks are in ShapeValidator+*.swift,
// the cross-field invariants in semanticChecks.swift.
//
// Validates that a JSON value conforms to the type definition from contract.json.
// Types are: primitive scalars (string, nonempty-string, boolean, integer,
// nonnegative-integer, uuid, date-time, url, base64, reason-code, contract-id,
// contract-version, sha256-algorithm, sha256), records (object with named
// fields, some optional), enums (string, one of a fixed set), and unions
// (tagged discriminator, where the discriminator selects additional fields).
//
// Array types are spelled "T[]" for an array of elements each of type T.
//
// Unknown fields are rejected (strict shape parsing) — an unknown field in
// the daemon's response indicates a contract violation.
//
// This validator does NOT check exact instance values such as UUIDs or
// timestamps — those are generated fresh by the daemon and cannot be compared
// against the fixture's example result. It checks structure only.

import Foundation
import CoreFoundation

// MARK: - ShapeValidator

/// Validates JSON values against contract type definitions.
///
/// Constructed from the parsed `contract.json` object and the fixture-bundle
/// digest (for `@fixture-bundle.sha256` placeholder resolution).
public struct ShapeValidator {

    /// The `types` dictionary from contract.json.
    let types: [String: Any]

    /// The `reasonCodes` array from contract.json (a Set for O(1) lookup).
    let reasonCodes: Set<String>

    /// The `contractID` from contract.json.
    let contractID: String

    /// The `contractVersion` from contract.json.
    let contractVersion: String

    /// The computed fixture-bundle SHA-256 digest.
    let digest: String

    public init(contract: [String: Any], digest: String) {
        self.types = contract["types"] as? [String: Any] ?? [:]
        self.contractID = contract["contractID"] as? String ?? ""
        self.contractVersion = contract["contractVersion"] as? String ?? ""
        self.digest = digest
        let codes = contract["reasonCodes"] as? [String] ?? []
        self.reasonCodes = Set(codes)
    }

    // MARK: - Entry point

    /// Validate `value` against type `shape` at `path`.
    ///
    /// - Throws: `ShapeValidationError` if validation fails.
    public func validate(_ value: Any, shape: String, path: String) throws {
        // Array type: shape ends with "[]"
        if shape.hasSuffix("[]") {
            let elementShape = String(shape.dropLast(2))
            guard let array = value as? [Any] else {
                throw ShapeValidationError.typeMismatch(
                    path: path, expected: "array", found: typeName(value)
                )
            }
            for (index, item) in array.enumerated() {
                try validate(item, shape: elementShape, path: "\(path)[\(index)]")
            }
            return
        }

        // Primitive shapes
        let primitiveKey = shape.replacingOccurrences(of: "-", with: "_")
        switch primitiveKey {
        case "string":           try validateString(value, path: path, allowEmpty: true)
        case "nonempty_string":  try validateString(value, path: path, allowEmpty: false)
        case "boolean":          try validateBoolean(value, path: path)
        case "integer":          try validateInteger(value, path: path, nonNegative: false)
        case "nonnegative_integer": try validateInteger(value, path: path, nonNegative: true)
        case "uuid":             try validateUUID(value, path: path)
        case "date_time":        try validateDateTime(value, path: path)
        case "url":              try validateURL(value, path: path)
        case "base64":           try validateBase64(value, path: path)
        case "reason_code":      try validateReasonCode(value, path: path)
        case "contract_id":      try validateContractID(value, path: path)
        case "contract_version": try validateContractVersion(value, path: path)
        case "sha256_algorithm": try validateSHA256Algorithm(value, path: path)
        case "sha256":           try validateSHA256(value, path: path)
        default:
            // Named type from contract.json
            guard let definition = types[shape] as? [String: Any] else {
                throw ShapeValidationError.unknownShape(path: path, shape: shape)
            }
            let kind = definition["kind"] as? String ?? ""
            switch kind {
            case "enum":
                try validateEnum(value, definition: definition, path: path)
            case "record":
                try validateRecord(value, definition: definition, path: path)
            case "union":
                try validateUnion(value, definition: definition, path: path)
            default:
                throw ShapeValidationError.unknownShape(path: path, shape: "kind=\(kind)")
            }
        }
    }
}
