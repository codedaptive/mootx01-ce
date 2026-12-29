import Foundation

/// Why a receipt beside a model could not be read. Each case carries its whole
/// message. Rust twin: `model_runtime_kit::export_receipt::ModelPackageReceiptError`.
public enum ModelPackageReceiptError: Error, Sendable, Equatable, CustomStringConvertible {
    case unavailable(String)
    case invalid(String)
    case tampered(String)

    public var description: String {
        switch self {
        case .unavailable(let message), .invalid(let message), .tampered(let message): message
        }
    }
}
