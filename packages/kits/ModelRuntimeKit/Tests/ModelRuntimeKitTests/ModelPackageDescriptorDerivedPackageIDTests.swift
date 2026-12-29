import Foundation
import Testing
import ModelRuntimeKit

@Suite("ModelPackageDescriptor.derivedPackageID")
struct ModelPackageDescriptorDerivedPackageIDTests {
    @Test(arguments: [
        (name: "no assets", json: #"""
        {"packageID":"p","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"llmlingua2-mbert-onnx","precision":"fp16","backendABI":"onnx-llmlingua2-token-scores-v2","adapterVersion":"a","supportedTaskKinds":["token-scoring"],"languages":["en"],"inputLimit":512,"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}
        """#, expected: "4c1e56c7bfd839f24b7f29b23bbddf29c328eaab936dba5ab1ae545462df0d07"),
        (name: "slash and unsorted", json: #"""
        {"packageID":"p","checkpointRevision":"rev/2","assets":[{"name":"tokenizer.json","path":"/m/tokenizer.json","sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","bytes":3},{"name":"model/weights.bin","path":"/m/model/weights.bin","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","bytes":5}],"tokenizerHash":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","architecture":"arch","precision":"fp32","backendABI":"onnx/v1","adapterVersion":"adapter/1","supportedTaskKinds":["token-scoring","classification"],"languages":["fr","en"],"inputLimit":128,"outputLimit":4,"installedBytes":8,"estimatedPeakBytes":64}
        """#, expected: "564220cf80c54ced8cb7df00ea0fd5688158299e9b971175561497b0c426a3fa"),
        (name: "control and non-ascii", json: #"""
        {"packageID":"p","checkpointRevision":"x\u0001y\nz\u007f\u00e9/\u001f","assets":[],"tokenizerHash":"","architecture":"llmlingua2-mbert-onnx","precision":"fp16","backendABI":"onnx-llmlingua2-token-scores-v2","adapterVersion":"a","supportedTaskKinds":["token-scoring"],"languages":["en"],"inputLimit":512,"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}
        """#, expected: "c67d6f0eb96f7644e4ee585e8940655159f0c406b721dc7fb24ffc9b8f568f3f"),
        (name: "non-NFC names", json: #"""
        {"packageID":"p","checkpointRevision":"r","assets":[{"name":"\u00e9a.bin","path":"/m/1","sha256":"cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc","bytes":1},{"name":"e\u0301z.bin","path":"/m/2","sha256":"dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd","bytes":2}],"tokenizerHash":"","architecture":"arch","precision":"fp16","backendABI":"abi","adapterVersion":"a","supportedTaskKinds":["ez","ea"],"languages":["ez","ea"],"inputLimit":8,"outputLimit":0,"installedBytes":3,"estimatedPeakBytes":1}
        """#, expected: "448db766659c8fe0810b288c5b414fba0cde1f01de24d8a0e06f88f491e40712")
    ])
    func derivedPackageIDMatchesTheSwiftVectors(row: (name: String, json: String, expected: String)) throws {
        let descriptor = try JSONDecoder().decode(ModelPackageDescriptor.self, from: Data(row.json.utf8))
        #expect(try descriptor.derivedPackageID() == row.expected, "\(row.name)")
    }
}
