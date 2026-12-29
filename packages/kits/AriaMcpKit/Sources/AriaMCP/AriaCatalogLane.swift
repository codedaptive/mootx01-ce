import AriaMCPWire
import Foundation
import ServingLib

struct AriaCatalogLane: Sendable {
    enum Name: Sendable {
        case mcp
        case firstParty

        func availability(requires: Set<AriaV2Capability>) -> AriaV2OperationAvailability {
            switch self {
            case .mcp: .init(requiredCapabilities: requires.isEmpty ? [AriaV2SelectedCatalog.coreCapability] : requires)
            case .firstParty: .init(lanes: [.firstParty])
            }
        }
    }

    let header: [String: JSONValue]
    let descriptors: [AriaV2OperationDescriptor]

    init(json: String, name: Name) {
        var header = Self.required(try! JSONValue.parse(Data(json.utf8)), "lane", \.objectValue)
        let operations = Self.required(header, "operations", \.arrayValue)
        header["operations"] = nil
        self.header = header
        self.descriptors = operations.map { Self.descriptor(Self.required($0, "operation", \.objectValue), name: name) }
    }

    static func required<Value>(_ value: JSONValue, _ field: String, _ read: (JSONValue) -> Value?) -> Value {
        guard let result = read(value) else {
            preconditionFailure("The embedded catalog has no valid \(field).")
        }
        return result
    }

    static func required<Value>(
        _ object: [String: JSONValue], _ field: String, _ read: (JSONValue) -> Value?
    ) -> Value {
        guard let value = object[field] else {
            preconditionFailure("The embedded catalog has no \(field).")
        }
        return required(value, field, read)
    }
}
