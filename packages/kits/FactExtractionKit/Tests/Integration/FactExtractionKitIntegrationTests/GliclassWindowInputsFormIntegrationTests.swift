import FactExtractionKit
@testable import FactExtractionKitProviders
import Foundation
import Testing

@Suite struct GliclassWindowInputsFormIntegrationTests {
    @Test func fp16MemberManifest() throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        try Data(#"""
            {"schema_version":2,"architecture":"gliclass-finder-member-v1","runtime":"gliclass-coreai","labels":["assignment","assistant_info","commitment","confirmation","correction","decision","event","issue","item_state","pattern","procedure","project_status","purchase","rationale","routine","rule_policy","schedule","terms","tool_behavior","work_event"],"max_labels":20,"sequence_length":1152,"temperature":1.576173383033991,"top_k":10,"class_token_pooling":"average","text_features":false}
            """#.utf8).write(to: directory.appendingPathComponent("member_manifest.json"))
        let manifest = try GliclassMemberManifest(directory: directory, runtime: "gliclass-coreai")
        #expect(manifest.shape == GliclassRuntimeShape(labelCapacity: 20, sequenceLength: 1152,
                                                        temperature: 1.576173383033991, classTokenPooling: .average))
    }
}
