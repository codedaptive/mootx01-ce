public struct TemplateAdapterRow: Decodable, Sendable, Equatable {
    public let template: String
    public let adapterID: String?
    public let pick: TemplateAdapterPick

    private enum CodingKeys: String, CodingKey {
        case template, picked, cause
        case adapterID = "adapter"
    }

    public init(template: String, adapterID: String?, pick: TemplateAdapterPick) {
        self.template = template
        self.adapterID = adapterID
        self.pick = pick
    }

    public init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        template = try container.decode(String.self, forKey: .template)
        adapterID = try container.decodeIfPresent(String.self, forKey: .adapterID)
        let picked = try container.decode(String.self, forKey: .picked)
        switch picked {
        case "base":
            pick = .base
        case "measured":
            pick = .measured
        case "assigned":
            pick = .assigned(try container.decode(AdapterAssignmentCause.self, forKey: .cause))
        default:
            throw DecodingError.dataCorruptedError(forKey: .picked, in: container,
                debugDescription: "unknown picked value \(picked)")
        }
        if let refusal = templateAdapterRowShapeRefusal(self) {
            throw DecodingError.dataCorruptedError(forKey: .picked, in: container, debugDescription: refusal)
        }
    }
}
