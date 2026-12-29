import Foundation

extension LoRABaseCharge {
    public static func rootMeasuredPeak(in directory: URL) throws -> Int64? {
        do {
            guard let data = try ModelReceiptFile.readBytesIfPresent(at: ModelPackageReceipt.url(in: directory)) else {
                return nil
            }
            return try? ModelPackageReceipt(data: data).measuredPeakBytes
        } catch let error as ModelPackageReceiptError {
            switch error {
            case .tampered: throw error
            case .unavailable, .invalid: return nil
            }
        }
    }
}
