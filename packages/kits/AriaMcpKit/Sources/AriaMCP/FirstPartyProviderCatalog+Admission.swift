// FirstPartyProviderCatalog+Admission.swift
import AriaMCPWire
import ServingLib

extension FirstPartyProviderCatalog {
    /// Accept the currently advertised contract or the exact 1.2.0, 1.1.0 or
    /// 1.0.0 tuple. The three older tuples are admitted so that a client which
    /// presents one is not refused.
    /// Each is paired with its own argument grammar in `validateArguments`:
    /// version claims never unlock newer fields.
    public static func admittedContractVersion(_ compatibility: [String: JSONValue]) -> String? {
        guard Set(compatibility.keys) == ["contract_version", "aria_supported_version", "capability_digest"],
              compatibility["aria_supported_version"]?.stringValue == supportedARIAVersion,
              let version = compatibility["contract_version"]?.stringValue,
              let digest = compatibility["capability_digest"]?.stringValue else { return nil }
        if version == contractVersion, digest == capabilityDigest { return version }
        if version == previousContractVersion, digest == previousCapabilityDigest { return version }
        if version == priorContractVersion, digest == priorCapabilityDigest { return version }
        if version == legacyContractVersion, digest == legacyCapabilityDigest { return version }
        return nil
    }

    /// The fixed catalog is the stable provider's executable admission
    /// authority.  Lower v2 adapters have broader, evolving grammars; stable
    /// calls never reach them with an undeclared key or a value that violates
    /// the advertised fixed schema.
    public static func validateArguments(
        name: String,
        arguments: [String: JSONValue],
        contractVersion admittedVersion: String = contractVersion
    ) throws {
        guard let descriptor = registry.operation(named: name),
              let schema = descriptor.inputSchema.objectValue,
              let properties = schema["properties"]?.objectValue else {
            throw JSONRPCError(code: JSONRPCErrorCode.methodNotFound, message: "Method not found: \(name)")
        }
        if admittedVersion != contractVersion, currentOnlyOperations.contains(name) {
            throw AriaV2InvalidArgument(
                path: "arguments",
                message: "\(name) requires FirstPartyProvider \(reviewIntroducedVersion)",
                correction: "Send contract_version \(reviewIntroducedVersion) to call \(name)."
            ).jsonRPCError
        }
        // Byte-exact membership (AriaV2ArgumentDecoder.undeclaredKeys): a
        // canonically equivalent spelling of a declared key is undeclared.
        let undeclared = AriaV2ArgumentDecoder.undeclaredKeys(arguments.keys, declared: properties.keys)
        guard undeclared.isEmpty else {
            let unknown = undeclared.joined(separator: ", ")
            // Membership is `AriaV2ArgumentDecoder.undeclaredKeys`. The refusal names path
            // "arguments" with the declared keys as allowed, so a caller sees the valid
            // surface in one error response.
            throw AriaV2InvalidArgument(
                path: "arguments",
                message: "Undeclared argument(s) for \(name): \(AriaV2InvalidArgument.echo(unknown)).",
                allowed: properties.keys.sorted(),
                correction: "Remove the argument or use one of the declared keys."
            ).jsonRPCError
        }
        try validateOlderGrammar(name: name, arguments: arguments, properties: properties, admittedVersion: admittedVersion)
        for key in schema["required"]?.arrayValue?.compactMap(\.stringValue) ?? [] {
            // Same wire message as `AriaV2InvalidArgument.missingRequired`; path is the key.
            guard arguments[key] != nil else {
                throw AriaV2InvalidArgument(
                    path: key,
                    message: "Missing required argument '\(key)'."
                ).jsonRPCError
            }
        }
        let alternativeGroups = (schema["oneOf"].map { [$0] } ?? [])
            + (schema["allOf"]?.arrayValue ?? []).compactMap { $0.objectValue?["oneOf"] }
        for group in alternativeGroups {
            guard let alternatives = group.arrayValue else { continue }
            let matched = alternatives.filter { alternative in
                guard let object = alternative.objectValue else { return false }
                let required = object["required"]?.arrayValue?.compactMap(\.stringValue) ?? []
                let forbidden = object["not"]?.objectValue?["required"]?.arrayValue?.compactMap(\.stringValue) ?? []
                return required.allSatisfy { arguments[$0] != nil } && forbidden.allSatisfy { arguments[$0] == nil }
            }
            guard matched.count == 1 else {
                // Same shape as `AriaV2ArgumentDecoder.requireExactlyOne`: path is the
                // alternatives joined with "|", allowed is the same set, and the correction
                // states the constraint.
                let keys = alternatives.flatMap { alt -> [String] in
                    guard let obj = alt.objectValue else { return [] }
                    return obj["required"]?.arrayValue?.compactMap(\.stringValue) ?? []
                }.sorted()
                throw AriaV2InvalidArgument(
                    code: "conflicting_arguments",
                    path: keys.joined(separator: "|"),
                    message: "Provide exactly one of \(keys.joined(separator: ", ")).",
                    allowed: keys,
                    correction: "Remove the conflicting argument or provide one required argument."
                ).jsonRPCError
            }
        }
        for (key, value) in arguments {
            guard let property = properties[key]?.objectValue else { continue }
            try validate(value: value, property: property, key: key)
        }
    }

    /// The operations only the current tuple may call.
    private static let currentOnlyOperations: Set<String> = ["moot_review_fact", "moot_connection_proposals"]
}
