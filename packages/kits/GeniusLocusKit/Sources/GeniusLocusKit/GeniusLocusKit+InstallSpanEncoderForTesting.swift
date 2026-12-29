// The test-only seam that installs a loaded span encoder on an estate.

import CorpusKit

extension GeniusLocusKit {

    /// The test-only seam: registers `encoder` for `handle` watched for
    /// lane-fatal errors, as activation registers its load, for the current
    /// open. While the lane is off for this open it does nothing. The shipped
    /// build never calls it.
    @_spi(Testing)
    public func installSpanEncoderForTesting(_ encoder: any SpanEncoder, for handle: EstateHandle) {
        registerSpanEncoder(
            watchedSpanEncoder(encoder, for: handle, openGeneration: derivedRebuildGenerations[handle]),
            for: handle)
    }
}
