#if os(macOS) && canImport(CoreAI)
import CoreAI
import ModelRuntimeKit

extension LatticeWindowInputs {
    func graphInputs(shape: LatticeClassifierShape) throws -> [String: NDArray] {
        let row = [1, shape.sequenceLength], matrix = [1, shape.labelCapacity, shape.sequenceLength]
        let planes = try TokenIDSplit.hiLo.float16Planes(ids.map { Int($0) })
        return ["input_hi": NDArray(scalars: planes[0], shape: row),
                "input_lo": NDArray(scalars: planes[1], shape: row),
                "attention_mask": NDArray(scalars: attentionMask.map { Float16($0) }, shape: row),
                "segment_ids": NDArray(scalars: segments.map { Float16($0) }, shape: row),
                "label_pool": NDArray(scalars: pool.map { Float16($0) }, shape: matrix)]
    }
}
#endif
