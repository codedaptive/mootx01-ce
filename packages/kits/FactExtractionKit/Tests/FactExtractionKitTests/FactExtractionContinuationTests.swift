import Testing
import FactExtractionKit

/// mootai's `waiting` (the Neural Engine refused the model) and `modelOff`
/// (the child hosts no such model) leave the work queued: they decode as
/// `unavailable`, never as an inference failure that would spend the work's
/// tries. An unknown code is still `inferenceFailed`.
@Test("waiting and modelOff from the wire are unavailable, so the work stays queued")
func waitingAndModelOffDecodeAsUnavailable() {
    #expect(FactExtractionError.fromWire(code: "waiting", message: "refused") == .unavailable("refused"))
    #expect(FactExtractionError.fromWire(code: "modelOff", message: "off") == .unavailable("off"))
    #expect(FactExtractionError.fromWire(code: "unavailable", message: "busy") == .unavailable("busy"))
    #expect(FactExtractionError.fromWire(code: "somethingElse", message: "x") == .inferenceFailed("x"))
}
