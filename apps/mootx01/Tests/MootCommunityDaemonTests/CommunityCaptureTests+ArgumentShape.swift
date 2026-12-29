// CommunityCaptureTests+ArgumentShape.swift
//
// Capture endpoint tests: fail-closed argument validation and response shapes against contract.json.
//
// Tests the two capture tools registered through CommunityContractDispatch
// against a real on-disk estate in a per-test temp directory; the shared setup is
// in CommunityCaptureTestsSupport.swift.

import Testing
import AriaMCP
import ServingLib

// MARK: - fail-closed argument validation

@Test("A4-C13: unknown argument fields → invalidParams (fail-closed)")
func captureUnknownFieldsFail() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)

    let args = JSONValue.object([
        "requestID": .string("30000000-0000-0000-0000-000000000070"),
        "subject": .string("Test"),
        "content": .string("Test content."),
        "destinationID": .string("personal/capture"),
        "sensitivity": .string("normal"),
        "exportEligible": .bool(false),
        "lanEligible": .bool(false),
        "unknownField": .string("should fail closed"),  // extra field
    ])
    let (_, error) = await callToolForError(dispatcher, name: "moot_community_capture", arguments: args)
    #expect(error != nil, "unknown field should produce an error")
    if let err = error {
        #expect(err.code == JSONRPCErrorCode.invalidParams,
                "expected invalidParams, got code \(err.code)")
    }
}

@Test("A4-C14: missing required field (content) → invalidParams")
func captureMissingRequiredField() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)

    // Missing 'content'.
    let args = JSONValue.object([
        "requestID": .string("30000000-0000-0000-0000-000000000080"),
        "subject": .string("No content"),
        // "content" deliberately omitted
        "destinationID": .string("personal/capture"),
        "sensitivity": .string("normal"),
        "exportEligible": .bool(false),
        "lanEligible": .bool(false),
    ])
    let (_, error) = await callToolForError(dispatcher, name: "moot_community_capture", arguments: args)
    #expect(error != nil, "missing content should produce an error")
    if let err = error {
        #expect(err.code == JSONRPCErrorCode.invalidParams)
    }
}

// MARK: - shape validation against contract.json

@Test("A4-C15: CaptureChoices response shape matches contract.json CaptureChoices type")
func captureChoicesShapeMatchesContract() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let sc = await callTool(dispatcher, name: "moot_community_capture_choices")
    let sc_ = try #require(sc)

    // Required top-level fields per contract.json CaptureChoices.
    #expect(sc_["destinations"] != nil, "CaptureChoices must have destinations")
    #expect(sc_["sensitivities"] != nil, "CaptureChoices must have sensitivities")
    #expect(sc_["defaultPolicy"] != nil, "CaptureChoices must have defaultPolicy")

    // CaptureDefaultPolicy shape.
    if case .object(let policy) = sc_["defaultPolicy"] {
        #expect(policy["destinationID"] != nil)
        #expect(policy["sensitivity"] != nil)
        #expect(policy["exportEligible"] != nil)
        #expect(policy["lanEligible"] != nil)
    } else {
        Issue.record("defaultPolicy not an object")
    }

    // CaptureDestination shape (check first destination if any).
    if case .array(let dests) = sc_["destinations"], !dests.isEmpty {
        if case .object(let dest) = dests[0] {
            #expect(dest["id"] != nil)
            #expect(dest["title"] != nil)
            #expect(dest["detail"] != nil)
        }
    }
}

@Test("A4-C15b: CaptureOutcome.applied shape matches contract.json")
func captureOutcomeAppliedShapeMatchesContract() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)

    let args = JSONValue.object([
        "requestID": .string("30000000-0000-0000-0000-000000000090"),
        "subject": .string("Shape check"),
        "content": .string("Shape validation content."),
        "destinationID": .string("work/inbox"),
        "sensitivity": .string("normal"),
        "exportEligible": .bool(false),
        "lanEligible": .bool(false),
    ])
    let sc = await callTool(dispatcher, name: "moot_community_capture", arguments: args)
    let sc_ = try #require(sc)

    // CaptureOutcome applied shape.
    #expect(sc_["outcome"] != nil, "outcome must be present")
    if case .string(let o) = sc_["outcome"] { #expect(o == "applied") }
    #expect(sc_["recordID"] != nil, "applied: recordID must be present")
    #expect(sc_["effectivePolicy"] != nil, "applied: effectivePolicy must be present")

    // CapturePolicy shape.
    if case .object(let policy) = sc_["effectivePolicy"] {
        #expect(policy["destination"] != nil)
        #expect(policy["sensitivity"] != nil)
        #expect(policy["exportEligible"] != nil)
        #expect(policy["lanEligible"] != nil)
        // CaptureDestination inside CapturePolicy.
        if case .object(let dest) = policy["destination"] {
            #expect(dest["id"] != nil)
            #expect(dest["title"] != nil)
            #expect(dest["detail"] != nil)
        }
    } else {
        Issue.record("effectivePolicy not an object")
    }
}
