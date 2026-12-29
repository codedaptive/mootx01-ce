// ShapeValidator+Composite.swift
//
// ShapeValidator's checks for named contract types: enums, records and
// unions (tagged discriminator, where the discriminator selects additional
// fields). Unknown fields are rejected (strict shape parsing).

import Foundation
import CoreFoundation

extension ShapeValidator {

    // MARK: - Named types

    func validateEnum(_ value: Any, definition: [String: Any], path: String) throws {
        guard let str = value as? String else {
            throw ShapeValidationError.typeMismatch(
                path: path, expected: "enum-string", found: typeName(value)
            )
        }
        let allowed = definition["values"] as? [String] ?? []
        guard allowed.contains(str) else {
            throw ShapeValidationError.invalidEnumValue(path: path, value: str, allowed: allowed)
        }
    }

    func validateRecord(_ value: Any, definition: [String: Any], path: String) throws {
        guard let obj = value as? [String: Any] else {
            throw ShapeValidationError.typeMismatch(
                path: path, expected: "object", found: typeName(value)
            )
        }
        let rawFields = definition["fields"] as? [String: String] ?? [:]
        try validateFields(obj, rawFields: rawFields, path: path)
    }

    func validateUnion(_ value: Any, definition: [String: Any], path: String) throws {
        guard let obj = value as? [String: Any] else {
            throw ShapeValidationError.typeMismatch(
                path: path, expected: "union-object", found: typeName(value)
            )
        }
        let discriminator = definition["discriminator"] as? String ?? "state"
        let tag = obj[discriminator] as? String
        let variants = definition["variants"] as? [String: [String: String]] ?? [:]
        guard let variantFields = variants[tag ?? ""] else {
            throw ShapeValidationError.unknownDiscriminator(path: path, tag: tag)
        }
        // Common fields apply to all variants
        var allRawFields: [String: String] = definition["commonFields"] as? [String: String] ?? [:]
        // The discriminator itself is always a string field
        allRawFields[discriminator] = "string"
        for (k, v) in variantFields { allRawFields[k] = v }
        try validateFields(obj, rawFields: allRawFields, path: path)
    }

    func validateFields(_ obj: [String: Any], rawFields: [String: String], path: String) throws {
        // Parse field names (optional fields end with "?")
        var required = Set<String>()
        var allowed  = Set<String>()
        var shapes   = [String: String]()
        for (rawName, shape) in rawFields {
            let isOptional = rawName.hasSuffix("?")
            let name = isOptional ? String(rawName.dropLast()) : rawName
            allowed.insert(name)
            shapes[name] = shape
            if !isOptional { required.insert(name) }
        }
        let presentKeys = Set(obj.keys)
        let missing  = required.subtracting(presentKeys)
        let unknown  = presentKeys.subtracting(allowed)
        if !missing.isEmpty {
            throw ShapeValidationError.missingFields(path: path, fields: missing.sorted())
        }
        if !unknown.isEmpty {
            throw ShapeValidationError.unknownFields(path: path, fields: unknown.sorted())
        }
        for (name, value) in obj {
            if let shape = shapes[name] {
                try validate(value, shape: shape, path: "\(path).\(name)")
            }
        }
    }
}
