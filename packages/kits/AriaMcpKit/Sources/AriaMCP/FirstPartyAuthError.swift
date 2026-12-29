// FirstPartyAuthError.swift

/// Why a first-party operation was refused.
///
/// One case per distinct cause, because "which gate closed" is the first
/// question every authentication bug asks. None of these values ever carries key
/// material, proof bytes, or a Keychain item's contents — they are safe to log.
public enum FirstPartyAuthError: Error, Equatable, Sendable {

    /// The signed bundle carries no Keychain access-group entitlement, or the
    /// entitlement does not authorize the group this protocol requires.
    ///
    /// FATAL, never "absent". `errSecMissingEntitlement` means the process is
    /// not allowed to see the item — an unentitled process being told "no such
    /// item" and responding by creating one is how a second, competing root
    /// gets minted.
    case missingEntitlement

    /// The root item is not present. Fatal here: only the exclusive-lock
    /// provider may create one.
    case rootUnavailable

    /// The item exists but is not exactly `rootKeyByteCount` bytes.
    case rootMalformed

    /// The Keychain returned an error other than "not found". The OSStatus is
    /// deliberately not carried: it is diagnostic noise at this boundary and
    /// the caller's only correct response to any of them is to fail closed.
    case keychainUnavailable

    /// The item was marked synchronizable — it may have left this device, so it
    /// cannot be the device-bound installation root.
    case rootSynchronizable

    /// The request could not be parsed under the strict grammar.
    case malformedRequest

    /// A required authentication header was absent, duplicated, or malformed.
    case malformedCredentials

    /// No live session matches the presented identifier.
    case unknownSession

    /// The session exists but has passed its idle or absolute expiry.
    case sessionExpired

    /// The request MAC did not verify.
    case badRequestMAC

    /// The sequence was a replay, was too old to adjudicate, or was zero.
    case replayedSequence

    /// The session's sequence space is exhausted.
    case sequenceExhausted

    /// The challenge is unknown, already consumed, or expired.
    case unknownChallenge

    /// The client proof did not verify.
    case badClientProof

    /// A bounded table is full and no entry has expired. The server refuses
    /// rather than evicting a live entry — eviction would let a flood displace
    /// a legitimate peer's session.
    case capacityExhausted

    /// The presented descriptor digest is not the active descriptor's.
    case descriptorMismatch
}
