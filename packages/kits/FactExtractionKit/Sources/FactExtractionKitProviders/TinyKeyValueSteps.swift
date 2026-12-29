/// The model functions a stateful Tiny runtime exposes over one key/value
/// cache of `capacity` positions. `prefill` fills a fresh cache from position 0;
/// `step` writes one token at a position, attending to every position before it;
/// `extend`, when the runtime has it, writes a chunk of tokens at an offset.
/// The Core AI Tiny engine maps them to `prefill_b`, `decode_b` and `extend_b`.
protocol TinyKeyValueSteps: AnyObject {
    var capacity: Int { get }
    /// The fixed chunk length E of `extend`, or nil when the runtime has no
    /// extend function (reuse then feeds the rest of a prompt through `step`).
    /// Every `extend` call writes E cache positions, however many real tokens
    /// it carries.
    var extendLength: Int? { get }
    /// Fill a fresh cache with `tokens` at positions `0..<tokens.count` and
    /// return the greedy next token after the last one.
    func prefill(_ tokens: [Int32]) async throws -> Int32
    /// Write `token` at `position`, attending to positions `0..<position`, and
    /// return the greedy next token.
    func step(_ token: Int32, at position: Int) async throws -> Int32
    /// Write `tokens` (1 to `extendLength` of them) at positions
    /// `start..<start + tokens.count`, attending to positions `0..<start` and
    /// causally among themselves, and return the greedy next token after the
    /// last one. The runtime right-pads the chunk to `extendLength`, so it also
    /// writes positions up to `start + extendLength - 1`; the caller keeps
    /// `start + extendLength <= capacity`.
    func extend(_ tokens: [Int32], at start: Int) async throws -> Int32
}
