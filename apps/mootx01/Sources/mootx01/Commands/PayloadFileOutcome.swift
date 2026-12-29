enum PayloadFileOutcome<File: PayloadFile>: Equatable, Sendable {
    case placed, unchanged, missing
    case failed(reason: String)

    var line: String {
        switch self {
        case .placed: "✓ \(File.fileName): placed from the release payload"
        case .unchanged: "✓ \(File.fileName): already in place"
        case .missing: "! \(File.fileName): not placed, no release payload carries it\(File.missingDetail)"
        case .failed(let reason): "✗ \(File.fileName): not placed, \(reason)"
        }
    }
}
