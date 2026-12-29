import CoreFoundation
import Foundation

public func residentOutputObjectRefusal(_ output: String) -> String? {
    let data = Data(output.utf8)
    let reason: String
    do {
        switch try JSONSerialization.jsonObject(with: data, options: .fragmentsAllowed) {
        case is [String: Any]: return nil
        case is [Any]: reason = "top-level array"
        case is String: reason = "top-level string"
        case is NSNull: reason = "top-level null"
        case let number as NSNumber:
            reason = CFGetTypeID(number) == CFBooleanGetTypeID() ? "top-level boolean" : "top-level number"
        default: reason = "invalid JSON"
        }
    } catch {
        if data.isEmpty {
            reason = "invalid JSON at line 1 column 0"
        } else if let index = (error as NSError).userInfo["NSJSONSerializationErrorIndex"] as? Int {
            let prefix = data.prefix(index)
            let line = 1 + prefix.count { $0 == 0x0A }
            let column = prefix.count - (prefix.lastIndex(of: 0x0A) ?? -1)
            reason = "invalid JSON at line \(line) column \(column)"
        } else {
            reason = "invalid JSON"
        }
    }
    return "output is not a JSON object: \(output.unicodeScalars.count) scalars, \(reason)"
}
