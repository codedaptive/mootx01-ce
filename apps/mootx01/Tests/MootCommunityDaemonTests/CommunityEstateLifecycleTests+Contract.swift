// CommunityEstateLifecycleTests+Contract.swift
// Over 150 lines: one test family, kept together; a test file splits at 300 lines.
// Estate-lifecycle contract tests: fail-closed arguments, contract.json shape, tools/list.
//
// Test coverage:
//   unknown argument fields → invalidParams (fail-closed)
//   every response validates against contract.json EstateLifecycleState shape
//   all six estate tools appear in tools/list

import Testing
import Foundation
@testable import AriaMCP
import ServingLib

// MARK: - unknown argument fields → invalidParams (fail-closed)

@Test("A3-E10: unknown argument fields ⇒ invalidParams for all estate tools")
func unknownArgumentFieldsFailClosed() async throws {
    let scratch = try LifecycleScratch()
    defer { scratch.remove() }
    let (dispatcher, _) = makeLifecycleDispatcher(layoutURL: scratch.layoutURL)

    // Each tool is tested with an extra unexpected field.
    // Fail-closed: unknown fields → invalidParams, never silently ignored.

    // inspect takes Empty: any field is unknown.
    let inspectErr = await callToolExpectingError(
        dispatcher,
        name: "moot_community_estate_inspect",
        arguments: .object(["unexpected": .string("value")])
    )
    #expect(inspectErr?.code == JSONRPCErrorCode.invalidParams,
            "estate_inspect with extra field must return invalidParams")

    // create takes NameArguments{name}: extra field → invalid.
    let createErr = await callToolExpectingError(
        dispatcher,
        name: "moot_community_estate_create",
        arguments: .object(["name": .string("ok"), "extra": .string("bad")])
    )
    #expect(createErr?.code == JSONRPCErrorCode.invalidParams,
            "estate_create with extra field must return invalidParams")

    // open takes EstateIDArguments{estateID}: extra field → invalid.
    let openErr = await callToolExpectingError(
        dispatcher,
        name: "moot_community_estate_open",
        arguments: .object(["estateID": .string(UUID().uuidString), "extra": .bool(true)])
    )
    #expect(openErr?.code == JSONRPCErrorCode.invalidParams,
            "estate_open with extra field must return invalidParams")

    // migrate takes PlanIDArguments{planID}: extra field → invalid.
    let migrateErr = await callToolExpectingError(
        dispatcher,
        name: "moot_community_estate_migrate",
        arguments: .object(["planID": .string(UUID().uuidString), "extra": .integer(1)])
    )
    #expect(migrateErr?.code == JSONRPCErrorCode.invalidParams,
            "estate_migrate with extra field must return invalidParams")

    // recover takes ChoiceIDArguments{choiceID}: extra field → invalid.
    let recoverErr = await callToolExpectingError(
        dispatcher,
        name: "moot_community_estate_recover",
        arguments: .object(["choiceID": .string("ok"), "extra": .null])
    )
    #expect(recoverErr?.code == JSONRPCErrorCode.invalidParams,
            "estate_recover with extra field must return invalidParams")

    // cancel takes OperationIDArguments{operationID}: extra field → invalid.
    let cancelErr = await callToolExpectingError(
        dispatcher,
        name: "moot_community_estate_cancel",
        arguments: .object(["operationID": .string(UUID().uuidString), "extra": .string("bad")])
    )
    #expect(cancelErr?.code == JSONRPCErrorCode.invalidParams,
            "estate_cancel with extra field must return invalidParams")
}

// MARK: - shape validation against contract.json

// slow: end-to-end product validation (live estate, FDC build)
@Test("A3-E11: every estate endpoint response validates against contract.json EstateLifecycleState shape")
func allResponsesValidateAgainstContractShape() async throws {
    let scratch = try LifecycleScratch()
    defer { scratch.remove() }

    // Load the live contract.json to verify our variant keys are current.
    let contractURL = lifecycleContractRoot.appendingPathComponent("contract.json")
    let contractData = try Data(contentsOf: contractURL)
    let contract = try JSONSerialization.jsonObject(with: contractData) as? [String: Any]
    let types = contract?["types"] as? [String: Any]
    let elcType = types?["EstateLifecycleState"] as? [String: Any]
    let variants = elcType?["variants"] as? [String: Any]

    // Verify our known variant key map covers all contract variants.
    if let variants {
        for variantName in variants.keys {
            if estateLifecycleVariantRequiredKeys[variantName] == nil {
                Issue.record("A3-E11: contract variant '\(variantName)' is not in our required-keys map — map needs update")
            }
        }
    }

    // Run all six endpoints through the shape validator.
    let (dispatcher, _) = makeLifecycleDispatcher(layoutURL: scratch.layoutURL)

    // inspect → needsCreation
    let inspectSC = await callTool(dispatcher, name: "moot_community_estate_inspect")
    assertValidEstateLifecycleShape(inspectSC, context: "A3-E11 inspect")

    // create → ready
    let createSC = await callTool(
        dispatcher, name: "moot_community_estate_create",
        arguments: .object(["name": .string("Shape Test")])
    )
    assertValidEstateLifecycleShape(createSC, context: "A3-E11 create")

    // open (absent estateID) → blocked
    let openSC = await callTool(
        dispatcher, name: "moot_community_estate_open",
        arguments: .object(["estateID": .string(UUID().uuidString)])
    )
    assertValidEstateLifecycleShape(openSC, context: "A3-E11 open-absent")

    // migrate → blocked
    let migrateSC = await callTool(
        dispatcher, name: "moot_community_estate_migrate",
        arguments: .object(["planID": .string(UUID().uuidString)])
    )
    assertValidEstateLifecycleShape(migrateSC, context: "A3-E11 migrate")

    // recover → blocked
    let recoverSC = await callTool(
        dispatcher, name: "moot_community_estate_recover",
        arguments: .object(["choiceID": .string("restore-last-good")])
    )
    assertValidEstateLifecycleShape(recoverSC, context: "A3-E11 recover")

    // cancel (no active op) → blocked
    let cancelSC = await callTool(
        dispatcher, name: "moot_community_estate_cancel",
        arguments: .object(["operationID": .string(UUID().uuidString)])
    )
    assertValidEstateLifecycleShape(cancelSC, context: "A3-E11 cancel")
}

// MARK: - tools appear in the tool list

@Test("A3-E12: all six estate tools appear in the tools/list response")
func estateToolsAreInToolList() async throws {
    let scratch = try LifecycleScratch()
    defer { scratch.remove() }
    let (dispatcher, _) = makeLifecycleDispatcher(layoutURL: scratch.layoutURL)

    let req = JSONRPCRequest(id: .integer(1), method: "tools/list", params: .object([:]))
    let resp = await dispatcher.handle(req)
    guard let r = resp, case .result(let result) = r.payload,
          case .object(let outer) = result,
          case .array(let tools) = outer["tools"] else {
        Issue.record("A3-E12: tools/list did not return tools array")
        return
    }

    let toolNames = tools.compactMap { tool -> String? in
        guard case .object(let t) = tool, case .string(let n) = t["name"] else { return nil }
        return n
    }
    let expectedTools = [
        "moot_community_estate_inspect",
        "moot_community_estate_create",
        "moot_community_estate_open",
        "moot_community_estate_migrate",
        "moot_community_estate_recover",
        "moot_community_estate_cancel",
    ]
    for expected in expectedTools {
        #expect(toolNames.contains(expected), "Tool '\(expected)' must appear in tools/list")
    }
}
