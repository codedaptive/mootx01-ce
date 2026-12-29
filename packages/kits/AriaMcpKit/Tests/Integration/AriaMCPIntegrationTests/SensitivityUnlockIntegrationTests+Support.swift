// SensitivityUnlockIntegrationTests+Support.swift: estate, seeding, reply-reading and calendar helpers the sensitivity
// unlock tests share.

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP
@testable import GeniusLocusKit

// Pin fixture filing independently of wall-clock dispatch and trace reads.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

extension SensitivityUnlockIntegrationTests {

    func openEstate(
        in kit: GeniusLocusKit,
        owner: OwnerCredentials
    ) async throws -> EstateHandle {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        return try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: fixtureCaptureInstant)
    }

    @discardableResult
    func seed(
        _ content: String,
        room: String = "unlock-tests",
        wing: String? = nil,
        sensitivity: AdjectiveSensitivity,
        in handle: EstateHandle,
        kit: GeniusLocusKit
    ) async throws -> Drawer {
        let frame = CaptureFrame(
            content: content, channel: .typed, room: room,
            latticeAnchor: .udc("004"), addedBy: "aria-mcp-tests",
            embeddingModelID: "test-model-v1", sensitivity: sensitivity,
            wing: wing,
            subject: String(content.prefix(120))
        )
        return try await kit.capture(handle, frame, now: fixtureCaptureInstant)
    }

    func text(of result: JSONValue) -> String {
        guard case let .object(obj) = result,
              case let .array(content)? = obj["content"],
              case let .object(first)? = content.first,
              case let .string(s)? = first["text"]
        else { return "" }
        // v2 compact text is "found N candidate memories"; include subjects and
        // excerpts from structuredContent.data.results so existing assertions work.
        var parts = [s]
        if case let .object(structured)? = obj["structuredContent"],
           case let .object(data)? = structured["data"],
           case let .array(results)? = data["results"] {
            for row in results {
                if case let .object(r) = row {
                    if case let .string(subject)? = r["subject"] { parts.append(subject) }
                    if case let .string(excerpt)? = r["excerpt"] { parts.append(excerpt) }
                }
            }
        }
        return parts.joined(separator: "\n")
    }

    func isError(_ result: JSONValue) -> Bool {
        if case let .object(obj) = result, case let .bool(b)? = obj["isError"] { return b }
        return false
    }

    var utcCalendar: Calendar {
        var cal = Calendar(identifier: .gregorian)
        cal.timeZone = TimeZone(identifier: "UTC")!
        return cal
    }
}
