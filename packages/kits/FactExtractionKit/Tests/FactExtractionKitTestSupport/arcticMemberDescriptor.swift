#if os(macOS) && canImport(CoreAI)
import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit

private struct ArcticMemberDescriptorMissing: Error {}

public func arcticMemberDescriptor(_ directory: URL) throws -> ModelPackageDescriptor {
    let tokenizer = try ArcticMemberTokenizer.File.present(in: directory)
    var assets = try files(in: directory.appendingPathComponent("selector.aimodel"))
    for name in [tokenizer.name, ArcticMemberManifest.fileName] {
        assets.append(try tinyAsset(name, directory.appendingPathComponent(name)))
    }
    let installed = assets.reduce(Int64(0)) { $0 + $1.bytes }
    guard let checkpoint = assets.first(where: { $0.name == ArcticMemberManifest.fileName }) else {
        throw ArcticMemberDescriptorMissing()
    }
    var tokenizerHash = ""
    if tokenizer == .tokenizerJSON {
        guard let asset = assets.first(where: { $0.name == tokenizer.name }) else { throw ArcticMemberDescriptorMissing() }
        tokenizerHash = asset.sha256
    }
    let draft = ModelPackageDescriptor(packageID: "",
        checkpointRevision: checkpoint.sha256, assets: assets,
        tokenizerHash: tokenizerHash,
        architecture: "arctic-finder-member-coreai", precision: "fp16", backendABI: ArcticMemberManifest.architectureName,
        adapterVersion: "kgf-finders-selected-tiny-v2", supportedTaskKinds: ["classification"], languages: ["en"],
        inputLimit: 64 * 1024, outputLimit: 0, installedBytes: installed, estimatedPeakBytes: installed * 3 + 268_435_456)
    return ModelPackageDescriptor(packageID: try draft.derivedPackageID(),
        checkpointRevision: draft.checkpointRevision, assets: draft.assets, tokenizerHash: draft.tokenizerHash,
        architecture: draft.architecture, precision: draft.precision, backendABI: draft.backendABI,
        adapterVersion: draft.adapterVersion, supportedTaskKinds: draft.supportedTaskKinds,
        languages: draft.languages, inputLimit: draft.inputLimit, outputLimit: draft.outputLimit,
        installedBytes: draft.installedBytes, estimatedPeakBytes: draft.estimatedPeakBytes)
}

private func files(in root: URL) throws -> [ModelAsset] {
    guard let enumerator = FileManager.default.enumerator(at: root, includingPropertiesForKeys: [.isRegularFileKey]) else {
        throw ArcticMemberDescriptorMissing()
    }
    var assets: [ModelAsset] = []
    for case let url as URL in enumerator {
        guard try url.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile == true else { continue }
        let relative = url.resolvingSymlinksInPath().path.dropFirst(root.resolvingSymlinksInPath().path.count + 1)
        assets.append(try tinyAsset("model/" + relative, url))
    }
    return assets.sorted { $0.name < $1.name }
}
#endif
