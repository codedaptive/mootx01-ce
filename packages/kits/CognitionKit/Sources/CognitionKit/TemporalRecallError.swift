import Foundation

/// Temporal-recall errors. Tight mode without a resolvable window is caller
/// misuse and fails loud: a tight filter with no window would silently return
/// everything or nothing, depending on interpretation.
public enum TemporalRecallError: Error, CustomStringConvertible {
    case tightModeRequiresWindow
    case invalidExplicitWindow(String)
    public var description: String {
        switch self {
        case .tightModeRequiresWindow:
            return "temporal_recall: window \"tight\" requires a date — none was "
                + "parsed from the query and no from/to was supplied"
        case .invalidExplicitWindow(let raw):
            return "temporal_recall: from/to must be YYYY-MM-DD or "
                + "YYYY-MM-DDTHH:MM:SSZ; got '\(raw)'"
        }
    }
}
