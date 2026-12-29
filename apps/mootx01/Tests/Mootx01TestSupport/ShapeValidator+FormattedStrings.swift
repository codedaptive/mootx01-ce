// ShapeValidator+FormattedStrings.swift
//
// ShapeValidator's checks for the string primitives with a format: uuid,
// date-time, url, base64, reason-code, contract-id, contract-version,
// sha256-algorithm and sha256.

import Foundation
import CoreFoundation

extension ShapeValidator {

    func validateUUID(_ value: Any, path: String) throws {
        guard let str = value as? String, let parsed = UUID(uuidString: str) else {
            throw ShapeValidationError.invalidPrimitive(path: path, detail: "expected canonical UUID string")
        }
        // Canonical form: lowercase with hyphens
        guard str == parsed.uuidString.lowercased() else {
            throw ShapeValidationError.invalidPrimitive(path: path, detail: "UUID must be in canonical lowercase form")
        }
    }

    func validateDateTime(_ value: Any, path: String) throws {
        guard let str = value as? String, str.hasSuffix("Z") else {
            throw ShapeValidationError.invalidPrimitive(
                path: path, detail: "expected UTC RFC 3339 date-time ending in Z"
            )
        }
        let iso = str.dropLast() + "+00:00"
        // Try without fractional seconds first, then with — the daemon may emit
        // sub-second precision (e.g. "2026-08-25T00:25:26.104Z") which is valid
        // per RFC 3339 but requires .withFractionalSeconds in the formatter.
        let formatterNoFrac = ISO8601DateFormatter()
        formatterNoFrac.formatOptions = [.withInternetDateTime]
        let formatterFrac = ISO8601DateFormatter()
        formatterFrac.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        guard formatterNoFrac.date(from: String(iso)) != nil
            || formatterFrac.date(from: String(iso)) != nil
        else {
            throw ShapeValidationError.invalidPrimitive(path: path, detail: "invalid date-time '\(str)'")
        }
    }

    func validateURL(_ value: Any, path: String) throws {
        guard let str = value as? String, let url = URL(string: str) else {
            throw ShapeValidationError.invalidPrimitive(path: path, detail: "expected URL string")
        }
        guard url.scheme != nil else {
            throw ShapeValidationError.invalidPrimitive(path: path, detail: "URL must have a scheme")
        }
    }

    func validateBase64(_ value: Any, path: String) throws {
        guard let str = value as? String, !str.isEmpty else {
            throw ShapeValidationError.invalidPrimitive(
                path: path, detail: "expected non-empty base64 string"
            )
        }
        // Standard base64 (NOT url-safe) with optional padding
        let padded = str + String(repeating: "=", count: (4 - str.count % 4) % 4)
        guard Data(base64Encoded: padded) != nil else {
            throw ShapeValidationError.invalidPrimitive(path: path, detail: "invalid base64 string")
        }
    }

    func validateReasonCode(_ value: Any, path: String) throws {
        guard let str = value as? String else {
            throw ShapeValidationError.typeMismatch(
                path: path, expected: "reason-code string", found: typeName(value)
            )
        }
        guard reasonCodes.contains(str) else {
            throw ShapeValidationError.invalidPrimitive(
                path: path, detail: "unbounded reason code '\(str)'"
            )
        }
    }

    func validateContractID(_ value: Any, path: String) throws {
        guard let str = value as? String, str == contractID else {
            throw ShapeValidationError.invalidPrimitive(
                path: path,
                detail: "expected contractID '\(contractID)', got '\(value)'"
            )
        }
    }

    func validateContractVersion(_ value: Any, path: String) throws {
        guard let str = value as? String, str == contractVersion else {
            throw ShapeValidationError.invalidPrimitive(
                path: path,
                detail: "expected contractVersion '\(contractVersion)', got '\(value)'"
            )
        }
    }

    func validateSHA256Algorithm(_ value: Any, path: String) throws {
        guard let str = value as? String, str == "sha256" else {
            throw ShapeValidationError.invalidPrimitive(path: path, detail: "expected 'sha256'")
        }
    }

    func validateSHA256(_ value: Any, path: String) throws {
        guard let str = value as? String,
              str.count == 64,
              str.allSatisfy({ $0.isHexDigit && $0.isLowercase || $0.isNumber }) else {
            throw ShapeValidationError.invalidPrimitive(
                path: path, detail: "expected lowercase 64-char SHA-256 hex digest"
            )
        }
    }
}
