import Foundation

extension EstateCatalog {

    static func comparable(_ component: String) -> String {
        #if os(macOS)
        component.lowercased()
        #else
        component
        #endif
    }
}
