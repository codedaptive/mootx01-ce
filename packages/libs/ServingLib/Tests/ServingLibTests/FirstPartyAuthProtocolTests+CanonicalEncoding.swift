import Testing
import Foundation
import ServingLib
import ServingLibTestSupport
import SubstrateKernel

extension FirstPartyAuthProtocolTests {

    @Test("Strings are UInt32 big-endian length followed by UTF-8")
    func canonicalStringShape() {
        var encoder = CanonicalEncoder()
        encoder.appendString("AB")
        #expect(encoder.bytes == [0x00, 0x00, 0x00, 0x02, 0x41, 0x42])
    }

    @Test("Integers are unsigned big-endian, never platform-native")
    func canonicalIntegerShape() {
        var encoder = CanonicalEncoder()
        encoder.appendUInt64(1)
        #expect(encoder.bytes == [0, 0, 0, 0, 0, 0, 0, 1])

        var status = CanonicalEncoder()
        status.appendUInt16(401)
        #expect(status.bytes == [0x01, 0x91])
    }

    @Test("UUIDs are their 16 RFC 4122 bytes, not their string form")
    func canonicalUUIDShape() {
        var encoder = CanonicalEncoder()
        encoder.appendUUID(Self.instanceUUID)
        #expect(encoder.bytes == [0x3F, 0x25, 0x04, 0xE0, 0x4F, 0x89, 0x11, 0xD3,
                                  0x9A, 0x0C, 0x03, 0x05, 0xE8, 0x2C, 0x33, 0x01])
    }

    @Test("Byte arrays carry a UInt32 length prefix")
    func canonicalBytesShape() {
        var encoder = CanonicalEncoder()
        encoder.appendBytes([0xAA, 0xBB])
        #expect(encoder.bytes == [0x00, 0x00, 0x00, 0x02, 0xAA, 0xBB])
    }

    @Test("Capabilities are sorted by wire spelling, counted, then length-prefixed")
    func canonicalCapabilitiesAreOrderIndependent() {
        var forward = CanonicalEncoder()
        forward.appendCapabilities(["tool-surface", "authenticated-first-party"])
        var reverse = CanonicalEncoder()
        reverse.appendCapabilities(["authenticated-first-party", "tool-surface"])
        #expect(forward.bytes == reverse.bytes)
        #expect(Array(forward.bytes.prefix(4)) == [0x00, 0x00, 0x00, 0x02])
    }

    @Test("Length prefixing is unambiguous where delimiter concatenation is not")
    func canonicalEncodingIsUnambiguous() {
        var first = CanonicalEncoder()
        first.appendString("a")
        first.appendString("bc")
        var second = CanonicalEncoder()
        second.appendString("ab")
        second.appendString("c")
        #expect(first.bytes != second.bytes)
    }

    @Test("Descriptor key is HKDF-SHA256 with the omitted-salt value and descriptor domain")
    func descriptorKeyDerivation() {
        let derived = FirstPartyAuthProtocol.descriptorKey(installationRoot: Self.fixedRoot, profile: .mootx01)
        let expected = GrantHKDF.deriveKey(
            inputKeyMaterial: Self.fixedRoot,
            salt: [UInt8](repeating: 0, count: 32),
            info: Array("MOOTX01-DESCRIPTOR-v1".utf8),
            outputByteCount: 32
        )
        #expect(derived == expected)
        #expect(derived.count == 32)
    }

    @Test("Descriptor MAC input excludes descriptorMAC and is domain-separated")
    func descriptorMACInputExcludesTheMAC() {
        let withoutMAC = Self.vectorDescriptor(mac: [])
        let withMAC = Self.vectorDescriptor(mac: [UInt8](repeating: 0xFF, count: 32))
        #expect(withoutMAC.macInput(profile: .mootx01) == withMAC.macInput(profile: .mootx01))
        var domain = CanonicalEncoder()
        domain.appendString("MOOTX01-DESCRIPTOR-v1")
        #expect(withoutMAC.macInput(profile: .mootx01).starts(with: domain.bytes))
    }

    @Test("A one-bit mutation in any descriptor field changes the MAC")
    func descriptorMACDetectsMutation() {
        let key = FirstPartyAuthProtocol.descriptorKey(installationRoot: Self.fixedRoot, profile: .mootx01)
        let base = Self.vectorDescriptor()
        let baseMAC = GrantHKDF.hmac(key: key, data: base.macInput(profile: .mootx01))

        var mutated = base
        mutated.credentialGeneration = 2
        #expect(GrantHKDF.hmac(key: key, data: mutated.macInput(profile: .mootx01)) != baseMAC)

        var reendpointed = base
        reendpointed.endpoint = "http://127.0.0.1:4243/mcp/first-party"
        #expect(
            GrantHKDF.hmac(key: key, data: reendpointed.macInput(profile: .mootx01)) != baseMAC
        )
    }

    @Test("Descriptor digest covers the full descriptor including its MAC")
    func descriptorDigestIncludesTheMAC() {
        let signed = Self.vectorDescriptor(mac: [UInt8](repeating: 0x11, count: 32))
        let forged = Self.vectorDescriptor(mac: [UInt8](repeating: 0x22, count: 32))
        #expect(signed.digest(profile: .mootx01) != forged.digest(profile: .mootx01))
        #expect(signed.digest(profile: .mootx01).count == 32)
    }
}
