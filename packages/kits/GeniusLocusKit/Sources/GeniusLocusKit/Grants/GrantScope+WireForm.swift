import Foundation

extension GrantScope {
    /// Decodes the type-tagged wire form (`GrantWireForm`).
    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: GrantWireForm.Key.self)
        let tag = try GrantWireForm.tag(of: c, legacyKeys: GrantWireForm.legacyScopeKeys) { tag in
            switch tag {
            case "wholeEstate": return []
            case "wing", "room": return ["name"]
            case "latticeSubtree": return ["udc_code"]
            case "singleRow": return ["id"]
            default: return nil
            }
        }
        switch tag {
        case "wing": self = .wing(try c.decode(String.self, forKey: .init("name")))
        case "room": self = .room(try c.decode(String.self, forKey: .init("name")))
        case "latticeSubtree": self = .latticeSubtree(udcCode: try c.decode(String.self, forKey: .init("udc_code")))
        case "singleRow":
            let text = try c.decode(String.self, forKey: .init("id"))
            // Only the lowercase hyphenated spelling both writers print, so the
            // two ports accept the same texts (Rust's parser alone also reads
            // braced, URN and unhyphenated spellings).
            guard let id = UUID(uuidString: text), id.uuidString.lowercased() == text else {
                throw GrantWireForm.corrupt(c, "singleRow id '\(text)' is not a lowercase hyphenated UUID")
            }
            self = .singleRow(id)
        default: self = .wholeEstate
        }
    }

    /// Encodes the type-tagged wire form. Key order is the encoder's; the
    /// grants table is written through `GrantWireForm.json(_:)`, which fixes it.
    public func encode(to encoder: any Encoder) throws {
        var c = encoder.container(keyedBy: GrantWireForm.Key.self)
        switch self {
        case .wholeEstate:
            try c.encode("wholeEstate", forKey: .init("type"))
        case .wing(let name):
            try c.encode("wing", forKey: .init("type"))
            try c.encode(name, forKey: .init("name"))
        case .room(let name):
            try c.encode("room", forKey: .init("type"))
            try c.encode(name, forKey: .init("name"))
        case .latticeSubtree(let code):
            try c.encode("latticeSubtree", forKey: .init("type"))
            try c.encode(code, forKey: .init("udc_code"))
        case .singleRow(let id):
            try c.encode("singleRow", forKey: .init("type"))
            try c.encode(id.uuidString.lowercased(), forKey: .init("id"))
        }
    }
}
