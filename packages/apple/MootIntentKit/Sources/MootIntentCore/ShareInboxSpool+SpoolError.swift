// MARK: - ShareInboxSpool.SpoolError
// The errors a ShareInboxSpool throws of its own, beside those its file and
// queue calls pass through.

import SubstrateTypes

extension ShareInboxSpool {

    public enum SpoolError: Error, CustomStringConvertible {
        case groupContainerUnavailable(String)
        /// The clock refused to stamp a shared item, so `enqueue` spooled nothing.
        /// Carries the error `HLCGenerator.receive` or `send` threw.
        case shareNotStamped(HLCError)

        public var description: String {
            switch self {
            case .groupContainerUnavailable(let group):
                return "App-group container \(group) is unavailable; the share spool cannot operate without it."
            case .shareNotStamped:
                return "The shared item could not be timestamped because the clock has no later stamp to give; it was not saved."
            }
        }
    }
}
