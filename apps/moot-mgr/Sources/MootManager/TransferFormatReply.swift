// TransferFormatReply.swift
//
// A transfer format (`TransferFormat` in the Community contract) as an import
// source or plan reply carries it: `{name, recognized}`. The name is daemon
// text read from the chosen file, so only the two names the daemon itself
// spells (mootx01 CommunityTransferCoordinator.swift, `TransferFormat(name:)`)
// pass through; any other becomes `unknown` (MOOT_MGR_SPEC §17.2).

/// The format's filtered name and whether the daemon recognized it.
struct TransferFormatReply: Decodable, Equatable, Sendable {
    let name: String
    let recognized: Bool

    private enum WireKeys: String, CodingKey {
        case name, recognized
    }

    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: WireKeys.self)
        let name = try container.decode(String.self, forKey: .name)
        self.name = ["MOOT JSON", "Unknown"].contains(name) ? name : "unknown"
        recognized = try container.decode(Bool.self, forKey: .recognized)
    }
}
