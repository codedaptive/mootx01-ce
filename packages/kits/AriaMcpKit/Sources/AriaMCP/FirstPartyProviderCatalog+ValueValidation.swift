// FirstPartyProviderCatalog+ValueValidation.swift
import AriaMCPWire
import Foundation
import ServingLib

extension FirstPartyProviderCatalog {
    static func validate(value: JSONValue, property: [String: JSONValue], key: String) throws {
        // Same shape as `AriaV2InvalidArgument.invalidScalar`: path is the key, and the
        // message and correction name the expected type.
        switch property["type"]?.stringValue {
        case "string":
            guard value.stringValue != nil else {
                throw AriaV2InvalidArgument(
                    path: key,
                    message: "Argument '\(key)' must be a string.",
                    correction: "Provide \(key) as a string."
                ).jsonRPCError
            }
        case "integer":
            guard value.integerValue != nil else {
                throw AriaV2InvalidArgument(
                    path: key,
                    message: "Argument '\(key)' must be an integer.",
                    correction: "Provide \(key) as an integer."
                ).jsonRPCError
            }
        case "boolean":
            guard value.boolValue != nil else {
                throw AriaV2InvalidArgument(
                    path: key,
                    message: "Argument '\(key)' must be a boolean.",
                    correction: "Provide \(key) as a boolean."
                ).jsonRPCError
            }
        default: break
        }
        if let enumValues = property["enum"]?.arrayValue, !enumValues.contains(value) {
            let allowedStrings = enumValues.compactMap { $0.stringValue }
            throw AriaV2InvalidArgument(
                path: key,
                message: "Argument '\(key)' is not one of the declared values.",
                allowed: allowedStrings.isEmpty ? nil : allowedStrings
            ).jsonRPCError
        }
        // For const, minimum, minLength, maxLength, and uuid format there is no enumerated
        // allowed list — the schema constraint IS the constraint, so correction states it.
        if let constant = property["const"], value != constant {
            throw AriaV2InvalidArgument(
                path: key,
                message: "Argument '\(key)' must equal its declared constant.",
                correction: "Provide '\(key)' equal to its declared constant value."
            ).jsonRPCError
        }
        if let minimum = property["minimum"]?.integerValue,
           let integer = value.integerValue, integer < minimum {
            throw AriaV2InvalidArgument(
                path: key,
                message: "Argument '\(key)' is below its declared minimum.",
                correction: "Argument '\(key)' must be at least \(minimum)."
            ).jsonRPCError
        }
        if let minimum = property["minLength"]?.integerValue,
           let string = value.stringValue, string.count < minimum {
            throw AriaV2InvalidArgument(
                path: key,
                message: "Argument '\(key)' is shorter than its declared minimum.",
                correction: "Argument '\(key)' must be at least \(minimum) character\(minimum == 1 ? "" : "s")."
            ).jsonRPCError
        }
        if let maximum = property["maxLength"]?.integerValue,
           let string = value.stringValue, string.count > maximum {
            throw AriaV2InvalidArgument(
                path: key,
                message: "Argument '\(key)' is longer than its declared maximum.",
                correction: "Argument '\(key)' must be at most \(maximum) character\(maximum == 1 ? "" : "s")."
            ).jsonRPCError
        }
        if property["format"]?.stringValue == "uuid", let string = value.stringValue,
           !AriaV2ArgumentDecoder.hasUUIDShape(string) || UUID(uuidString: string) == nil {
            // Same shape check and correction wording as `AriaV2ArgumentDecoder.decodeUUID`; matches
            // Rust's catalog check (rust/src/first_party_provider/validation/value.rs), which uses `decode_uuid`.
            throw AriaV2InvalidArgument(
                path: key,
                message: "Argument '\(key)' must be a UUID string.",
                correction: "Provide a valid UUID; accepted input casing is normalized on output."
            ).jsonRPCError
        }
    }
}
