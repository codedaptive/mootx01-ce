import CorpusKit

enum BoundedOutcome<T: Sendable>: Sendable {
    case ended(Outcome<T>), overrun

    func get(_ name: String, _ step: String, _ bound: Duration, overran: (String) -> Void) throws -> T {
        switch self {
        case .ended(let outcome):
            return try outcome.get()
        case .overrun:
            let cause = "\(step) did not return within \(bound)"
            overran(cause)
            throw EncoderError.deadlineExceeded("\(name): \(cause)")
        }
    }
}
