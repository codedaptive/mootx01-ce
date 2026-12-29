import ServingLib

struct ComputedVectorInputs {
    let profile: ServingProfile
    let descriptorKey: [UInt8]
    let descriptor: FirstPartyDescriptor
    let digest: [UInt8]
    let clientNonce: [UInt8]
    let serverNonce: [UInt8]
    let sessionID: [UInt8]
    let issuedAt: UInt64
    let idleExpiry: UInt64
    let absoluteExpiry: UInt64
    let transcript: [UInt8]
    let authKey: [UInt8]
    let sessionKey: [UInt8]
}
