import Foundation

extension EstateCatalog {

    static func joinPath(_ components: [String]) -> String {
        "/" + components.joined(separator: "/")
    }
}
