import Foundation

public enum RuntimeFailure: Error, Sendable, Equatable {
    case unsupportedPackage, assetMismatch, unavailableBackend, resourceDenied
    case cancelled, deadlineExceeded, inferenceFailed, requestLimitExceeded, malformedOutput
    /// The request text or a label text holds a marker string the backend's
    /// prompt grammar reserves (for GLiClass: `<<LABEL>>`, `<<SEP>>`, `[CLS]`,
    /// `[SEP]`). The request is refused before tokenization.
    case reservedMarker
}
