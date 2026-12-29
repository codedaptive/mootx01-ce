// AriaV2EffectiveRegistry.swift —AriaV2EffectiveRegistry, the callable operation subset.

import AriaMCPWire

/// The selected, callable subset for one explicit build/lane/capability
/// context.  This type does not read the environment and cannot manufacture
/// catalog entries, so unavailable operations cannot be advertised through it.
public struct AriaV2EffectiveRegistry: Sendable, Equatable {
    public let inputs: AriaV2RegistryInputs
    public let operations: [AriaV2OperationDescriptor]

    public init(
        descriptors: [AriaV2OperationDescriptor],
        inputs: AriaV2RegistryInputs
    ) throws {
        var identities = Set<AriaV2OperationIdentity>()
        var publicNames = Set<String>()
        for descriptor in descriptors {
            guard identities.insert(descriptor.identity).inserted else {
                throw AriaV2RegistryError.duplicateIdentity(descriptor.identity)
            }
            guard publicNames.insert(descriptor.publicName).inserted else {
                throw AriaV2RegistryError.duplicatePublicName(descriptor.publicName)
            }
        }

        self.inputs = inputs
        self.operations = descriptors
            .filter { $0.availability.isSatisfied(by: inputs) }
            .sorted { $0.publicName < $1.publicName }
    }

    public func operation(named publicName: String) -> AriaV2OperationDescriptor? {
        operations.first { $0.publicName == publicName }
    }

    public var projectedTools: [ProjectedTool] {
        operations.map { $0.projectedTool() }
    }
}
