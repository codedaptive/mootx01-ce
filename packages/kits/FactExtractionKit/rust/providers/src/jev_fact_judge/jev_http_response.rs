/// One HTTP response the transport read: its status and its body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JevHttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}
