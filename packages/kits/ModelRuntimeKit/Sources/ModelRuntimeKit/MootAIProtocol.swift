import Foundation

/// The framed worker protocol the model worker children and `mootai` speak
/// (MODELRUNTIMEKIT_SPEC § The mootai wire): a 4-byte big-endian length, then
/// one JSON envelope. One envelope serves the Tiny worker (`extraction`,
/// `shapedPrompt`, payloads its kit owns, carried as `MootAIPayload`), the
/// classifier worker (`classifierLoad`, `classify`, `generate`,
/// `classifierUnload`) and the model operations only `mootai` serves
/// (`encode`, `score`, `health`); a request selects exactly one operation, and
/// a worker refuses the operations it does not serve.
/// `requestId` is the parent's counter, echoed by the child. A worker child
/// has one exchange in flight; a mootai child has many at once, each answer
/// matched to its request by it. Rust twin: `model_runtime_kit::protocol`.
/// Public so `mootai`'s pipe loop reads and writes the envelope.
public enum MootAIProtocol {
    /// Protocol version 6, with `mootai`'s `encode`, `score` and `health`
    /// operations and the `slots` and `loadState` it reports on every answer. A
    /// parent and a child of different versions refuse each other, so a replaced
    /// binary or a mootai of another build is a typed error, never a misread
    /// frame.
    public static let version: UInt32 = 6
    /// The largest envelope a frame carries, 16 MiB.
    public static let maximumFrameBytes = 16 * 1_024 * 1_024
}
