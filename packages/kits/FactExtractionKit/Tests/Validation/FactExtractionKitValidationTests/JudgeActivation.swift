import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit

/// The activation step of a shipped judge package: the runtime descriptor the
/// judge activates with, checked against the package's own
/// `export-receipt.json` (FACTEXTRACTIONKIT_SPEC § Measured-peak receipts).
enum JudgeActivation {
    /// The receipt's peak, decoded here rather than through
    /// `ModelPackageReceipt`, the reader the descriptor itself uses.
    private struct Receipt: Decodable {
        let measuredPeakBytes: Int64
        enum CodingKeys: String, CodingKey { case measuredPeakBytes = "measured_peak_bytes" }
    }

    static func check(_ package: FactJudgePackage, name: String) throws -> ModelPackageDescriptor {
        let descriptor: ModelPackageDescriptor
        do {
            descriptor = try FactJudgeRuntime.descriptor(package: package)
        } catch let failure as RuntimeFailure {
            throw JudgeValidationFailure("\(name): activation descriptor threw RuntimeFailure.\(failure)")
        } catch {
            throw JudgeValidationFailure("\(name): activation descriptor threw \(error)")
        }
        let receiptURL = package.directory.appendingPathComponent("export-receipt.json")
        let measured = (try? JSONDecoder().decode(Receipt.self, from: Data(contentsOf: receiptURL)))?.measuredPeakBytes
        let charged = max(measured ?? descriptor.installedBytes, descriptor.installedBytes)
        guard descriptor.estimatedPeakBytes == charged else {
            throw JudgeValidationFailure("\(name): activation estimatedPeakBytes \(descriptor.estimatedPeakBytes) "
                + "differs from the larger of receipt measured_peak_bytes and installedBytes, \(charged)")
        }
        print("\(name): activation estimatedPeakBytes \(descriptor.estimatedPeakBytes) "
            + "receipt measured_peak_bytes \(measured.map(String.init) ?? "none") installedBytes \(descriptor.installedBytes)")
        return descriptor
    }
}
