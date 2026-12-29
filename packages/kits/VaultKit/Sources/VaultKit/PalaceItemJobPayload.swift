/// The QueueKit job payload for a four-noun ``PalaceItem``: the fully-built
/// MemPalace call (tool + native args, envelope already folded into the
/// text-bearing arg) plus the noun and source id the drain needs to parse the
/// assigned id and verify the write. A resumed drain needs nothing but this.
/// `Codable` so it serializes into the job's opaque `payload` bytes.
struct PalaceItemJobPayload: Codable, Sendable, Equatable {
    /// The noun, so the drain picks the right assigned-id key and verify tool.
    let noun: PalaceNoun
    /// The source row id (checkpoint/result key).
    let sourceID: String
    /// The source body (envelope stripped), so verify can compare round-trip.
    let body: String
    /// The fully-built MemPalace call.
    let call: PalaceCall
}
