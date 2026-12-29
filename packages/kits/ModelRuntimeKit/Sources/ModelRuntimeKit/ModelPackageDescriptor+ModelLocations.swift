import Foundation

extension ModelPackageDescriptor {
    /// The model directory (the root of the `model/` assets) and the
    /// `tokenizer.json` the descriptor lists, both from its asset paths. The
    /// tokenizer is the first asset named `tokenizer.json`; the model directory
    /// is the path of the first asset named under `model/`, with that name's
    /// part after `model/` dropped from its end. Nothing on disk is read.
    /// Rust twin: `ModelPackageDescriptor::model_locations`
    /// (rust/src/package/model_locations.rs).
    ///
    /// - Throws: `RuntimeFailure.assetMismatch` when either is not listed, or
    ///   the model member's path does not end with its name under `model/`.
    public func modelLocations() throws -> (model: URL, tokenizer: URL) {
        guard let tokenizer = assets.first(where: { $0.name == "tokenizer.json" }),
              let modelMember = assets.first(where: { $0.name.hasPrefix("model/") }) else {
            throw RuntimeFailure.assetMismatch
        }
        let suffix = String(modelMember.name.dropFirst("model/".count))
        guard modelMember.path.hasSuffix(suffix) else { throw RuntimeFailure.assetMismatch }
        return (URL(fileURLWithPath: String(modelMember.path.dropLast(suffix.count)), isDirectory: true),
                URL(fileURLWithPath: tokenizer.path))
    }
}
