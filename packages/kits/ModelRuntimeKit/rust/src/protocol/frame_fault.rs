/// Why a frame could not be read: the pipe ended inside it or failed
/// (`PipeEnded`, what a peer that died leaves), or the bytes are not a frame
/// of this protocol (`Invalid`: a length out of bounds, or a body that does
/// not decode), which a peer that is still running sent. The message is the
/// one `read_frame_or_eof` reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameFault {
    PipeEnded(String),
    Invalid(String),
}
