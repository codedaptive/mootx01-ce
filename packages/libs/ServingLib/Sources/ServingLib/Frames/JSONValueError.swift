import Foundation

public enum JSONValueError: Error, Equatable {
    case unsupportedType(String)
    case nestingTooDeep(deepestAccepted: Int)
    case notUTF8
}
