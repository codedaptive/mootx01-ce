#if os(macOS) && canImport(CoreAI)
import CoreAI

protocol ResidentStepLogits: ~Copyable {
    consuming func logits() throws -> NDArray
}
#endif
