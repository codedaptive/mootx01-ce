// FirstPartyProviderCatalog+OlderGrammar.swift
import AriaMCPWire
import ServingLib

extension FirstPartyProviderCatalog {
    static func validateOlderGrammar(
        name: String,
        arguments: [String: JSONValue],
        properties: [String: JSONValue],
        admittedVersion: String
    ) throws {
        if admittedVersion != contractVersion, name == "moot_fact_search", arguments["filter"] != nil {
            throw AriaV2InvalidArgument(
                path: "filter",
                message: "filter on moot_fact_search requires FirstPartyProvider \(reviewIntroducedVersion)",
                correction: "Send contract_version \(reviewIntroducedVersion) to use the review-state filter."
            ).jsonRPCError
        }
        if admittedVersion == priorContractVersion || admittedVersion == legacyContractVersion,
           name == "moot_memory_list", arguments["filter"] == .string("exportable") {
            throw AriaV2InvalidArgument(
                path: "filter",
                message: "filter 'exportable' requires FirstPartyProvider \(exportableIntroducedVersion)",
                allowed: ["missing_subject"],
                correction: "Send contract_version \(exportableIntroducedVersion) to use the exportable filter, or use 'missing_subject'."
            ).jsonRPCError
        }
        if admittedVersion == legacyContractVersion {
            let additions: Set<String>
            switch name {
            case "moot_memory_search", "moot_recall_precise": additions = ["filter"]
            case "moot_fact_search": additions = ["source_id_exact", "subject_exact"]
            case "moot_update_memory", "moot_withdraw_memory", "moot_confirm_memory", "moot_retire_fact": additions = ["id"]
            case "moot_erase_memory": additions = ["id", "confirmed"]
            case "moot_move_memory": additions = ["id", "location"]
            case "moot_review_tunnel": additions = ["verdict"]
            default: additions = []
            }
            let newer = Set(arguments.keys).intersection(additions)
            guard newer.isEmpty else {
                throw AriaV2InvalidArgument(
                    path: "arguments",
                    message: "Argument(s) \(newer.sorted().joined(separator: ", ")) require FirstPartyProvider \(additionsIntroducedVersion).",
                    allowed: properties.keys.filter { !additions.contains($0) }.sorted(),
                    correction: "Upgrade the caller to FirstPartyProvider \(additionsIntroducedVersion) or remove the unsupported argument."
                ).jsonRPCError
            }
            if name == "moot_move_memory", arguments["wing"] == nil {
                // Same wire message as `AriaV2InvalidArgument.missingRequired`; path is the key.
                throw AriaV2InvalidArgument(
                    path: "wing",
                    message: "Missing required argument 'wing'."
                ).jsonRPCError
            }
        }
    }
}
