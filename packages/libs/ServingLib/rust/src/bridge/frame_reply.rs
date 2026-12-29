#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameReply {
    pub status: Option<u16>,
    pub body: Vec<u8>,
}
