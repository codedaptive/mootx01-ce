import Foundation

extension EstateCatalog {

    static func lexical(_ components: [String]) -> [String] {
        appendLexically([], components[...])
    }
}
