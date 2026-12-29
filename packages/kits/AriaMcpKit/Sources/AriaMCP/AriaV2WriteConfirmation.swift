import AriaMCPWire
import ServingLib

/// The reply projection of one v2 write operation: the `structuredContent.data` object and the
/// `content[0].text` of its success reply, before `AriaV2Envelope.success` wraps them.
///
/// R-370: a write reply carries only what the server minted, chose or counted. A builder takes
/// the caller's arguments (an absent key means the caller omitted it) and the lower layer's
/// outcome, and returns this value; the handler adds the envelope and meta.
struct AriaV2WriteConfirmation: Sendable, Equatable {
    let data: JSONValue
    let text: String
}
