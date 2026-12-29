import Foundation

public struct FactTemplateSelection: Codable, Equatable, Hashable, Sendable {
    public let template: String
    public let variant: String?
    public init(template: String, variant: String? = nil) { self.template = template; self.variant = variant }
    public var key: String { variant.map { template + "." + $0 } ?? template }
}
