import AriaMCPWire
import Foundation

/// A typed S6 tabular cell value. Used by TabularQueryData.
public enum TabularCellValue: Sendable, Equatable {
    case text(String)
    case integer(Int64)
    case float(Double)
    case bool(Bool)
}
