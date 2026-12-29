import Foundation

extension EstateCatalog {

    static func splitPath(_ text: String) -> [String] {
        text.unicodeScalars
            .split(whereSeparator: { $0 == "/" })
            .map { String(Substring($0)) }
    }
}
