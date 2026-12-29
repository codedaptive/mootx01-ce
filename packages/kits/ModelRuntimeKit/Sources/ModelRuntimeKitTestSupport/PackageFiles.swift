import CryptoKit
import Foundation
import ModelRuntimeKit

public struct PackageFiles {
    public let directory: URL
    public let tokenizer: Data = Data("p08 tokenizer fixture".utf8)
    public let weights: Data = Data("p08 immutable weights fixture".utf8)
    public let tokenizerURL: URL
    public let weightsURL: URL
    public var tokenizerAsset: ModelAsset { ModelAsset(name: "tokenizer.bin", path: tokenizerURL.path,
        sha256: Self.hash(tokenizer), bytes: Int64(tokenizer.count)) }

    public init() throws {
        directory = FileManager.default.temporaryDirectory.appendingPathComponent("p08-runtime-\(UUID())", isDirectory: true)
        tokenizerURL = directory.appendingPathComponent("tokenizer.bin")
        weightsURL = directory.appendingPathComponent("weights.bin")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        try tokenizer.write(to: tokenizerURL)
        try weights.write(to: weightsURL)
    }

    public func descriptor() throws -> ModelPackageDescriptor {
        try descriptor(pathsUnder: directory.path)
    }

    public func descriptor(revision: String) throws -> ModelPackageDescriptor {
        try descriptor(pathsUnder: directory.path, revision: revision)
    }

    public func descriptor(revision: String, taskKinds: Set<String>) throws -> ModelPackageDescriptor {
        try descriptor(pathsUnder: directory.path, revision: revision, taskKinds: taskKinds)
    }

    public func descriptor(pathsUnder root: String, revision: String = "fixture-r1",
                    taskKinds: Set<String> = ["classification"]) throws -> ModelPackageDescriptor {
        let assets = [tokenizerAsset, ModelAsset(name: "weights.bin", path: weightsURL.path,
            sha256: Self.hash(weights), bytes: Int64(weights.count))]
        let locatedAssets = assets.map { asset in
            ModelAsset(name: asset.name, path: URL(fileURLWithPath: root).appendingPathComponent(asset.name).path,
                sha256: asset.sha256, bytes: asset.bytes)
        }
        let provisional = ModelPackageDescriptor(packageID: "", checkpointRevision: revision, assets: locatedAssets,
            tokenizerHash: tokenizerAsset.sha256, architecture: "fixture-classifier", precision: "fp32",
            backendABI: "p08-test-v1", adapterVersion: "1", supportedTaskKinds: taskKinds,
            languages: ["en"], inputLimit: 4096, outputLimit: 64,
            installedBytes: Int64(tokenizer.count + weights.count), estimatedPeakBytes: 100)
        return try provisional.identified()
    }

    public func remove() { try? FileManager.default.removeItem(at: directory) }
    private static func hash(_ data: Data) -> String {
        SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
    }
}
