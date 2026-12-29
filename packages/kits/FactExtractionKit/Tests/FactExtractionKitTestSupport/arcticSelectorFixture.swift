import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit

public func arcticSelectorFixture(conformance: URL, limitBytes: Int64 = 1 << 30) throws -> (root: URL, descriptor: ModelPackageDescriptor,
    backend: ArcticSelectorStubBackend, manager: ModelRuntimeManager, selector: RuntimeArcticFactSelector) {
    let root = try arcticPackage(conformance: conformance, extra: [
        "head_order": ["categories", "variant__age"],
        "heads": ["categories": ["kind": "multilabel", "labels": ["age"]],
                  "variant__age": ["kind": "multilabel", "labels": ["adult", "child"]]]
    ])
    try Data("[PAD]\n[UNK]\n[CLS]\n[SEP]\nhello\n".utf8).write(to: root.appendingPathComponent("vocab.txt"))
    let draft = ModelPackageDescriptor(packageID: "", checkpointRevision: "r1", assets: [], tokenizerHash: "",
        architecture: "stub", precision: "fp32", backendABI: "stub-v1", adapterVersion: "1",
        supportedTaskKinds: ["classification"], languages: ["en"], inputLimit: 65536, outputLimit: 0,
        installedBytes: 0, estimatedPeakBytes: 1)
    let descriptor = ModelPackageDescriptor(packageID: try draft.derivedPackageID(), checkpointRevision: draft.checkpointRevision,
        assets: [], tokenizerHash: draft.tokenizerHash, architecture: draft.architecture, precision: draft.precision,
        backendABI: draft.backendABI, adapterVersion: draft.adapterVersion, supportedTaskKinds: draft.supportedTaskKinds,
        languages: draft.languages, inputLimit: draft.inputLimit, outputLimit: draft.outputLimit,
        installedBytes: draft.installedBytes, estimatedPeakBytes: draft.estimatedPeakBytes)
    let backend = ArcticSelectorStubBackend()
    let manager = ModelRuntimeManager(limitBytes: limitBytes, hostPolicy: .inline, factory: backend)
    let selector = try RuntimeArcticFactSelector(directory: root, descriptor: descriptor, manager: manager)
    return (root, descriptor, backend, manager, selector)
}
