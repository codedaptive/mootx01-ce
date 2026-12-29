// extractEd25519Fingerprint.swift — ConvergenceKitFederation
//
// Extraction of the Ed25519 key from a certificate's SubjectAltName, with the DER walkers and DER length helpers only it uses.
// `derMinimalLength` and `parseDERLength` live here because only this file's private DER walkers (helpers of `extractEd25519Fingerprint` alone) call them.

import Foundation

/// Extract the 32-byte Ed25519 public key from the SubjectAltName extension
/// of a DER-encoded X.509 certificate.
///
/// Looks for an OtherName GeneralName with type-id OID 1.3.6.1.4.1.99999.1
/// (mootx01 private enterprise OID) whose value is a UTF8String
/// containing the 64-character lowercase hex representation of the 32-byte key.
///
/// Returns `nil` if: extension absent, OtherName OID not found, hex invalid.
/// This function is the pure testable core of the TLS verifier.
func extractEd25519Fingerprint(fromCertDER certDER: Data) -> Data? {
    // SubjectAltName OID 2.5.29.17 DER: 55 1d 11
    let sanOIDBytes: [UInt8] = [0x55, 0x1d, 0x11]
    // OtherName type-id OID 1.3.6.1.4.1.99999.1 DER:
    //   2b 06 01 04 01 86 8d 1f 01
    let fedOIDBytes: [UInt8] = [0x2b, 0x06, 0x01, 0x04, 0x01, 0x86, 0x8d, 0x1f, 0x01]

    let sanOID = Data(sanOIDBytes)
    let fedOID = Data(fedOIDBytes)

    // 1. Locate the SubjectAltName extension OCTET STRING content.
    guard let sanContent = findExtensionOctetContent(inDER: certDER, oidValue: sanOID) else {
        return nil
    }
    // 2. Locate the OtherName UTF8String value for the mootx01 OID.
    guard let hexString = findOtherNameUTF8(inSANContent: sanContent, oidValue: fedOID) else {
        return nil
    }
    // 3. Decode hex → 32-byte Ed25519 public key.
    guard hexString.count == 64 else { return nil }
    return Data(hexEncoded: hexString)
}

// MARK: - Minimal DER walker helpers

/// Locate a certificate extension's OCTET STRING content by OID value bytes.
/// Returns the raw content inside the OCTET STRING (the extension extnValue), or nil.
private func findExtensionOctetContent(inDER der: Data, oidValue: Data) -> Data? {
    // Build the DER OID TLV: 0x06 <length> <value bytes>
    var oidTLV = Data([0x06])
    oidTLV.append(contentsOf: derMinimalLength(oidValue.count))
    oidTLV.append(oidValue)

    guard let oidRange = der.range(of: oidTLV) else { return nil }
    var cursor = oidRange.upperBound

    // After the OID in an Extension: optional BOOLEAN critical flag, then OCTET STRING.
    // Skip optional BOOLEAN (tag 0x01).
    guard cursor < der.count else { return nil }
    if der[cursor] == 0x01 {
        cursor += 1
        guard cursor < der.count else { return nil }
        let boolLen = Int(der[cursor]); cursor += 1
        cursor += boolLen
    }

    // Expect OCTET STRING (tag 0x04).
    guard cursor < der.count, der[cursor] == 0x04 else { return nil }
    cursor += 1
    let (octetLen, consumed) = parseDERLength(der, at: cursor)
    cursor += consumed
    guard cursor + octetLen <= der.count else { return nil }
    return der[cursor ..< cursor + octetLen]
}

/// Locate an OtherName GeneralName's UTF8String value within SAN SEQUENCE content.
private func findOtherNameUTF8(inSANContent san: Data, oidValue: Data) -> String? {
    // SAN extnValue content is a SEQUENCE of GeneralName choices.
    // OtherName [0] ::= SEQUENCE { type-id OID, value [0] EXPLICIT OPEN TYPE }
    var oidTLV = Data([0x06])
    oidTLV.append(contentsOf: derMinimalLength(oidValue.count))
    oidTLV.append(oidValue)

    guard let oidRange = san.range(of: oidTLV) else { return nil }
    var cursor = oidRange.upperBound

    // After the type-id OID: [0] EXPLICIT tag (0xa0) wrapping the value.
    guard cursor < san.count, san[cursor] == 0xa0 else { return nil }
    cursor += 1
    let (ctxLen, ctxConsumed) = parseDERLength(san, at: cursor)
    cursor += ctxConsumed
    guard cursor + ctxLen <= san.count else { return nil }

    // Inside [0]: expect UTF8String (tag 0x0c).
    guard cursor < san.count, san[cursor] == 0x0c else { return nil }
    cursor += 1
    let (strLen, strConsumed) = parseDERLength(san, at: cursor)
    cursor += strConsumed
    guard cursor + strLen <= san.count else { return nil }
    return String(data: san[cursor ..< cursor + strLen], encoding: .utf8)
}

// MARK: - DER length helpers

/// Encode a length value in minimal DER form (1, 2, or 3 bytes).
func derMinimalLength(_ length: Int) -> [UInt8] {
    if length < 0x80 {
        return [UInt8(length)]
    } else if length <= 0xFF {
        return [0x81, UInt8(length)]
    } else {
        return [0x82, UInt8(length >> 8), UInt8(length & 0xFF)]
    }
}

/// Parse a DER length field starting at `index` in `data`.
/// Returns `(length, bytesConsumed)`.
func parseDERLength(_ data: Data, at index: Int) -> (Int, Int) {
    guard index < data.count else { return (0, 0) }
    let first = data[index]
    if first < 0x80 {
        return (Int(first), 1)
    }
    let numBytes = Int(first & 0x7f)
    var length = 0
    for i in 1 ... numBytes {
        guard index + i < data.count else { return (0, numBytes + 1) }
        length = (length << 8) | Int(data[index + i])
    }
    return (length, numBytes + 1)
}
