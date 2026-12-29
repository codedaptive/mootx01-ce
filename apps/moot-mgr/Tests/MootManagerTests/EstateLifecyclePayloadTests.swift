import Foundation
import Testing
@testable import MootManager

@Suite struct EstateLifecyclePayloadTests {
    @Test(arguments: [
        (#"{"state":"checking","extra":"drop"}"#, #"{"state":"checking"}"#),
        (#"{"state":"needsCreation"}"#, #"{"state":"needsCreation"}"#),
        (#"{"state":"chooseExisting","estates":[{"id":"e","name":"Home","schemaVersion":"1.1","extra":4}]}"#, #"{"state":"chooseExisting","estates":[{"id":"e","name":"Home","schemaVersion":"1.1"}]}"#),
        (#"{"state":"missingKey","estate":{"id":"e","name":"Home","schemaVersion":"1.1"},"choices":[{"id":"restore-last-good","title":"Restore","consequence":"Loss","isDestructive":true}]}"#, #"{"state":"missingKey","estate":{"id":"e","name":"Home","schemaVersion":"1.1"},"choices":[{"id":"restore-last-good","title":"Restore","consequence":"Loss","isDestructive":true}]}"#),
        (#"{"state":"corrupt","estate":{"id":"e","name":"Home","schemaVersion":"1.1"},"diagnosis":"damaged","choices":[]}"#, #"{"state":"corrupt","estate":{"id":"e","name":"Home","schemaVersion":"1.1"},"diagnosis":"damaged","choices":[]}"#),
        (#"{"state":"incompatible","estate":{"id":"e","name":"Home","schemaVersion":"1.1"},"reason":"estate-incompatible"}"#, #"{"state":"incompatible","estate":{"id":"e","name":"Home","schemaVersion":"1.1"},"reason":"estate-incompatible"}"#),
        (#"{"state":"migrationRequired","plan":{"id":"abcdef12-1234-5678-9abc-def012345678","estate":{"id":"e","name":"Home","schemaVersion":"1.1"},"sourceVersion":"1.0","targetVersion":"1.1","expectedEffect":"upgrade"}}"#, #"{"state":"migrationRequired","plan":{"id":"abcdef12-1234-5678-9abc-def012345678","estate":{"id":"e","name":"Home","schemaVersion":"1.1"},"sourceVersion":"1.0","targetVersion":"1.1","expectedEffect":"upgrade"}}"#),
        (#"{"state":"migrating","progress":{"operationID":"abcdef12-1234-5678-9abc-def012345678","plan":{"id":"abcdef12-1234-5678-9abc-def012345678","estate":{"id":"e","name":"Home","schemaVersion":"1.1"},"sourceVersion":"1.0","targetVersion":"1.1","expectedEffect":"upgrade"},"completedUnits":2,"totalUnits":5}}"#, #"{"state":"migrating","progress":{"operationId":"abcdef12-1234-5678-9abc-def012345678","plan":{"id":"abcdef12-1234-5678-9abc-def012345678","estate":{"id":"e","name":"Home","schemaVersion":"1.1"},"sourceVersion":"1.0","targetVersion":"1.1","expectedEffect":"upgrade"},"completedUnits":2,"totalUnits":5}}"#),
        (#"{"state":"ready","receipt":{"estate":{"id":"e","name":"Home","schemaVersion":"1.1"},"receiptID":"receipt"}}"#, #"{"state":"ready","receipt":{"estate":{"id":"e","name":"Home","schemaVersion":"1.1"},"receiptId":"receipt"}}"#),
        (#"{"state":"cancelled","resumable":true}"#, #"{"state":"cancelled","resumable":true}"#),
        (#"{"state":"blocked","reason":"migration-interrupted"}"#, #"{"state":"blocked","reason":"migration-interrupted"}"#),
        (#"{"state":"blocked","reason":"some-new-code"}"#, #"{"state":"blocked","reason":"unknown"}"#)
    ])
    func variantEncodesContractShape(input: String, expected: String) throws {
        let payload = try #require(EstateLifecyclePayload(state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(payload)) as? NSDictionary)
        let expectedObject = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == expectedObject)
    }

    @Test(arguments: ["[]", "{}", #"{"state":"new"}"#, #"{"state":"chooseExisting"}"#, #"{"state":"missingKey"}"#, #"{"state":"corrupt"}"#, #"{"state":"incompatible"}"#, #"{"state":"migrationRequired"}"#, #"{"state":"migrating"}"#, #"{"state":"ready"}"#, #"{"state":"cancelled","resumable":"yes"}"#, #"{"state":"blocked","reason":7}"#, #"{"state":"migrating","progress":{"operationID":"abcdef12-1234-5678-9abc-def012345678","plan":{"id":"abcdef12-1234-5678-9abc-def012345678","estate":{"id":"e","name":"Home","schemaVersion":"1.1"},"sourceVersion":"1.0","targetVersion":"1.1","expectedEffect":"upgrade"},"completedUnits":-1,"totalUnits":5}}"#, #"{"state":"migrating","progress":{"operationID":"abcdef12-1234-5678-9abc-def012345678","plan":{"id":"abcdef12-1234-5678-9abc-def012345678","estate":{"id":"e","name":"Home","schemaVersion":"1.1"},"sourceVersion":"1.0","targetVersion":"1.1","expectedEffect":"upgrade"},"completedUnits":"2","totalUnits":5}}"#])
    func invalidVariantIsRejected(input: String) {
        if EstateLifecyclePayload(state: Data(input.utf8)) != nil {
            Issue.record("invalid lifecycle was accepted: \(input)")
        }
    }
}
