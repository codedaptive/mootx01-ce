import Foundation

extension MootAIProtocol {
    /// Why a frame could not be read or written.
    public enum ProtocolError: Error, CustomStringConvertible {
        /// A frame's length is zero or past `maximumFrameBytes`.
        case invalidFrameLength(Int)
        /// The pipe ended inside a frame.
        case unexpectedEOF
        /// A frame's envelope does not decode.
        case decode(String)

        public var description: String {
            switch self {
            case .invalidFrameLength(let length):
                "invalid frame length \(length)"
            case .unexpectedEOF:
                "unexpected EOF inside worker frame"
            case .decode(let reason):
                "decode worker frame: \(reason)"
            }
        }
    }
}
