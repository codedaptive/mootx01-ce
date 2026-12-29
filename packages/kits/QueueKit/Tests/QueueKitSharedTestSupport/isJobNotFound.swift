import QueueKit

public func isJobNotFound(_ error: any Error, _ id: String) -> Bool {
    guard case QueueError.jobNotFound(let missing) = error else { return false }
    return missing.rawValue == id
}
