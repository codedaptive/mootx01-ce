#if os(macOS)
import Foundation

extension MootAIChild {
    public static let predictionBoundSeconds: TimeInterval = 30

    public static func modelRunTimeout(predictions: Int) -> TimeInterval {
        min(86_400, predictionBoundSeconds * TimeInterval(max(1, predictions))) + exchangeGraceSeconds
    }
}
#endif
