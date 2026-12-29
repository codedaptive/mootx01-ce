#if os(macOS) && canImport(CoreAI)
import CoreAI
import ModelRuntimeKit

extension LatticeWindowForm {
    func rows(of logits: NDArray, used: Int) throws -> [Float] {
        guard let values = logits.view(as: Float16.self).contiguousElements, values.count >= used else {
            throw RuntimeFailure.inferenceFailed
        }
        return (0..<used).map { Float(values[$0]) }
    }
}
#endif
