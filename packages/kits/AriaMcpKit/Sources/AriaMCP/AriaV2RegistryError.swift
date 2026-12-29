// AriaV2RegistryError.swift — effective-registry construction errors.

import AriaMCPWire

public enum AriaV2RegistryError: Error, Equatable {
    case duplicateIdentity(AriaV2OperationIdentity)
    case duplicatePublicName(String)
}
