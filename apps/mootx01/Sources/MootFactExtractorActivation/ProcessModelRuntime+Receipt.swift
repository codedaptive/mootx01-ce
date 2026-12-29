#if os(macOS) && canImport(CoreAI)
import CryptoKit
import Foundation
import ModelRuntimeKit
import os

extension ProcessModelRuntime {
    private static func packageReceipt(at url: URL?) throws -> (asset: ModelAsset, peak: Int64?)? {
        guard let url else { return nil }
        do {
            let data = try ModelReceiptFile.readBytes(at: url)
            let asset = ModelAsset(name: ModelPackageReceipt.fileName, path: url.path,
                                   sha256: sha256Hex(data), bytes: Int64(data.count))
            return (asset, try? ModelPackageReceipt(data: data).measuredPeakBytes)
        } catch ModelPackageReceiptError.unavailable {
            return nil
        } catch ModelPackageReceiptError.tampered {
            throw RuntimeFailure.unsupportedPackage
        }
    }

    static func measuredCharge(_ assets: [ModelAsset], receiptAt receiptURL: URL?) throws
        -> (assets: [ModelAsset], installed: Int64, peak: Int64) {
        let receipt = try packageReceipt(at: receiptURL)
        var charged = assets
        if let receipt { charged.append(receipt.asset) }
        let installed = try charged.reduce(Int64(0)) { total, asset in
            let (sum, overflow) = total.addingReportingOverflow(asset.bytes)
            guard !overflow else { throw RuntimeFailure.unsupportedPackage }
            return sum
        }
        if let measured = receipt?.peak, measured < installed, let receiptURL {
            Logger(subsystem: "com.mootx01.kit", category: "MootFactExtractorActivation")
                .notice("\(receiptURL.deletingLastPathComponent().lastPathComponent, privacy: .public): export receipt measured_peak_bytes \(measured, privacy: .public) is below installed \(installed, privacy: .public); charging installed")
        }
        let peak = max(installed, receipt?.peak ?? installed)
        guard peak <= processBudgetBytes else { throw RuntimeFailure.resourceDenied }
        return (charged, installed, peak)
    }

    static func sha256Hex(_ data: Data) -> String {
        SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
    }
}
#endif
