// codechi:test zut
import ModelRuntimeKit
import Testing

struct LoRARefusalTextTests {
    @Test func matchesSharedText() throws {
        let vector = try LoRARefusalTable.load()
        #expect(vector.schema == "lora-refusal-text-v1")
        #expect(vector.rows.count == 15)
        #expect(Set(vector.rows.map(\.name)) == Set(LoRARefusalTable.Name.allCases))
        for row in vector.rows {
            let name: LoRARefusalTable.Name = switch row.refusal {
            case .malformedBaseManifest: .malformedBaseManifest
            case .missingAdapterID: .missingAdapterID
            case .malformedManifest: .malformedManifest
            case .baseChecksumMismatch: .baseChecksumMismatch
            case .projectionListMismatch: .projectionListMismatch
            case .tensorNamesMismatch: .tensorNamesMismatch
            case .shapeMismatch: .shapeMismatch
            case .unsupportedDType: .unsupportedDType
            case .rankMismatch: .rankMismatch
            case .tensorSizeMismatch: .tensorSizeMismatch
            case .malformedTensorFile: .malformedTensorFile
            case .adapterNotInstalled: .adapterNotInstalled
            case .noAdapter: .noAdapter
            case .resourceDenied: .resourceDenied
            case .adapterInputInStep: .adapterInputInStep
            }
            #expect(row.name == name)
            #expect(row.refusal.description == row.text, "\(row.name)")
        }
    }
}
