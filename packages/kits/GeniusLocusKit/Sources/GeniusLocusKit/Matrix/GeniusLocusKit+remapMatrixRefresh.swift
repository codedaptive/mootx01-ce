import Foundation

extension GeniusLocusKit {
    func remapMatrixRefresh(verb: String, estateID: String, error: Error) -> Error {
        guard error is CancellationError else {
            return remap(verb: verb, estateID: estateID, error: error)
        }
        reportVerbError(verb: verb, estateID: estateID)
        return VerbError.underlyingEstateFailure(verb: verb, reason: "matrix refresh cancelled")
    }
}
