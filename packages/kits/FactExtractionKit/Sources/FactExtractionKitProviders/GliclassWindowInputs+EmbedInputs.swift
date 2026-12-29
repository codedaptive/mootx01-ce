#if os(macOS) && canImport(CoreAI)
import CoreAI
import FactExtractionKit
import ModelRuntimeKit

extension GliclassWindowInputs {
    func embedInputs(form: EmbedForm) throws -> [String: NDArray] {
        let shape = [1, ids.count]
        switch form {
        case .int32IDs:
            return ["input_ids": NDArray(scalars: ids, shape: shape),
                    "segment_ids": NDArray(scalars: segments, shape: shape)]
        case .float16HiLo:
            let planes = try hiLo()
            return ["input_hi": NDArray(scalars: planes.hi, shape: shape),
                    "input_lo": NDArray(scalars: planes.lo, shape: shape),
                    "segment_ids": NDArray(scalars: float16Segments, shape: shape)]
        }
    }
}
#endif
