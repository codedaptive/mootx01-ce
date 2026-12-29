import FactExtractionKit
import Foundation
import ModelRuntimeKit

extension NuExtractReceiptFields {
    /// The receipt `descriptor` lists, read with `read(at:)`: its location and
    /// fields.
    ///
    /// - Returns: nil when no asset is named `NuExtractExportReceipt.fileName`,
    ///   or the listed receipt is missing or unreadable.
    /// - Throws: `RuntimeFailure.unsupportedPackage` for a symlink, another
    ///   file type or an oversized file; `RuntimeFailure.assetMismatch` when
    ///   the bytes' SHA-256 is not the asset's.
    public static func listed(in descriptor: ModelPackageDescriptor) throws -> (url: URL, fields: NuExtractReceiptFields)? {
        guard let asset = descriptor.assets.first(where: { $0.name == NuExtractExportReceipt.fileName }) else {
            return nil
        }
        let url = URL(fileURLWithPath: asset.path)
        let receipt: (bytes: Data, fields: NuExtractReceiptFields)?
        do { receipt = try read(at: url) }
        catch FactExtractionError.invalidRequest { throw RuntimeFailure.unsupportedPackage }
        guard let receipt else { return nil }
        guard SelectorTemplatePackage.sha256(receipt.bytes) == asset.sha256 else { throw RuntimeFailure.assetMismatch }
        return (url, receipt.fields)
    }
}
