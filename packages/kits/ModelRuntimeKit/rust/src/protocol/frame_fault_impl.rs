use super::FrameFault;

impl FrameFault {
    /// The fault's message.
    pub fn into_message(self) -> String {
        match self { Self::PipeEnded(message) | Self::Invalid(message) => message }
    }
}
