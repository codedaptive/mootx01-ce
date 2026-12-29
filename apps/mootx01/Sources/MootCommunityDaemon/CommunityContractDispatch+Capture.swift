// CommunityContractDispatch+Capture.swift
// Capture-family routing and its fail-closed argument parser (CORE-04).

import AriaMCP
import Foundation
import ServingLib

extension CommunityContractDispatch {
    // MARK: - Capture routing

    /// Returns `failed{daemon-blocked}` when no capture coordinator is configured.
    private var captureUnavailable: JSONValue {
        CaptureOutcome.failed(reason: "daemon-blocked").toJSONValue()
    }

    func captureChoices() async -> JSONValue {
        guard let cap = capture else { return captureUnavailable }
        return await cap.captureChoices(now: Date())
    }

    func captureRecord(arguments: CaptureArguments) async -> JSONValue {
        guard let cap = capture else { return captureUnavailable }
        return await cap.capture(arguments: arguments, now: Date())
    }

    // MARK: - Capture argument parser

    /// CaptureArguments: fail-closed parser.
    ///
    /// Known fields: requestID, subject, content, destinationID, sensitivity,
    /// exportEligible, lanEligible. Unknown fields → invalidParams.
    ///
    /// All fields are required; missing or wrong-type fields → invalidParams.
    /// `sensitivity` must be one of the four contract values; unknown → invalidParams.
    /// `exportEligible` and `lanEligible` must be JSON booleans (not numbers or strings).
    func parseCaptureArguments(_ arguments: JSONValue) throws -> CaptureArguments {
        guard case .object(let fields) = arguments else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_capture: arguments must be an object")
        }
        // Fail-closed: reject any field not in the known set.
        let known: Set<String> = ["requestID", "subject", "content", "destinationID",
                                  "sensitivity", "exportEligible", "lanEligible"]
        for key in fields.keys where !known.contains(key) {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_capture: unknown argument field '\(key)'")
        }
        // requestID: UUID string.
        guard case .string(let requestIDRaw) = fields["requestID"],
              let requestID = UUID(uuidString: requestIDRaw) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_capture: 'requestID' must be a valid UUID string")
        }
        // subject: string (may be empty per contract — not a nonempty-string type).
        guard case .string(let subject) = fields["subject"] else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_capture: 'subject' must be a string")
        }
        // content: nonempty-string (validated at the coordinator, not here — we
        // let the coordinator produce the correct error code rather than mapping
        // parse errors onto capture-content-invalid).
        guard case .string(let content) = fields["content"] else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_capture: 'content' must be a string")
        }
        // destinationID: nonempty-string.
        guard case .string(let destinationID) = fields["destinationID"],
              !destinationID.isEmpty else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_capture: 'destinationID' must be a non-empty string")
        }
        // sensitivity: one of the four contract enum values.
        guard case .string(let sensitivityRaw) = fields["sensitivity"],
              let sensitivity = CaptureSensitivity(rawValue: sensitivityRaw) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_capture: 'sensitivity' must be one of: normal, elevated, restricted, secret")
        }
        // exportEligible: boolean (not number, not string).
        guard case .bool(let exportEligible) = fields["exportEligible"] else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_capture: 'exportEligible' must be a boolean")
        }
        // lanEligible: boolean (not number, not string).
        guard case .bool(let lanEligible) = fields["lanEligible"] else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams,
                               message: "moot_community_capture: 'lanEligible' must be a boolean")
        }
        return CaptureArguments(
            requestID: requestID,
            subject: subject,
            content: content,
            destinationID: destinationID,
            sensitivity: sensitivity,
            exportEligible: exportEligible,
            lanEligible: lanEligible
        )
    }
}
